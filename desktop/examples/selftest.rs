//! Injection self-test (run with: cargo run --release -p trigr --example selftest)
//! Sends real SendInput keystrokes while the main trigr app (running separately
//! with TRIGR_DEBUG=1) reports whether its low-level hook still sees them.
//!
//! Phases: inject "AAAA" (hook liveness) -> inject "e.home" (full pipeline)
//!         -> inject "BBBB" (did the hook survive the expansion?) -> Return key.
//!
//! Focus an expendable window (untitled Notepad) BEFORE running.

use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::thread::sleep;
use std::time::Duration;

fn enigo() -> Enigo {
    Enigo::new(&Settings::default()).expect("enigo init")
}

fn inject(enigo: &mut Enigo, text: &str) {
    for c in text.chars() {
        let _ = enigo.text(&c.to_string());
        sleep(Duration::from_millis(40));
    }
}

fn main() {
    println!("selftest: waiting 2s (focus the expendable window)...");
    sleep(Duration::from_secs(2));

    let mut enigo = enigo();
    println!("selftest: phase1 injecting AAAA");
    inject(&mut enigo, "AAAA");
    sleep(Duration::from_millis(600));

    println!("selftest: phase2 injecting e.home");
    inject(&mut enigo, "e.home");
    sleep(Duration::from_millis(600));

    println!("selftest: phase3 injecting BBBB");
    inject(&mut enigo, "BBBB");
    sleep(Duration::from_millis(600));

    println!("selftest: phase4 pressing Return (virtual key)");
    let _ = enigo.key(Key::Return, Direction::Click);
    println!("selftest: done");
}
