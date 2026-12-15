pub mod hook;
pub mod matcher;
pub mod package;
pub mod script;
pub mod settings;
pub mod trigger;

pub use hook::Expander;
pub use package::PackageManager;
pub use trigger::{GlobalVar, Trigger, TriggerManager, TriggerVar};
