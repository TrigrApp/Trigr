//! trigr-engine — the text-expansion engine.
//!
//! Pure-Rust layer shared by the desktop app: trigger storage, package
//! management, the Trill script language, and the keyboard-hook expansion
//! pipeline. No Tauri, no webview.

pub mod hook;
pub mod matcher;
pub mod package;
pub mod script;
pub mod settings;
pub mod trigger;

pub use hook::Expander;
pub use package::PackageManager;
pub use trigger::{GlobalVar, Trigger, TriggerManager, TriggerVar};
