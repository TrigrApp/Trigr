use crate::{
    launcher::LauncherMatch,
    matcher::{Matcher, TriggerIdx},
    package::PackageManager,
    rules::{apply_rule, rule_region, Rule, RuleManager},
    stats::StatsRegistry,
    trigger::{Trigger, TriggerManager},
};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::collections::VecDeque;
use std::os::windows::process::CommandExt;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    mpsc, Arc, Mutex, RwLock,
};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, POINT, WPARAM},
    System::{
        DataExchange::{
            CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
        },
        Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE},
        Threading::{CREATE_NO_WINDOW, GetCurrentThreadId},
    },
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyboardLayout, ToUnicodeEx, MOD_CONTROL, MOD_SHIFT,
            RegisterHotKey, UnregisterHotKey, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_ESCAPE, VK_K,
            VK_MENU, VK_PACKET, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB, VK_V,
        },
        WindowsAndMessaging::{
            CallNextHookEx, GetCursorPos, GetMessageA, PostThreadMessageW, SetWindowsHookExA,
            UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_HOTKEY,
            WM_KEYDOWN, WM_SYSKEYDOWN,
        },
    },
};

use crate::rules::RuleScope;

static EXPANDING: AtomicBool = AtomicBool::new(false);
static LAUNCHER_ON: AtomicBool = AtomicBool::new(true);
static LAUNCHER_READY: AtomicBool = AtomicBool::new(false);
static LAUNCHER_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static LAUNCHER_COMBO: AtomicU32 = AtomicU32::new(0);
static LAUNCHER_COMBO_LAST: AtomicU32 = AtomicU32::new(0);
static HOTKEY_PENDING: Mutex<Option<(u64, u32)>> = Mutex::new(None);
static HOTKEY_RESULT: Mutex<(u64, Option<bool>)> = Mutex::new((0, None));
static HOTKEY_SEQ: AtomicU64 = AtomicU64::new(0);
static JOB_TX: Mutex<Option<mpsc::Sender<Job>>> = Mutex::new(None);
static NATIVE_INPUT_DISABLED: AtomicBool = AtomicBool::new(false);

const HOTKEY_CTRL_ID: i32 = 1;
const WM_APP_LAUNCHER_CTRL: u32 = 0x8001;
const HOTKEY_CTRL_OP: usize = 0;
const HOTKEY_ENABLE_OP: usize = 1;
const HOTKEY_SET_OP: usize = 2;
const HOTKEY_SET_TIMEOUT_MS: u64 = 1000;
const CLIPBOARD_TEXT_FORMAT: u32 = 13;
const PASTE_READ_UNITS: usize = 1 << 16;
const PASTE_MAX_CHARS: usize = 8192;

static HOOK_TX: Mutex<Option<mpsc::Sender<RawEvent>>> = Mutex::new(None);

fn debug_log(msg: &str) {
    if std::env::var_os("TRIGR_DEBUG").is_some() {
        eprintln!("[trigr] {msg}");
    }
}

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
    Paste,
    Other,
}

fn buffer_tail(buf: &str, n: usize) -> &str {
    let start = buf.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i);
    &buf[start..]
}

enum Job {
    Type {
        backspace_count: usize,
        text: String,
    },
    PasteImage {
        backspace_count: usize,
        image_path: String,
        trigger_text: String,
        stats_key: String,
    },
    Launcher {
        x: i32,
        y: i32,
    },
}

struct HookState {
    buffer: Mutex<String>,
    ender: Mutex<char>,
    plain: RwLock<Vec<Trigger>>,
    matcher: RwLock<Matcher>,
    args: RwLock<Vec<Trigger>>,
    rules_mgr: RuleManager,
    manager: TriggerManager,
    tx: mpsc::Sender<Job>,
    pending_reveals: Mutex<VecDeque<String>>,
    stats: Arc<StatsRegistry>,
}

impl HookState {
    fn pending_is_empty(&self) -> bool {
        self.pending_reveals.lock().unwrap().is_empty()
    }

    fn pop_pending_chunk(&self) -> Option<String> {
        self.pending_reveals.lock().unwrap().pop_front()
    }

    fn take_all_pending(&self) {
        self.pending_reveals.lock().unwrap().clear();
    }
}

fn trigger_stats_key(trigger: &Trigger) -> String {
    format!("{}{}", crate::stats::TRIGGER_KEY_PREFIX, trigger.id)
}

fn rule_stats_key(rule: &Rule) -> String {
    format!("{}{}", crate::stats::RULE_KEY_PREFIX, rule.id)
}

fn split_stop_chunks(text: &str) -> (String, VecDeque<String>) {
    let bytes = text.as_bytes();
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' && bytes.get(i + 1).is_some_and(|b| b.is_ascii_digit()) {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            cuts.push((i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    if cuts.is_empty() {
        return (text.to_string(), VecDeque::new());
    }
    let mut chunks: Vec<String> = Vec::new();
    let mut seg_start = 0usize;
    for (token_start, token_end) in cuts {
        chunks.push(text[seg_start..token_start].to_string());
        seg_start = token_end;
    }
    chunks.push(text[seg_start..].to_string());
    while chunks.len() > 1 && chunks.last().is_some_and(String::is_empty) {
        chunks.pop();
    }
    let mut iter = chunks.into_iter();
    let first = iter.next().unwrap_or_default();
    (first, iter.collect())
}

pub struct Expander {
    state: Arc<HookState>,
    manager: TriggerManager,
    package_mgr: PackageManager,
    launcher_rx: Arc<Mutex<mpsc::Receiver<(i32, i32)>>>,
}

impl Expander {
    pub fn start(
        manager: TriggerManager,
        package_mgr: PackageManager,
        rule_mgr: RuleManager,
    ) -> Arc<Self> {
        let (tx, rx) = mpsc::channel::<Job>();
        let (launcher_tx, launcher_rx) = mpsc::channel::<(i32, i32)>();
        *JOB_TX.lock().unwrap() = Some(tx.clone());

        std::thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                match job {
                    Job::Type { backspace_count, text } => {
                        debug_log(&format!(
                            "worker typing job: {} backspaces, text={:?}",
                            backspace_count, text
                        ));
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            expand_text(backspace_count, &text);
                        }));
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        EXPANDING.store(false, Ordering::SeqCst);
                    }
                    Job::PasteImage {
                        backspace_count,
                        image_path,
                        trigger_text,
                        stats_key,
                    } => {
                        debug_log(&format!("worker paste image job {image_path:?}"));
                        let pasted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            paste_image_from_file(&image_path, &trigger_text, backspace_count)
                        }))
                        .unwrap_or(false);
                        if pasted {
                            if let Some(hook_state) = HOOK_STATE_STORE.lock().unwrap().clone() {
                                hook_state
                                    .stats
                                    .record_expansion(true, &stats_key, backspace_count, 0);
                            }
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        EXPANDING.store(false, Ordering::SeqCst);
                    }
                    Job::Launcher { x, y } => {
                        debug_log(&format!("launcher ping at {x},{y}"));
                        let _ = launcher_tx.send((x, y));
                    }
                }
            }
        });

        let state = Arc::new(HookState {
            buffer: Mutex::new(String::new()),
            ender: Mutex::new('!'),
            plain: RwLock::new(Vec::new()),
            matcher: RwLock::new(Matcher::new()),
            args: RwLock::new(Vec::new()),
            rules_mgr: rule_mgr.clone(),
            manager: manager.clone(),
            tx: tx.clone(),
            pending_reveals: Mutex::new(VecDeque::new()),
            stats: Arc::new(StatsRegistry::new(crate::stats::stats_path())),
        });
        *HOOK_STATE_STORE.lock().unwrap() = Some(state.clone());

        let expander = Arc::new(Self {
            state: state.clone(),
            manager,
            package_mgr,
            launcher_rx: Arc::new(Mutex::new(launcher_rx)),
        });
        expander.refresh();
        debug_log(&format!(
            "started: {} plain, {} args triggers, ender '{}'",
            expander.state.plain.read().unwrap().len(),
            expander.state.args.read().unwrap().len(),
            *expander.state.ender.lock().unwrap()
        ));

        let listen_state = state.clone();
        std::thread::spawn(move || {
            let (raw_tx, raw_rx) = mpsc::channel::<RawEvent>();
            *HOOK_TX.lock().unwrap() = Some(raw_tx);

            std::thread::spawn(|| unsafe { run_hook() });

            while let Ok(ev) = raw_rx.recv() {
                debug_log(&format!("raw event: {ev:?}"));
                if EXPANDING.load(Ordering::SeqCst) {
                    continue;
                }
                apply_event(ev, &listen_state);
            }
        });

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while !LAUNCHER_READY.load(Ordering::SeqCst) {
            if std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }

        expander
    }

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

    pub fn take_launcher_ping(&self) -> Option<(i32, i32)> {
        self.launcher_rx.lock().unwrap().try_recv().ok()
    }

    pub fn set_launcher_enabled(&self, on: bool) {
        LAUNCHER_ON.store(on, Ordering::SeqCst);
        let thread_id = LAUNCHER_THREAD_ID.load(Ordering::SeqCst);
        if thread_id != 0 && LAUNCHER_READY.load(Ordering::SeqCst) {
            let op = if on { HOTKEY_ENABLE_OP } else { HOTKEY_CTRL_OP };
            unsafe {
                PostThreadMessageW(thread_id, WM_APP_LAUNCHER_CTRL, op, 0);
            }
        }
        debug_log(&format!("launcher enabled={on}"));
    }

    pub fn launcher_hotkey(&self) -> String {
        let packed = LAUNCHER_COMBO.load(Ordering::SeqCst);
        if packed == 0 {
            String::new()
        } else {
            crate::launcher::launcher_combo_label(packed)
        }
    }

    pub fn request_launcher_combo(&self, packed: u32) {
        if packed == 0 {
            return;
        }
        let thread_id = LAUNCHER_THREAD_ID.load(Ordering::SeqCst);
        if thread_id == 0 || !LAUNCHER_READY.load(Ordering::SeqCst) {
            return;
        }
        let seq = HOTKEY_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        *HOTKEY_PENDING.lock().unwrap() = Some((seq, packed));
        unsafe {
            PostThreadMessageW(thread_id, WM_APP_LAUNCHER_CTRL, HOTKEY_SET_OP, seq as isize);
        }
    }

    pub fn try_set_launcher_combo(&self, packed: u32) -> Option<bool> {
        if packed == 0 {
            return None;
        }
        let thread_id = LAUNCHER_THREAD_ID.load(Ordering::SeqCst);
        if thread_id == 0 || !LAUNCHER_READY.load(Ordering::SeqCst) {
            return None;
        }
        let seq = HOTKEY_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        *HOTKEY_PENDING.lock().unwrap() = Some((seq, packed));
        let sent =
            unsafe { PostThreadMessageW(thread_id, WM_APP_LAUNCHER_CTRL, HOTKEY_SET_OP, seq as isize) };
        if sent == 0 {
            HOTKEY_PENDING.lock().unwrap().take();
            return None;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(HOTKEY_SET_TIMEOUT_MS);
        loop {
            {
                let result = HOTKEY_RESULT.lock().unwrap();
                if result.0 == seq
                    && let Some(ok) = result.1
                {
                    return Some(ok);
                }
            }
            if std::time::Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    pub fn launcher_search(&self, query: &str, limit: usize) -> Vec<LauncherMatch> {
        let mut candidates = Vec::new();
        {
            let plain = self.state.plain.read().unwrap();
            let args = self.state.args.read().unwrap();
            candidates.reserve(plain.len() + args.len());
            for trigger in plain.iter().chain(args.iter()) {
                candidates.push(crate::launcher::candidate_from_trigger(trigger));
            }
        }
        for rule in self.state.rules_mgr.get_enabled_rules() {
            if rule.trigger.is_empty()
                || candidates.iter().any(|c| c.trigger_text == rule.trigger)
            {
                continue;
            }
            candidates.push(crate::launcher::candidate_from_rule_name(
                &rule.trigger,
                &rule.name,
            ));
        }
        crate::launcher::scan(&candidates, query, limit)
    }

    pub fn launcher_fire(&self, typed: &str) {
        let typed = typed.to_string();
        if typed.is_empty() {
            return;
        }
        std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while EXPANDING.load(Ordering::SeqCst) {
                if std::time::Instant::now() >= deadline {
                    debug_log("launcher injection dropped, still expanding");
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            if let Some(state) = HOOK_STATE_STORE.lock().unwrap().clone() {
                state.buffer.lock().unwrap().clear();
            }
            let mut enigo = match Enigo::new(&Settings::default()) {
                Ok(e) => e,
                Err(_) => return,
            };
            debug_log(&format!("launcher injects {typed:?}"));
            let _ = enigo.text(&typed);
        });
    }
}

static HOOK_STATE_STORE: Mutex<Option<Arc<HookState>>> = Mutex::new(None);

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
            state.pending_reveals.lock().unwrap().clear();
        }
        RawEvent::Enter => {
            if !modifier_held() {
                if !state.pending_is_empty() {
                    state.take_all_pending();
                    return;
                }
                if on_key_ender(state, "\n", '\n') {
                    return;
                }
                if *state.ender.lock().unwrap() == '\r' {
                    let buf = state.buffer.lock().unwrap().clone();
                    if !on_ender_event(state, &buf) {
                        on_separator(state, "\n");
                    }
                    return;
                }
                on_separator(state, "\n");
            }
        }
        RawEvent::Tab => {
            if !modifier_held() {
                if !shift_held()
                    && let Some(chunk) = state.pop_pending_chunk()
                {
                    debug_log(&format!("reveal next chunk {chunk:?}"));
                    EXPANDING.store(true, Ordering::SeqCst);
                    let _ = state.tx.send(Job::Type {
                        backspace_count: 0,
                        text: chunk,
                    });
                    return;
                }
                if !shift_held() && on_key_ender(state, "\t", '\t') {
                    return;
                }
                on_separator(state, "\t");
            }
        }
        RawEvent::Space => {
            if !modifier_held() && on_key_ender(state, " ", ' ') {
                return;
            }
            if !modifier_held() {
                on_separator(state, " ");
            }
        }
        RawEvent::Char(c) => on_char(c, state),
        RawEvent::Paste => on_paste(state),
        RawEvent::Other => {}
    }
}

fn on_paste(state: &Arc<HookState>) {
    if EXPANDING.load(Ordering::SeqCst) {
        debug_log("paste capture: skipped while expanding");
        return;
    }
    let Some(text) = read_clipboard_text() else {
        debug_log("paste capture: clipboard holds no plain text");
        return;
    };
    let mut buf = state.buffer.lock().unwrap();
    let before_len = buf.len();
    append_paste(&mut buf, &text);
    debug_log(&format!(
        "paste capture: buffer {} -> {} chars",
        before_len,
        buf.len()
    ));
}

fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(core::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CLIPBOARD_TEXT_FORMAT);
        let text = if handle.is_null() {
            None
        } else {
            clipboard_units(handle)
        };
        CloseClipboard();
        text
    }
}

fn clipboard_units(handle: *mut core::ffi::c_void) -> Option<String> {
    let hglobal = handle as windows_sys::Win32::Foundation::HGLOBAL;
    let mut units = unsafe { GlobalSize(hglobal) / 2 };
    if units == 0 {
        return None;
    }
    units = units.min(PASTE_READ_UNITS);
    let ptr = unsafe { GlobalLock(hglobal) } as *const u16;
    if ptr.is_null() {
        return None;
    }
    let mut len = 0usize;
    while len < units {
        if unsafe { *ptr.add(len) } == 0 {
            break;
        }
        len += 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let text = String::from_utf16_lossy(slice);
    unsafe { GlobalUnlock(hglobal) };
    Some(text)
}

fn sanitize_pasted_text(pasted: &str) -> Option<String> {
    let lines = pasted.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(lines.len());
    let mut taken = 0usize;
    for c in lines.chars() {
        if taken >= PASTE_MAX_CHARS {
            break;
        }
        out.push(c);
        taken += 1;
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn append_paste(buffer: &mut String, pasted: &str) {
    if let Some(clean) = sanitize_pasted_text(pasted) {
        buffer.push_str(&clean);
    }
}

fn shift_held() -> bool {
    unsafe { GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000 != 0 }
}

fn on_char(c: char, state: &Arc<HookState>) {
    if modifier_held() || c.is_control() {
        return;
    }

    if c == *state.ender.lock().unwrap() {
        let buf = state.buffer.lock().unwrap().clone();
        debug_log(&format!("ender pressed, buffer={buf:?}"));
        on_ender_event(state, &buf);
        return;
    }

    let mut buf = state.buffer.lock().unwrap();
    buf.push(c);
    debug_log(&format!("char {c:?} buffer_tail={:?}", buffer_tail(&buf, 20)));
    if let Some(idx) = state.matcher.read().unwrap().find_suffix(&buf) {
        let trigger = state.plain.read().unwrap()[idx as usize].clone();
        debug_log(&format!("MATCH idx={idx} text={:?}", trigger.trigger_text));
        let backspace = trigger.trigger_text.chars().count();
        dispatch(state, backspace, &trigger);
        buf.clear();
        return;
    }
    let snapshot = buf.clone();
    drop(buf);
    if try_apply_rule_fire(state, &snapshot) {
        state.buffer.lock().unwrap().clear();
    }
}

fn on_key_ender(state: &Arc<HookState>, sep: &str, c: char) -> bool {
    if *state.ender.lock().unwrap() != c {
        return false;
    }
    let buf = state.buffer.lock().unwrap().clone();
    debug_log(&format!("ender key pressed, buffer={buf:?}"));
    if !on_ender_event(state, &buf) {
        on_separator(state, sep);
    }
    true
}

fn on_ender_event(state: &Arc<HookState>, buffer: &str) -> bool {
    if try_expand_with_args(state, buffer) || try_apply_rule(state, buffer) {
        state.buffer.lock().unwrap().clear();
        true
    } else {
        false
    }
}

fn try_apply_rule_fire(state: &Arc<HookState>, buffer: &str) -> bool {
    apply_rule_matching(state, buffer, false)
}

fn try_apply_rule(state: &Arc<HookState>, buffer: &str) -> bool {
    apply_rule_matching(state, buffer, true)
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
        let backspace = trigger.trigger_text.chars().count() + 1;
        dispatch(state, backspace, &trigger);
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
            if crate::quiet::is_foreground_quiet() {
                debug_log("quiet app, skip args trigger");
                return false;
            }
            let args_str = &buffer[start + trigger.trigger_text.len()..];
            let args: Vec<String> = args_str
                .split_whitespace()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            let backspace = buffer[start..].chars().count() + 1;
            let resolved = state
                .manager
                .clone()
                .resolve_replacement_with_args(trigger, &args);
            let chars_typed = resolved.chars().count();
            state.pending_reveals.lock().unwrap().clear();
            EXPANDING.store(true, Ordering::SeqCst);
            let sent = state.tx.send(Job::Type {
                backspace_count: backspace,
                text: resolved,
            });
            if sent.is_ok() {
                state.stats.record_expansion(
                    true,
                    &trigger_stats_key(trigger),
                    backspace,
                    chars_typed,
                );
            }
            return true;
        }
    }
    false
}

fn dispatch(state: &Arc<HookState>, backspace_count: usize, trigger: &Trigger) {
    if crate::quiet::is_foreground_quiet() {
        debug_log("quiet app, skip trigger");
        return;
    }
    if let Some(image_path) = trigger
        .image
        .as_ref()
        .filter(|path| !path.trim().is_empty())
        .cloned()
    {
        debug_log(&format!("dispatch image paste {image_path:?}"));
        state.pending_reveals.lock().unwrap().clear();
        EXPANDING.store(true, Ordering::SeqCst);
        let _ = state.tx.send(Job::PasteImage {
            backspace_count,
            image_path,
            trigger_text: trigger.trigger_text.clone(),
            stats_key: trigger_stats_key(trigger),
        });
        return;
    }
    let resolved = state.manager.clone().resolve_replacement(trigger);
    debug_log(&format!(
        "dispatch backspace={backspace_count} resolved={resolved:?}"
    ));
    let (first_chunk, rest_chunks) = split_stop_chunks(&resolved);
    let chars_typed: usize = first_chunk.chars().count()
        + rest_chunks.iter().map(|c| c.chars().count()).sum::<usize>();
    {
        let mut pending = state.pending_reveals.lock().unwrap();
        pending.clear();
        *pending = rest_chunks;
    }
    EXPANDING.store(true, Ordering::SeqCst);
    let sent = state.tx.send(Job::Type {
        backspace_count,
        text: first_chunk,
    });
    if sent.is_ok() {
        state
            .stats
            .record_expansion(true, &trigger_stats_key(trigger), backspace_count, chars_typed);
    }
}

fn apply_rule_matching(state: &Arc<HookState>, buffer: &str, ended: bool) -> bool {
    let rules = state.rules_mgr.get_enabled_rules();
    for rule in &rules {
        if rule.trigger.is_empty()
            || !buffer.ends_with(&rule.trigger)
            || (!ended && !rule.auto_fire)
        {
            continue;
        }
        if crate::quiet::is_foreground_quiet() {
            debug_log("quiet app, skip rule");
            return false;
        }
        let region = rule_region(buffer, &rule.scope, &rule.trigger);
        let body = &region[..region.len() - rule.trigger.len()];
        let Some(transformed) = apply_rule(rule, body) else {
            continue;
        };
        let backspace = region.chars().count() + usize::from(ended);
        let chars_typed = transformed.chars().count();
        state.pending_reveals.lock().unwrap().clear();
        EXPANDING.store(true, Ordering::SeqCst);
        let native = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ender = *state.ender.lock().unwrap();
            fire_rule_native(rule, ender, ended)
        }))
        .unwrap_or(None);
        match native {
            Some((chars_region, chars_typed)) => {
                debug_log(&format!(
                    "native rule replace ok {chars_region} {chars_typed}"
                ));
                state
                    .buffer
                    .lock()
                    .unwrap()
                    .clear();
                state
                    .stats
                    .record_expansion(true, &rule_stats_key(rule), chars_region, chars_typed);
            }
            None => {
                debug_log("native rule could not verify the real selection, leaving text as typed");
                state
                    .buffer
                    .lock()
                    .unwrap()
                    .clear();
            }
        }
        EXPANDING.store(false, Ordering::SeqCst);
        return true;
    }
    false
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

unsafe fn run_hook() {
    LAUNCHER_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
    register_launcher_hotkey();
    LAUNCHER_READY.store(true, Ordering::SeqCst);
    let hook = SetWindowsHookExA(WH_KEYBOARD_LL, Some(hook_proc), core::ptr::null_mut(), 0);
    if hook.is_null() {
        debug_log("FAILED to install keyboard hook");
        return;
    }
    let mut msg: MSG = std::mem::zeroed();
    loop {
        let r = GetMessageA(&mut msg, core::ptr::null_mut(), 0, 0);
        if r <= 0 {
            break;
        }
        match msg.message {
            WM_HOTKEY => on_wm_hotkey(),
            WM_APP_LAUNCHER_CTRL => on_launcher_ctrl(msg.wParam, msg.lParam),
            _ => {}
        }
    }
    UnhookWindowsHookEx(hook);
}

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

unsafe fn register_launcher_hotkey() {
    let last = LAUNCHER_COMBO_LAST.load(Ordering::SeqCst);
    if last != 0 && unsafe { register_packed(last) } {
        debug_log(&format!(
            "launcher hotkey registered: {}",
            crate::launcher::launcher_combo_label(last).to_lowercase()
        ));
        return;
    }
    let mods = (MOD_CONTROL | MOD_SHIFT) as u32;
    let space = crate::launcher::launcher_combo_pack(mods, VK_SPACE as u32);
    if unsafe { register_packed(space) } {
        debug_log("launcher hotkey registered: ctrl+shift+space");
        return;
    }
    let k = crate::launcher::launcher_combo_pack(mods, VK_K as u32);
    if unsafe { register_packed(k) } {
        debug_log("launcher hotkey registered: ctrl+shift+k");
        return;
    }
    LAUNCHER_COMBO.store(0, Ordering::SeqCst);
    debug_log("launcher hotkey registration failed, both combos taken");
}

unsafe fn register_packed(packed: u32) -> bool {
    let mods = crate::launcher::launcher_combo_mods(packed);
    let vk = crate::launcher::launcher_combo_vk(packed);
    let ok = unsafe { RegisterHotKey(core::ptr::null_mut(), HOTKEY_CTRL_ID, mods, vk) };
    if ok != 0 {
        LAUNCHER_COMBO.store(packed, Ordering::SeqCst);
        LAUNCHER_COMBO_LAST.store(packed, Ordering::SeqCst);
        true
    } else {
        false
    }
}

unsafe fn unregister_packed() {
    unsafe { UnregisterHotKey(core::ptr::null_mut(), HOTKEY_CTRL_ID) };
    LAUNCHER_COMBO.store(0, Ordering::SeqCst);
}

fn attempt_combo_swap(packed_new: u32) -> bool {
    if packed_new == 0 {
        return false;
    }
    let was_active = LAUNCHER_COMBO.load(Ordering::SeqCst);
    if was_active != 0 {
        unsafe { unregister_packed() };
    }
    unsafe {
        if register_packed(packed_new) {
            if was_active == 0 {
                unregister_packed();
            }
            return true;
        }
        if was_active != 0 {
            let mods = crate::launcher::launcher_combo_mods(was_active);
            let vk = crate::launcher::launcher_combo_vk(was_active);
            if RegisterHotKey(core::ptr::null_mut(), HOTKEY_CTRL_ID, mods, vk) != 0 {
                LAUNCHER_COMBO.store(was_active, Ordering::SeqCst);
            } else {
                LAUNCHER_COMBO.store(0, Ordering::SeqCst);
            }
        }
    }
    false
}

unsafe fn on_launcher_ctrl(wparam: WPARAM, lparam: LPARAM) {
    match wparam {
        HOTKEY_CTRL_OP => {
            unsafe { unregister_packed() };
            debug_log("launcher hotkey unregistered");
        }
        HOTKEY_ENABLE_OP => {
            if LAUNCHER_COMBO.load(Ordering::SeqCst) == 0 {
                unsafe { register_launcher_hotkey() };
            }
        }
        HOTKEY_SET_OP => {
            let seq = lparam as u64;
            let pending = HOTKEY_PENDING.lock().unwrap().take();
            if let Some((pending_seq, packed)) = pending
                && pending_seq == seq
            {
                let ok = attempt_combo_swap(packed);
                *HOTKEY_RESULT.lock().unwrap() = (seq, Some(ok));
                debug_log(&format!(
                    "launcher hotkey set {} -> {}",
                    crate::launcher::launcher_combo_label(packed),
                    if ok { "ok" } else { "taken" }
                ));
            }
        }
        _ => {}
    }
}

unsafe fn on_wm_hotkey() {
    if !LAUNCHER_ON.load(Ordering::SeqCst) {
        return;
    }
    if LAUNCHER_COMBO.load(Ordering::SeqCst) == 0 {
        return;
    }
    let mut pt = POINT { x: 0, y: 0 };
    if GetCursorPos(&mut pt) == 0 {
        debug_log("launcher hotkey fired, GetCursorPos failed");
        return;
    }
    let job_tx = JOB_TX.lock().unwrap().clone();
    if let Some(tx) = job_tx {
        let _ = tx.send(Job::Launcher { x: pt.x, y: pt.y });
    }
}

unsafe fn decode(vk: u32, scan: u32, is_down: bool) -> Option<RawEvent> {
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
    if vk == VK_PACKET as u32 && scan != 0 {
        let unit = (scan & 0xFFFF) as u16 as u32;
        return char::from_u32(unit).map(RawEvent::Char);
    }
    if vk as u16 == VK_V {
        let ctrl_held = unsafe { GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000 != 0 };
        let alt_held = unsafe { GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000 != 0 };
        if ctrl_held && !alt_held {
            return Some(RawEvent::Paste);
        }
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
        return None;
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

fn paste_image_from_file(image_path: &str, trigger_text: &str, backspace_count: usize) -> bool {
    std::thread::sleep(std::time::Duration::from_millis(30));
    expand_text(backspace_count, "");
    let script = format!(
        "Set-Clipboard -LiteralPath '{}'",
        image_path.replace('\'', "''")
    );
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let copied = matches!(output, Ok(out) if out.status.success());
    if !copied {
        debug_log("image clipboard copy failed, retyping trigger text");
        expand_text(0, trigger_text);
        return false;
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    send_ctrl_v();
    true
}

fn send_ctrl_v() {
    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        return;
    };
    let _ = enigo.key(Key::Control, Direction::Press);
    let _ = enigo.key(Key::V, Direction::Click);
    let _ = enigo.key(Key::Control, Direction::Release);
}

const CLIPBOARD_RESTORE_DELAY_MS: u64 = 250;

enum SelectScope {
    Line,
    Chars(usize),
    All,
    Paragraph,
}

fn select_for_scope(scope: &RuleScope) -> SelectScope {
    match scope {
        RuleScope::Line => SelectScope::Line,
        RuleScope::Paragraph => SelectScope::Paragraph,
        RuleScope::Chars(n) => SelectScope::Chars(*n),
        RuleScope::All => SelectScope::All,
    }
}

fn paragraph_split(read: &str) -> (String, String) {
    match read.split_once('\n') {
        Some((extra, rest)) if extra.is_empty() => ('\n'.to_string(), rest.to_string()),
        Some((extra, _)) => (extra.to_string(), read.to_string()),
        None => (String::new(), read.to_string()),
    }
}

fn select_and_copy(scope: &SelectScope) -> Option<(String, String)> {
    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        return None;
    };
    let copy_once = |enigo: &mut Enigo| {
        let _ = enigo.key(Key::Control, Direction::Press);
        let _ = enigo.key(Key::C, Direction::Click);
        let _ = enigo.key(Key::Control, Direction::Release);
        std::thread::sleep(std::time::Duration::from_millis(70));
        read_clipboard_text()
    };
    let initial = match scope {
        SelectScope::Line => {
            let _ = enigo.key(Key::Shift, Direction::Press);
            let _ = enigo.key(Key::Home, Direction::Click);
            let _ = enigo.key(Key::Shift, Direction::Release);
            match copy_once(&mut enigo) {
                Some(text) => (String::new(), text),
                None => return None,
            }
        }
        SelectScope::Chars(n) => {
            let _ = enigo.key(Key::Shift, Direction::Press);
            for _ in 0..*n {
                let _ = enigo.key(Key::LeftArrow, Direction::Click);
            }
            let _ = enigo.key(Key::Shift, Direction::Release);
            match copy_once(&mut enigo) {
                Some(text) => (String::new(), text),
                None => return None,
            }
        }
        SelectScope::All => {
            let _ = enigo.key(Key::Control, Direction::Press);
            let _ = enigo.key(Key::A, Direction::Click);
            let _ = enigo.key(Key::Control, Direction::Release);
            match copy_once(&mut enigo) {
                Some(text) => (String::new(), text),
                None => return None,
            }
        }
        SelectScope::Paragraph => {
            let _ = enigo.key(Key::Shift, Direction::Press);
            let _ = enigo.key(Key::Home, Direction::Click);
            let _ = enigo.key(Key::Shift, Direction::Release);
            let mut read = copy_once(&mut enigo)?;
            for _ in 0..4 {
                if read.starts_with('\n') {
                    break;
                }
                let _ = enigo.key(Key::Shift, Direction::Press);
                let _ = enigo.key(Key::UpArrow, Direction::Click);
                let _ = enigo.key(Key::Home, Direction::Click);
                let _ = enigo.key(Key::Shift, Direction::Release);
                let next = copy_once(&mut enigo)?;
                read = next;
            }
            paragraph_split(&read)
        }
    };
    Some(initial)
}

fn write_clipboard_text_native(value: &str) -> bool {
    unsafe {
        if OpenClipboard(core::ptr::null_mut()) == 0 {
            return false;
        }
        let ok = if EmptyClipboard() == 0 {
            let mut wide: Vec<u16> = value.encode_utf16().collect();
            wide.push(0);
            let bytes = wide.len() * 2;
            let handle = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if !handle.is_null() {
                let ptr = GlobalLock(handle) as *mut u16;
                if !ptr.is_null() {
                    core::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                    GlobalUnlock(handle);
                    SetClipboardData(CLIPBOARD_TEXT_FORMAT, handle as _).is_null() == false
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        CloseClipboard();
        ok
    }
}

fn paste_over_selection(text: &str, previous: Option<String>) -> bool {
    if !write_clipboard_text_native(text) {
        return false;
    }
    std::thread::sleep(std::time::Duration::from_millis(60));
    send_ctrl_v();
    match previous {
        Some(old) if !old.is_empty() => {
            std::thread::sleep(std::time::Duration::from_millis(CLIPBOARD_RESTORE_DELAY_MS));
            write_clipboard_text_native(&old);
        }
        _ => {
            std::thread::sleep(std::time::Duration::from_millis(CLIPBOARD_RESTORE_DELAY_MS));
            unsafe {
                if OpenClipboard(core::ptr::null_mut()) != 0 {
                    EmptyClipboard();
                    CloseClipboard();
                }
            }
        }
    }
    true
}

fn restore_clipboard(previous: Option<String>) {
    match previous {
        Some(old) if !old.is_empty() => {
            let _ = write_clipboard_text_native(&old);
        }
        _ => unsafe {
            if OpenClipboard(core::ptr::null_mut()) != 0 {
                EmptyClipboard();
                CloseClipboard();
            }
        },
    }
}

fn rule_plan_for_region(
    rule: &Rule,
    region: &str,
    ender: char,
    ended: bool,
) -> Option<(String, usize)> {
    let mut work = region.to_string();
    if ended && work.ends_with(ender) {
        work.pop();
    }
    if rule.trigger.is_empty() || !work.ends_with(rule.trigger.as_str()) {
        return None;
    }
    let body = &work[..work.len() - rule.trigger.len()];
    let transformed = apply_rule(rule, body)?;
    Some((transformed, work.chars().count()))
}

fn fire_rule_native(rule: &Rule, ender: char, ended: bool) -> Option<(usize, usize)> {
    if NATIVE_INPUT_DISABLED.load(Ordering::SeqCst) {
        return None;
    }
    let select = select_for_scope(&rule.scope);
    let previous = read_clipboard_text();
    let (prefix, region) = select_and_copy(&select)?;
    let Some((transformed, chars_region)) =
        rule_plan_for_region(rule, &format!("{prefix}{region}"), ender, ended)
    else {
        debug_log("native rule: real selection does not carry the trigger, leaving text as typed");
        restore_clipboard(previous);
        return None;
    };
    let pasted = format!("{prefix}{transformed}");
    let chars_typed = transformed.chars().count();
    if !paste_over_selection(&pasted, previous) {
        return None;
    }
    Some((chars_region, chars_typed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::RuleScope;
    use std::path::Path;

    fn chunks_of(text: &str) -> (String, Vec<String>) {
        let (first, rest) = split_stop_chunks(text);
        (first, rest.into_iter().collect())
    }

    #[cfg(test)]
    fn test_state(data_dir: &Path, tx: mpsc::Sender<Job>) -> (Arc<HookState>, RuleManager) {
        let mgr = RuleManager::new(data_dir.to_path_buf());
        let state = Arc::new(HookState {
            buffer: Mutex::new(String::new()),
            ender: Mutex::new('!'),
            plain: RwLock::new(Vec::new()),
            matcher: RwLock::new(Matcher::new()),
            args: RwLock::new(Vec::new()),
            rules_mgr: mgr.clone(),
            manager: TriggerManager::new(data_dir.to_path_buf()),
            tx,
            pending_reveals: Mutex::new(VecDeque::new()),
            stats: Arc::new(StatsRegistry::new(None)),
        });
        NATIVE_INPUT_DISABLED.store(true, Ordering::SeqCst);
        (state, mgr)
    }

    #[cfg(test)]
    fn add_domain_rule(mgr: &RuleManager) {
        mgr.add_rule(
            "Fix domain".to_string(),
            "i.fix".to_string(),
            RuleScope::Line,
            vec![("x.com".to_string(), "fixup.com".to_string())],
            false,
        )
        .unwrap();
    }

    #[test]
    fn text_without_stop_tokens_stays_whole() {
        assert_eq!(
            chunks_of("Hello world, no markers here"),
            ("Hello world, no markers here".to_string(), vec![])
        );
        assert_eq!(chunks_of(""), (String::new(), vec![]));
    }

    #[test]
    fn stop_tokens_split_replacement_into_chunks() {
        let (first, rest) = chunks_of("Hello $1, welcome to $2!");
        assert_eq!(first, "Hello ");
        assert_eq!(rest, vec![", welcome to ".to_string(), "!".to_string()]);
        let (first, rest) = chunks_of("Dear $1\nBest, $2");
        assert_eq!(first, "Dear ");
        assert_eq!(rest, vec!["\nBest, ".to_string()]);
    }

    #[test]
    fn leading_and_trailing_stop_tokens_edge_cases() {
        let (first, rest) = chunks_of("$1 start");
        assert_eq!(first, "");
        assert_eq!(rest, vec![" start".to_string()]);
        let (first, rest) = chunks_of("end $1");
        assert_eq!(first, "end ");
        assert!(rest.is_empty());
    }

    #[test]
    fn multi_digit_stop_tokens_parse_greedily() {
        let (first, rest) = chunks_of("a$12b$3");
        assert_eq!(first, "a");
        assert_eq!(rest, vec!["b".to_string()]);
    }

    #[test]
    fn lone_dollar_is_literal_text() {
        let (first, rest) = chunks_of("cost is $a and $$");
        assert_eq!(first, "cost is $a and $$");
        assert!(rest.is_empty());
    }

    #[test]
    fn consecutive_stop_tokens_yield_empty_interior_chunks() {
        let (first, rest) = chunks_of("before$1$2after");
        assert_eq!(first, "before");
        assert_eq!(rest, vec![String::new(), "after".to_string()]);
    }

    #[test]
    fn reveal_state_roundtrip_through_pending() {
        let state = Arc::new(HookState {
            buffer: Mutex::new(String::new()),
            ender: Mutex::new('!'),
            plain: RwLock::new(Vec::new()),
            matcher: RwLock::new(Matcher::new()),
            args: RwLock::new(Vec::new()),
            rules_mgr: RuleManager::new(std::env::temp_dir().join("trigr-hook-test-data")),
            manager: TriggerManager::new(std::env::temp_dir().join("trigr-hook-test-data")),
            tx: {
                let (tx, rx) = mpsc::channel::<Job>();
                std::thread::spawn(move || {
                    while let Ok(job) = rx.recv() {
                        if let Job::Type { text: _, .. } = job {
                            break;
                        }
                    }
                });
                tx
            },
            pending_reveals: Mutex::new(VecDeque::new()),
            stats: Arc::new(StatsRegistry::new(None)),
        });
        NATIVE_INPUT_DISABLED.store(true, Ordering::SeqCst);
        assert!(state.pending_is_empty());
        let resolved = "Hello $1, welcome to $2!";
        let (first_chunk, rest_chunks) = split_stop_chunks(resolved);
        assert_eq!(first_chunk, "Hello ");
        let mut pending = state.pending_reveals.lock().unwrap();
        pending.clear();
        *pending = rest_chunks;
        drop(pending);
        assert_eq!(state.pop_pending_chunk().as_deref(), Some(", welcome to "));
        assert_eq!(state.pop_pending_chunk().as_deref(), Some("!"));
        assert!(state.pending_is_empty());
        assert!(state.pop_pending_chunk().is_none());
    }

    #[test]
    fn rule_added_after_build_fires_without_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        assert!(!try_apply_rule(&state, "buy milk via x.com nowi.fix"));
        add_domain_rule(&mgr);
        assert!(
            try_apply_rule(&state, "buy milk via x.com nowi.fix"),
            "a rule saved after build must fire on the very next ender press without any refresh"
        );
    }

    #[test]
    fn rule_plan_matches_region_body_and_backspace() {
        let dir = tempfile::tempdir().unwrap();
        let (_tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), _tx.clone());
        add_domain_rule(&mgr);
        let buffer = "buy milk via x.com nowi.fix";
        let region = rule_region(buffer, &RuleScope::Line, "i.fix");
        assert_eq!(region, buffer);
        let body = &region[..region.len() - "i.fix".len()];
        assert_eq!(body, "buy milk via x.com now");
        let rules = mgr.get_enabled_rules();
        let Some((transformed, chars_work)) =
            rule_plan_for_region(&rules[0], buffer, '!', false)
        else {
            panic!("region must carry the trigger");
        };
        assert_eq!(chars_work, buffer.chars().count());
        assert_eq!(transformed, "buy milk via fixup.com now");
        assert!(try_apply_rule(&state, buffer));
        assert!(
            rx.try_recv().is_err(),
            "the native path never sends typed jobs"
        );
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn enter_as_ender_fires_rules() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        *state.ender.lock().unwrap() = '\n';
        add_domain_rule(&mgr);
        state
            .buffer
            .lock()
            .unwrap()
            .push_str("buy milk via x.com nowi.fix");
        apply_event(RawEvent::Enter, &state);
        assert!(
            state.buffer.lock().unwrap().is_empty(),
            "ender press clears the buffer so the next line types clean"
        );
        assert!(rx.try_recv().is_err(), "no typed job in the native flow");
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn enter_ender_falls_back_to_newline_when_nothing_matches() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, _mgr) = test_state(dir.path(), tx);
        *state.ender.lock().unwrap() = '\n';
        state.buffer.lock().unwrap().push_str("hello");
        apply_event(RawEvent::Enter, &state);
        assert_eq!(*state.buffer.lock().unwrap(), "hello\n");
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn char_ender_still_fires_rules_and_clears() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        add_domain_rule(&mgr);
        state
            .buffer
            .lock()
            .unwrap()
            .push_str("buy milk via x.com nowi.fix");
        apply_event(RawEvent::Char('!'), &state);
        assert!(state.buffer.lock().unwrap().is_empty());
        assert!(rx.try_recv().is_err(), "no typed job in the native flow");
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn disabled_rule_stops_firing_without_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        let created = mgr
            .add_rule(
                "Fix domain".to_string(),
                "i.fix".to_string(),
                RuleScope::Line,
                vec![("x.com".to_string(), "fixup.com".to_string())],
                false,
            )
            .unwrap();
        assert!(try_apply_rule(&state, "buy milk via x.com nowi.fix"));
        assert!(state.buffer.lock().unwrap().is_empty());
        mgr.update_rule(created.id.clone(), None, None, None, None, None, Some(false))
            .unwrap();
        assert!(!try_apply_rule(&state, "buy milk via x.com nowi.fix"));
        mgr.delete_rule(created.id).unwrap();
        assert!(!try_apply_rule(&state, "buy milk via x.com nowi.fix"));
        assert!(
            rx.try_recv().is_err(),
            "no extra typing jobs after disable and delete"
        );
    }

    #[test]
    fn paste_capture_flows_through_rules_on_the_ender() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        add_domain_rule(&mgr);
        {
            let mut buf = state.buffer.lock().unwrap();
            buf.push_str("check out ");
            append_paste(&mut buf, "https://x.com/abc");
        }
        state.buffer.lock().unwrap().push_str(" i.fix");
        assert_eq!(
            state.buffer.lock().unwrap().as_str(),
            "check out https://x.com/abc i.fix"
        );
        let buf = state.buffer.lock().unwrap().clone();
        assert!(on_ender_event(&state, &buf));
        assert!(state.buffer.lock().unwrap().is_empty());
        assert_eq!(state.stats.snapshot().total, 0);
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn auto_fire_rule_fires_on_the_last_trigger_char() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        add_domain_rule(&mgr);
        assert!(try_apply_rule_fire(
            &state,
            "buy milk via x.com nowi.fix"
        ));
        assert!(state.buffer.lock().unwrap().is_empty());
        assert!(rx.try_recv().is_err(), "no typed job in the native flow");
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn ender_only_rule_ignores_auto_fire() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, _rx) = mpsc::channel::<Job>();
        let (state, mgr) = test_state(dir.path(), tx);
        let created = mgr
            .add_rule(
                "Fix domain".to_string(),
                "i.fix".to_string(),
                RuleScope::Line,
                vec![("x.com".to_string(), "fixup.com".to_string())],
                false,
            )
            .unwrap();
        mgr.set_rule_auto_fire(&created.id, false).unwrap();
        state
            .buffer
            .lock()
            .unwrap()
            .push_str("buy milk via x.com nowi.fix");
        assert!(!try_apply_rule_fire(
            &state,
            &state.buffer.lock().unwrap().clone()
        ));
        assert!(!state.buffer.lock().unwrap().is_empty());
        let buf = state.buffer.lock().unwrap().clone();
        assert!(try_apply_rule(&state, &buf));
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn append_paste_normalizes_line_breaks() {
        let mut buf = String::new();
        append_paste(&mut buf, "a\r\nb\rc");
        assert_eq!(buf, "a\nb\nc");
    }

    #[test]
    fn append_paste_ignores_empty_clipboards() {
        let mut buf = "keep".to_string();
        append_paste(&mut buf, "");
        assert_eq!(buf, "keep");
        append_paste(&mut buf, "\r\n");
        assert_eq!(buf, "keep\n");
        EXPANDING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn append_paste_caps_at_the_char_limit() {
        let mut buf = String::new();
        append_paste(&mut buf, &"x".repeat(PASTE_MAX_CHARS + 1000));
        assert_eq!(buf.chars().count(), PASTE_MAX_CHARS);
        let mut buf = String::new();
        append_paste(&mut buf, &"é".repeat(PASTE_MAX_CHARS + 1000));
        assert_eq!(buf.chars().count(), PASTE_MAX_CHARS);
        assert_eq!(buf, "é".repeat(PASTE_MAX_CHARS));
    }

    #[test]
    fn paste_event_gates_on_expanding_in_the_dispatch_loop() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, _rx) = mpsc::channel::<Job>();
        let (state, _mgr) = test_state(dir.path(), tx);
        EXPANDING.store(true, Ordering::SeqCst);
        on_paste(&state);
        assert!(state.buffer.lock().unwrap().is_empty());
        EXPANDING.store(false, Ordering::SeqCst);
    }

    static HOTKEY_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn hotkey_swap_test_combo(vk: &str) -> u32 {
        crate::launcher::launcher_combo_from_keystroke(true, false, true, false, vk).unwrap()
    }

    unsafe fn hold_spare_hotkey(packed: u32, id: i32) -> bool {
        RegisterHotKey(
            core::ptr::null_mut(),
            id,
            crate::launcher::launcher_combo_mods(packed),
            crate::launcher::launcher_combo_vk(packed),
        ) != 0
    }

    unsafe fn release_spare_hotkey(id: i32) {
        UnregisterHotKey(core::ptr::null_mut(), id);
    }

    #[test]
    fn combo_swap_registers_free_combo_by_id() {
        let _guard = HOTKEY_TEST_LOCK.lock().unwrap();
        LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
        LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
        unsafe {
            let target = hotkey_swap_test_combo("f13");
            if !hold_spare_hotkey(target, 91) {
                release_spare_hotkey(91);
                return;
            }
            assert!(
                !attempt_combo_swap(target),
                "a combo held elsewhere must be reported taken"
            );
            assert_eq!(LAUNCHER_COMBO.load(Ordering::SeqCst), 0);
            release_spare_hotkey(91);
            assert!(attempt_combo_swap(target));
            assert_eq!(
                LAUNCHER_COMBO.load(Ordering::SeqCst),
                0,
                "a swap while the launcher is disabled must not leave an active registration"
            );
            assert_eq!(LAUNCHER_COMBO_LAST.load(Ordering::SeqCst), target);
            LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
            LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
        }
    }

    #[test]
    fn failed_swap_keeps_the_old_combo_functioning() {
        let _guard = HOTKEY_TEST_LOCK.lock().unwrap();
        LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
        LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
        unsafe {
            let active = hotkey_swap_test_combo("f14");
            if !register_packed(active) {
                release_spare_hotkey(HOTKEY_CTRL_ID);
                LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
                LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
                return;
            }
            let taken = hotkey_swap_test_combo("f15");
            assert_ne!(taken, active);
            if !hold_spare_hotkey(taken, 92) {
                release_spare_hotkey(HOTKEY_CTRL_ID);
                release_spare_hotkey(92);
                LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
                LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
                return;
            }
            let was_active = LAUNCHER_COMBO.load(Ordering::SeqCst);
            assert!(!attempt_combo_swap(taken));
            assert_eq!(
                LAUNCHER_COMBO.load(Ordering::SeqCst),
                was_active,
                "a failed swap restores the old registration"
            );
            release_spare_hotkey(92);
            assert!(attempt_combo_swap(taken));
            assert_eq!(LAUNCHER_COMBO.load(Ordering::SeqCst), taken);
            assert_eq!(LAUNCHER_COMBO_LAST.load(Ordering::SeqCst), taken);
            unregister_packed();
            assert_eq!(LAUNCHER_COMBO.load(Ordering::SeqCst), 0);
            LAUNCHER_COMBO.swap(0, Ordering::SeqCst);
            LAUNCHER_COMBO_LAST.swap(0, Ordering::SeqCst);
        }
    }
}
