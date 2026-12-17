use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const STATS_FILENAME: &str = "stats.json";
pub const TRIGGER_KEY_PREFIX: &str = "t:";
pub const RULE_KEY_PREFIX: &str = "r:";
const FLUSH_MIN_INTERVAL: Duration = Duration::from_secs(5);
const DAYS_RETAINED: usize = 30;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StatsData {
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub chars_replaced: u64,
    #[serde(default)]
    pub per_trigger: BTreeMap<String, u64>,
    #[serde(default)]
    pub daily: BTreeMap<String, u64>,
}

impl StatsData {
    pub fn today_count(&self) -> u64 {
        *self.daily.get(&today_key()).unwrap_or(&0)
    }
}

pub struct StatsRegistry {
    path: Option<PathBuf>,
    cell: Mutex<StatsCell>,
    last_flush: Mutex<Option<Instant>>,
}

struct StatsCell {
    data: StatsData,
    dirty: bool,
}

pub fn stats_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("TRIGR_DATA_DIR") {
        return Some(PathBuf::from(dir).join(STATS_FILENAME));
    }
    crate::settings::get_settings_path()
        .and_then(|p| p.parent().map(|parent| parent.join(STATS_FILENAME)))
}

pub fn load_stats(path: Option<PathBuf>) -> StatsData {
    let Some(path) = path else {
        return StatsData::default();
    };
    read_stats_file(&path)
}

fn read_stats_file(path: &PathBuf) -> StatsData {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str::<StatsData>(&content).ok())
        .unwrap_or_default()
}

pub fn today_key() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

pub fn shifted_day_key(days_back: i64) -> String {
    (Utc::now().date_naive() - chrono::Duration::days(days_back.max(0)))
        .format("%Y-%m-%d")
        .to_string()
}

pub fn prune_daily(daily: &mut BTreeMap<String, u64>, keep: usize) {
    if keep == 0 || daily.len() <= keep {
        return;
    }
    let cutoff = daily
        .keys()
        .rev()
        .nth(keep - 1)
        .cloned()
        .unwrap_or_default();
    let stale: Vec<String> = daily
        .keys()
        .filter(|key| key.as_str() < cutoff.as_str())
        .cloned()
        .collect();
    for key in stale {
        daily.remove(&key);
    }
}

impl StatsRegistry {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: path.clone(),
            cell: Mutex::new(StatsCell {
                data: load_stats(path),
                dirty: false,
            }),
            last_flush: Mutex::new(None),
        }
    }

    pub fn snapshot(&self) -> StatsData {
        self.cell.lock().unwrap().data.clone()
    }

    pub fn record_expansion(
        &self,
        counted: bool,
        key: &str,
        chars_deleted: usize,
        chars_typed: usize,
    ) {
        if !counted {
            return;
        }
        let due_snapshot = {
            let mut cell = self.cell.lock().unwrap();
            cell.data.total += 1;
            cell.data.chars_replaced += (chars_deleted + chars_typed) as u64;
            *cell.data.per_trigger.entry(key.to_string()).or_default() += 1;
            let day = today_key();
            *cell.data.daily.entry(day).or_default() += 1;
            cell.dirty = true;
            let throttle_open = self
                .last_flush
                .lock()
                .unwrap()
                .map(|t| t.elapsed() >= FLUSH_MIN_INTERVAL)
                .unwrap_or(true);
            if throttle_open {
                Some(cell.data.clone())
            } else {
                None
            }
        };
        if let Some(snapshot) = due_snapshot {
            self.write_snapshot(&snapshot);
            *self.last_flush.lock().unwrap() = Some(Instant::now());
        }
    }

    pub fn flush(&self) {
        let snapshot = {
            let cell = self.cell.lock().unwrap();
            if cell.dirty {
                Some(cell.data.clone())
            } else {
                None
            }
        };
        let Some(snapshot) = snapshot else {
            return;
        };
        self.write_snapshot(&snapshot);
    }

    fn write_snapshot(&self, snapshot: &StatsData) {
        let Some(path) = &self.path else {
            return;
        };
        let Ok(content) = serde_json::to_string_pretty(snapshot) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, content);
        let mut cell = self.cell.lock().unwrap();
        let mut pruned = cell.data.clone();
        prune_daily(&mut pruned.daily, DAYS_RETAINED);
        cell.data = pruned;
        cell.dirty = false;
    }
}



impl Drop for StatsRegistry {
    fn drop(&mut self) {
        let dirty = self.cell.get_mut().map(|cell| cell.dirty).unwrap_or(false);
        if dirty {
            self.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting_updates_every_bucket() {
        let reg = StatsRegistry::new(None);
        reg.record_expansion(true, "t:abc", 4, 11);
        reg.record_expansion(true, "t:abc", 4, 11);
        reg.record_expansion(true, "r:def", 10, 20);
        let snap = reg.snapshot();
        assert_eq!(snap.total, 3);
        assert_eq!(snap.chars_replaced, 60);
        assert_eq!(snap.per_trigger.get("t:abc").copied(), Some(2));
        assert_eq!(snap.per_trigger.get("r:def").copied(), Some(1));
        assert_eq!(snap.today_count(), 3);
        assert_eq!(snap.daily.len(), 1);
        assert_eq!(snap.daily.get(&today_key()).copied(), Some(3));
    }

    #[test]
    fn suppressed_events_do_not_count() {
        let reg = StatsRegistry::new(None);
        reg.record_expansion(false, "t:abc", 4, 11);
        reg.record_expansion(false, "r:def", 1, 1);
        let snap = reg.snapshot();
        assert_eq!(snap.total, 0);
        assert_eq!(snap.chars_replaced, 0);
        assert!(snap.per_trigger.is_empty());
        assert!(snap.daily.is_empty());
    }

    #[test]
    fn daily_map_prunes_to_the_recent_window() {
        let mut daily = BTreeMap::new();
        for day in 1..=45 {
            let date = (Utc::now().date_naive() - chrono::Duration::days(day))
                .format("%Y-%m-%d")
                .to_string();
            daily.insert(date, day as u64);
        }
        daily.insert(today_key(), 7);
        prune_daily(&mut daily, DAYS_RETAINED);
        assert_eq!(daily.len(), DAYS_RETAINED);
        assert_eq!(daily.get(&today_key()).copied(), Some(7));
        let oldest = daily.keys().next().unwrap().clone();
        let floor = (Utc::now().date_naive() - chrono::Duration::days(DAYS_RETAINED as i64))
            .format("%Y-%m-%d")
            .to_string();
        assert!(oldest > floor, "oldest kept {oldest} vs floor {floor}");
    }

    #[test]
    fn first_record_flushes_at_once_then_throttles() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(STATS_FILENAME);
        let reg = StatsRegistry::new(Some(path.clone()));
        reg.record_expansion(true, "t:abc", 1, 1);
        assert!(path.exists());
        assert_eq!(load_stats(Some(path.clone())).total, 1);
        *reg.last_flush.lock().unwrap() = Some(Instant::now());
        reg.record_expansion(true, "t:abc", 1, 1);
        assert_eq!(load_stats(Some(path.clone())).total, 1);
        let past = Instant::now() - Duration::from_millis(FLUSH_MIN_INTERVAL.as_millis() as u64 + 1);
        *reg.last_flush.lock().unwrap() = Some(past);
        reg.record_expansion(true, "t:abc", 1, 1);
        assert_eq!(load_stats(Some(path)).total, 3);
        assert_eq!(reg.snapshot().total, 3);
    }

    #[test]
    fn drop_flushes_pending_dirty_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(STATS_FILENAME);
        let reg = StatsRegistry::new(Some(path.clone()));
        reg.record_expansion(true, "r:xyz", 8, 22);
        assert_eq!(load_stats(Some(path.clone())).total, 1);
        *reg.last_flush.lock().unwrap() = Some(Instant::now());
        reg.record_expansion(true, "r:xyz", 8, 22);
        assert_eq!(
            load_stats(Some(path.clone())).total,
            1,
            "throttled record must not rewrite the file"
        );
        assert_eq!(reg.snapshot().total, 2);
        drop(reg);
        let snap = load_stats(Some(path));
        assert_eq!(snap.total, 2);
        assert_eq!(snap.chars_replaced, 60);
    }

    #[test]
    fn corrupted_stats_file_falls_back_to_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(STATS_FILENAME);
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(load_stats(Some(path)), StatsData::default());
    }
}
