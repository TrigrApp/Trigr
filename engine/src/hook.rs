//! Global keyboard hook + expansion pipeline.
//!
//! v0.2 NATIVE HOOK: rdev is gone. Its per-keypress character-name lookup
//! calls AttachThreadInput against the foreground app from inside the
//! low-level hook proc (expensive, and a documented way for Windows to
//! silently remove an LL hook that stalls past `LowLevelHooksTimeout`), and
//! it cannot decode VK_PACKET — the injected events enigo's SendInput
//! produces when typing Unicode — so expansions typed with it were invisible
//! to the listener.
//!
//! This module installs its own WH_KEYBOARD_LL hook:
//! - the hook proc is microsecond-fast: decode → mpsc send → return;
//! - VK_PACKET chars come straight out of the scan code;
//! - real keys are decoded with ToUnicodeEx using GetAsyncKeyState-derived
//!   modifier state — no AttachThreadInput, ever;
//! - matching uses the reverse-trie [`Matcher`] (O(matched suffix) per
//!   keystroke, no clones), expansions run on one persistent worker
//!   thread, and the `EXPANDING` gate is raised strictly BEFORE a job is
//!   delivered so the listener can never be permanently deafened.

use crate::{
    matcher::{Matcher, TriggerIdx},
    package::PackageManager,
    trigger::{Trigger, TriggerManager},
};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex, RwLock,
};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyboardLayout, ToUnicodeEx, VK_BACK, VK_CAPITAL, VK_CONTROL,
            VK_ESCAPE, VK_MENU, VK_PACKET, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB,
        },
        WindowsAndMessaging::{
            CallNextHookEx, GetMessageA, SetWindowsHookExA, UnhookWindowsHookEx, HC_ACTION,
            KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
        },
    },
};

static EXPANDING: AtomicBool = AtomicBool::new(false);

/// Sender of decoded raw events, used by the hook proc.
static HOOK_TX: Mutex<Option<mpsc::Sender<RawEvent>>> = Mutex::new(None);

fn debug_log(msg: &str) {
    if std::env::var_os("TRIGR_DEBUG").is_some() {
        eprintln!("[trigr] {msg}");
    }
}

/// Decoded keyboard event. Modifier edges are included so the latch works.
#[derive(Debug)]
enum RawEvent {
    Char(char),
    Backspace,
    Escape,
    CtrlDown,
    CtrlUp,
    AltDown,
    AltUp,
    Enter,
    Tab,
    Space,
    Other,
}

/// Last `n` chars of `buf` (for debug tracing the rolling buffer).
fn buffer_tail(buf: &str, n: usize) -> &str {
    let start = buf.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i);
    &buf[start..]
}

/// A resolved expansion waiting to be typed.
struct Job {
    backspace_count: usize,
    text: String,
}

struct HookState {
    buffer: Mutex<String>,
    ender: Mutex<char>,
    /// Plain (non-args) enabled triggers: user triggers first, then package
    /// triggers — index order preserves 0.1.x first-match-wins.
    plain: RwLock<Vec<Trigger>>,
    matcher: RwLock<Matcher>,
    /// Args-mode enabled triggers (user + packages; see refresh()).
    args: RwLock<Vec<Trigger>>,
    manager: TriggerManager,
    tx: mpsc::Sender<Job>,
}

pub struct Expander {
    state: Arc<HookState>,
    manager: TriggerManager,
    package_mgr: PackageManager,
}

impl Expander {
    /// Start the native hook + listener + expansion worker threads.
    /// Returns a handle; call [`Expander::refresh`] after any trigger,
    /// global-var or package mutation so the matcher picks it up.
    pub fn start(manager: TriggerManager, package_mgr: PackageManager) -> Arc<Self> {
        let (tx, rx) = mpsc::channel::<Job>();

        // Worker: backspaces over the trigger and types the replacement.
        std::thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                debug_log(&format!(
                    "worker typing job: {} backspaces, text={:?}",
                    job.backspace_count, job.text
                ));
                std::thread::sleep(std::time::Duration::from_millis(30));
                // An enigo panic must never wedge EXPANDING=true forever.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    expand_text(job.backspace_count, &job.text);
                }));
                std::thread::sleep(std::time::Duration::from_millis(100));
                EXPANDING.store(false, Ordering::SeqCst);
            }
        });

        let state = Arc::new(HookState {
            buffer: Mutex::new(String::new()),
            ender: Mutex::new('!'),
            plain: RwLock::new(Vec::new()),
            matcher: RwLock::new(Matcher::new()),
            args: RwLock::new(Vec::new()),
            manager: manager.clone(),
            tx,
        });

        let expander = Arc::new(Self {
            state: state.clone(),
            manager,
            package_mgr,
        });
        expander.refresh();
        debug_log(&format!(
            "started: {} plain, {} args triggers, ender '{}'",
            expander.state.plain.read().unwrap().len(),
            expander.state.args.read().unwrap().len(),
            *expander.state.ender.lock().unwrap()
        ));

        // Listener thread: consumes decoded raw events and applies the 0.1.x
        // keyboard semantics (editing-aware buffer, separators, ender).
        let listen_state = state.clone();
        std::thread::spawn(move || {
            let (raw_tx, raw_rx) = mpsc::channel::<RawEvent>();
            *HOOK_TX.lock().unwrap() = Some(raw_tx);

            // The hook thread must pump messages or Windows drops the hook.
            std::thread::spawn(|| unsafe { run_hook() });

            while let Ok(ev) = raw_rx.recv() {
                debug_log(&format!("raw event: {ev:?}"));
                if EXPANDING.load(Ordering::SeqCst) {
                    continue; // ignore our own injected output
                }
                apply_event(ev, &listen_state);
            }
        });

        expander
    }

    /// Rebuild the matcher + trigger snapshots. Cheap (O(total trigger text));
    /// call after any mutation. The per-keystroke path never rebuilds.
    pub fn refresh(&self) {
        let mut enabled = self.manager.get_enabled_triggers();
        let package_triggers = self.package_mgr.get_package_triggers();
        enabled.extend(package_triggers);

        let plain: Vec<Trigger> = enabled.iter().filter(|t| !t.args_mode).cloned().collect();
        let args: Vec<Trigger> = enabled.iter().filter(|t| t.args_mode).cloned().collect();

        let new_matcher = Matcher::build(
            plain
                .iter()
                .enumerate()
                .map(|(i, t)| (i as TriggerIdx, t.trigger_text.clone())),
        );

        let s = &self.state;
        *s.plain.write().unwrap() = plain;
        *s.args.write().unwrap() = args;
        *s.matcher.write().unwrap() = new_matcher;
    }

    pub fn set_ender(&self, c: char) {
        *self.state.ender.lock().unwrap() = c;
    }

    pub fn ender(&self) -> char {
        *self.state.ender.lock().unwrap()
    }
}

/// Ctrl/Alt latch — all raw events are processed on the single listener
/// thread, so a thread-local Cell reproduces the 0.1.x semantics exactly.
struct KeyLatched {
    ctrl: std::cell::Cell<bool>,
    alt: std::cell::Cell<bool>,
}
thread_local! {
    static KEY_STATE: KeyLatched = KeyLatched {
        ctrl: const { std::cell::Cell::new(false) },
        alt: const { std::cell::Cell::new(false) },
    };
}

fn modifier_held() -> bool {
    KEY_STATE.with(|s| s.ctrl.get() || s.alt.get())
}

fn apply_event(ev: RawEvent, state: &Arc<HookState>) {
    match ev {
        RawEvent::CtrlDown => KEY_STATE.with(|s| s.ctrl.set(true)),
        RawEvent::CtrlUp => KEY_STATE.with(|s| s.ctrl.set(false)),
        RawEvent::AltDown => KEY_STATE.with(|s| s.alt.set(true)),
        RawEvent::AltUp => KEY_STATE.with(|s| s.alt.set(false)),
        RawEvent::Backspace => {
            if KEY_STATE.with(|s| s.ctrl.get()) {
                let mut buf = state.buffer.lock().unwrap();
                strip_last_word(&mut buf);
            } else {
                state.buffer.lock().unwrap().pop();
            }
        }
        RawEvent::Escape => {
            state.buffer.lock().unwrap().clear();
        }
        RawEvent::Enter | RawEvent::Tab | RawEvent::Space => {
            if !modifier_held() {
                let sep = match ev {
                    RawEvent::Space => " ",
                    RawEvent::Enter => "\n",
                    _ => "\t",
                };
                on_separator(state, sep);
            }
        }
        RawEvent::Char(c) => on_char(c, state),
        RawEvent::Other => {}
    }
}

fn on_char(c: char, state: &Arc<HookState>) {
    if modifier_held() || c.is_control() {
        return;
    }

    // Ender char finalizes an args-mode capture (never buffered).
    if c == *state.ender.lock().unwrap() {
        let buf = state.buffer.lock().unwrap().clone();
        debug_log(&format!("ender pressed, buffer={buf:?}"));
        if try_expand_with_args(state, &buf) {
            state.buffer.lock().unwrap().clear();
        }
        return;
    }

    let mut buf = state.buffer.lock().unwrap();
    buf.push(c);
    debug_log(&format!("char {c:?} buffer_tail={:?}", buffer_tail(&buf, 20)));
    // Walk the trie against the live buffer — no clone unless we hit.
    if let Some(idx) = state.matcher.read().unwrap().find_suffix(&buf) {
        let trigger = state.plain.read().unwrap()[idx as usize].clone();
        debug_log(&format!("MATCH idx={idx} text={:?}", trigger.trigger_text));
        let backspace = trigger.trigger_text.chars().count();
        dispatch(state, backspace, &trigger);
        // Clear the matched text out of the rolling buffer (legacy parity).
        buf.clear();
    }
}

fn on_separator(state: &Arc<HookState>, sep: &str) {
    let mut buf = state.buffer.lock().unwrap();
    buf.push_str(sep);
    if let Some(idx) = state
        .matcher
        .read()
        .unwrap()
        .find_suffix(buf.trim_end_matches(&[' ', '\n', '\t']))
    {
        let trigger = state.plain.read().unwrap()[idx as usize].clone();
        // 0.1.x parity: the separator itself is also backspaced.
        let backspace = trigger.trigger_text.chars().count() + 1;
        dispatch(state, backspace, &trigger);
        // Clear the matched text + separator out of the buffer (legacy parity).
        state.buffer.lock().unwrap().clear();
    }
}

fn try_expand_with_args(state: &Arc<HookState>, buffer: &str) -> bool {
    if buffer.is_empty() {
        return false;
    }
    let args_list = state.args.read().unwrap();
    for trigger in args_list.iter() {
        if let Some(start) = buffer.rfind(&trigger.trigger_text) {
            let args_str = &buffer[start + trigger.trigger_text.len()..];
            let args: Vec<String> = args_str
                .split_whitespace()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            // 0.1.x parity: + 1 for the ender char itself.
            let backspace = buffer[start..].chars().count() + 1;
            let resolved = state
                .manager
                .clone()
                .resolve_replacement_with_args(trigger, &args);
            // Gate-before-delivery (see dispatch()).
            EXPANDING.store(true, Ordering::SeqCst);
            let _ = state.tx.send(Job { backspace_count: backspace, text: resolved });
            return true;
        }
    }
    false
}

fn dispatch(state: &Arc<HookState>, backspace_count: usize, trigger: &Trigger) {
    let resolved = state.manager.clone().resolve_replacement(trigger);
    debug_log(&format!(
        "dispatch backspace={backspace_count} resolved={resolved:?}"
    ));
    // Gate MUST be up before the job is delivered, or the worker can finish
    // an entire expansion and lower the gate before the listener raises it —
    // leaving the flag stuck true and the listener permanently deaf.
    EXPANDING.store(true, Ordering::SeqCst);
    let _ = state.tx.send(Job {
        backspace_count,
        text: resolved,
    });
}

fn strip_last_word(buf: &mut String) {
    while let Some(c) = buf.pop() {
        if c == ' ' || c == '\t' || c == '\n' || is_punct(c) {
            buf.push(c);
            break;
        }
    }
}

fn is_punct(c: char) -> bool {
    c.is_ascii_punctuation()
}

/// Install the WH_KEYBOARD_LL hook and pump messages until told otherwise.
unsafe fn run_hook() {
    let hook = SetWindowsHookExA(WH_KEYBOARD_LL, Some(hook_proc), core::ptr::null_mut(), 0);
    if hook.is_null() {
        debug_log("FAILED to install keyboard hook");
        return;
    }
    let mut msg: MSG = std::mem::zeroed();
    loop {
        // -1 on error, 0 on WM_QUIT; a posted message just keeps pumping.
        let r = GetMessageA(&mut msg, core::ptr::null_mut(), 0, 0);
        if r <= 0 {
            break;
        }
    }
    UnhookWindowsHookEx(hook);
}

/// The hook proc: decode and hand off via channel. Must stay FAST — one
/// uncontended mutex, no allocations beyond the decoded event.
unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        let is_down =
            wparam as u32 == WM_KEYDOWN as u32 || wparam as u32 == WM_SYSKEYDOWN as u32;
        if let Some(ev) = decode(kb.vkCode, kb.scanCode, is_down) {
            let binding = HOOK_TX.lock().unwrap();
            if let Some(tx) = binding.as_ref() {
                let _ = tx.send(ev);
            }
        }
    }
    CallNextHookEx(core::ptr::null_mut(), code, wparam, lparam)
}

unsafe fn decode(vk: u32, scan: u32, is_down: bool) -> Option<RawEvent> {
    // Modifier latches need both edges.
    match vk as u16 {
        VK_CONTROL => {
            return Some(if is_down { RawEvent::CtrlDown } else { RawEvent::CtrlUp });
        }
        VK_MENU => {
            return Some(if is_down { RawEvent::AltDown } else { RawEvent::AltUp });
        }
        _ => {}
    }
    if !is_down {
        return Some(RawEvent::Other);
    }
    // VK_PACKET: enigo's KEYEVENTF_UNICODE events; the code unit is the
    // scan code.
    if vk == VK_PACKET as u32 && scan != 0 {
        let unit = (scan & 0xFFFF) as u16 as u32;
        return char::from_u32(unit).map(RawEvent::Char);
    }
    match vk as u16 {
        VK_BACK => Some(RawEvent::Backspace),
        VK_ESCAPE => Some(RawEvent::Escape),
        VK_RETURN => Some(RawEvent::Enter),
        VK_TAB => Some(RawEvent::Tab),
        VK_SPACE => Some(RawEvent::Space),
        _ => char_for_vk(vk, scan).map(RawEvent::Char),
    }
}

/// Derive the typed character for a normal key using ToUnicodeEx with a
/// locally synthesized modifier state (Shift/CapsLock via GetAsyncKeyState).
/// No AttachThreadInput — this hook does not need the foreground app's
/// input queue.
unsafe fn char_for_vk(vk: u32, scan: u32) -> Option<char> {
    let mut state = [0u8; 256];
    if GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000 != 0 {
        state[VK_SHIFT as usize] = 0x80;
    }
    if GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000 != 0 {
        state[VK_CONTROL as usize] = 0x80;
    }
    if GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000 != 0 {
        state[VK_MENU as usize] = 0x80;
    }
    if GetAsyncKeyState(VK_CAPITAL as i32) & 1 != 0 {
        state[VK_CAPITAL as usize] = 0x01;
    }
    let layout = GetKeyboardLayout(0);
    let mut out = [0u16; 8];
    let len = ToUnicodeEx(
        vk,
        scan,
        state.as_ptr(),
        out.as_mut_ptr(),
        out.len() as i32,
        0,
        layout,
    );
    if len <= 0 {
        return None;
    }
    let s = String::from_utf16(&out[..len as usize]).ok()?;
    let mut chars = s.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None; // dead-key composition and friends — skip
    }
    Some(c)
}

fn expand_text(backspace_count: usize, replacement: &str) {
    let mut enigo = Enigo::new(&Settings::default()).expect("Failed to init enigo");

    for _ in 0..backspace_count {
        std::thread::sleep(std::time::Duration::from_millis(5));
        let _ = enigo.key(Key::Backspace, Direction::Click);
    }

    std::thread::sleep(std::time::Duration::from_millis(30));

    for line in replacement.split('\n') {
        if !line.is_empty() {
            let _ = enigo.text(line);
        }
    }

    let newline_count = replacement.chars().filter(|&c| c == '\n').count();
    for _ in 0..newline_count {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let _ = enigo.key(Key::Return, Direction::Click);
    }
}
