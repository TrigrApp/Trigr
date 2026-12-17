pub mod hook;
pub mod launcher;
pub mod matcher;
pub mod package;
pub mod quiet;
pub mod rules;
pub mod script;
pub mod settings;
pub mod stats;
pub mod trigger;

pub use hook::Expander;
pub use launcher::{LauncherCandidate, LauncherMatch};
pub use package::PackageManager;
pub use quiet::{
    RunningApp, RunningAppScan, current_foreground_exe, is_foreground_quiet, list_running_apps,
    normalize_quiet_list, quiet_apps, quiet_enabled, quiet_matches, quiet_name, set_quiet_apps,
    set_quiet_enabled,
};
pub use rules::{apply_rule, clean_chars_scope, rule_region, Rule, RuleManager, RuleScope};
pub use stats::{StatsData, StatsRegistry};
pub use trigger::{GlobalVar, Trigger, TriggerManager, TriggerVar};
