//! Global keyboard hook + expansion pipeline.
//!
//! Parity with the 0.1.x `listener.rs`, restructured:
//! - matching uses the reverse-trie [`Matcher`] instead of scanning every
//!   trigger on every keystroke, and no longer clones the buffer per char;
//! - expansions run on one persistent worker thread fed over a channel
//!   instead of spawning a thread per trigger hit;
//! - args-mode triggers from packages now participate (0.1.x silently
//!   ignored package args-mode triggers);
//! - the ender char is settable at runtime without restarting the hook.

use crate::{
    matcher::{Matcher, TriggerIdx},
    package::PackageManager,
    trigger::{Trigger, TriggerManager},
};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use rdev::{listen, Event, EventType, Key as RdevKey};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex, RwLock,
};

static EXPANDING: AtomicBool = AtomicBool::new(false);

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
    /// Start the rdev listener thread and the expansion worker thread.
    /// Returns a handle; call [`Expander::refresh`] after any trigger,
    /// global-var or package mutation so the matcher picks it up.
    pub fn start(manager: TriggerManager, package_mgr: PackageManager) -> Arc<Self> {
        let (tx, rx) = mpsc::channel::<Job>();

        // Worker: backspaces over the trigger and types the replacement.
        std::thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                std::thread::sleep(std::time::Duration::from_millis(30));
                expand_text(job.backspace_count, &job.text);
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

        // Listener: mirrors 0.1.x keyboard semantics exactly.
        let listen_state = state;
        std::thread::spawn(move || {
            let _ = listen(move |event| {
                if EXPANDING.load(Ordering::SeqCst) {
                    return;
                }
                let EventType::KeyPress(key) = event.event_type else {
                    return;
                };
                match key {
                    RdevKey::ControlLeft | RdevKey::ControlRight => KEY_STATE.with(|s| s.ctrl.set(true)),
                    RdevKey::Alt | RdevKey::AltGr => KEY_STATE.with(|s| s.alt.set(true)),
                    RdevKey::Backspace => {
                        if KEY_STATE.with(|s| s.ctrl.get()) {
                            let mut buf = listen_state.buffer.lock().unwrap();
                            strip_last_word(&mut buf);
                        } else {
                            listen_state.buffer.lock().unwrap().pop();
                        }
                    }
                    RdevKey::Escape => {
                        listen_state.buffer.lock().unwrap().clear();
                    }
                    RdevKey::Space | RdevKey::Return | RdevKey::Tab => {
                        if !KEY_STATE.with(|s| s.ctrl.get()) && !KEY_STATE.with(|s| s.alt.get()) {
                            let sep = match key {
                                RdevKey::Space => " ",
                                RdevKey::Return => "\n",
                                RdevKey::Tab => "\t",
                                _ => "",
                            };
                            on_separator(&listen_state, sep);
                        }
                    }
                    _ => on_char(&event, &listen_state),
                }
            });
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

/// Ctrl/Alt latch shared by the rdev callback thread. thread_local keeps the
/// 0.1.x semantics (modifier state tracked per callback invocation context)
/// while avoiding Arc litter.
struct KeyState {
    ctrl: std::cell::Cell<bool>,
    alt: std::cell::Cell<bool>,
}
thread_local! {
    static KEY_STATE: KeyState = KeyState { ctrl: const { std::cell::Cell::new(false) }, alt: const { std::cell::Cell::new(false) } };
}

fn modifier_held() -> bool {
    KEY_STATE.with(|s| s.ctrl.get() || s.alt.get())
}

fn on_char(event: &Event, state: &Arc<HookState>) {
    if modifier_held() {
        return;
    }
    let Some(name) = &event.name else { return };
    let chars: Vec<char> = name.chars().collect();
    if chars.len() != 1 {
        return;
    }
    let c = chars[0];
    if c.is_control() {
        return;
    }

    // Ender char finalizes an args-mode capture (never buffered).
    if c == *state.ender.lock().unwrap() {
        let buf = state.buffer.lock().unwrap().clone();
        if try_expand_with_args(state, &buf) {
            state.buffer.lock().unwrap().clear();
        }
        return;
    }

    {
        let mut buf = state.buffer.lock().unwrap();
        buf.push(c);
        // Walk the trie against the live buffer — no clone unless we hit.
        if let Some(idx) = state.matcher.read().unwrap().find_suffix(&buf) {
            let trigger = state.plain.read().unwrap()[idx as usize].clone();
            let backspace = trigger.trigger_text.chars().count();
            dispatch(state, backspace, &trigger);
        }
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
            let resolved = state.manager.clone().resolve_replacement_with_args(trigger, &args);
            let _ = state.tx.send(Job { backspace_count: backspace, text: resolved });
            EXPANDING.store(true, Ordering::SeqCst);
            return true;
        }
    }
    false
}

fn dispatch(state: &Arc<HookState>, backspace_count: usize, trigger: &Trigger) {
    let resolved = state.manager.clone().resolve_replacement(trigger);
    let _ = state.tx.send(Job {
        backspace_count,
        text: resolved,
    });
    EXPANDING.store(true, Ordering::SeqCst);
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
