//! Local Rust panic reports. Normal application and input activity is not logged.
use chrono::Local;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

const MAX_EVENT_CHARS: usize = 1024;
static CRASH_PATH: OnceLock<PathBuf> = OnceLock::new();
static WRITE_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let event = info.location().map_or_else(
            || "rust-panic unknown-location".to_owned(),
            |location| format!("rust-panic {}:{}", location.file(), location.line()),
        );
        record_panic(&event);
        previous(info);
    }));
}

pub(crate) fn init(settings_path: &Path) {
    if let Some(parent) = settings_path.parent() {
        delete_legacy_logs(parent);
        let _ = CRASH_PATH.set(parent.join("topclock-crash.log"));
    }
}

fn delete_legacy_logs(directory: &Path) {
    for name in ["topclock.log", "topclock.log.old"] {
        // A locked or inaccessible file can be retried on the next launch.
        let _ = fs::remove_file(directory.join(name));
    }
}

fn record_panic(event: &str) {
    let Some(path) = CRASH_PATH.get() else { return };
    let Ok(_guard) = WRITE_LOCK.try_lock() else {
        return;
    };
    let _ = write_crash_report(path, event);
}

fn write_crash_report(path: &Path, event: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bounded_event: String = event.chars().take(MAX_EVENT_CHARS).collect();
    let report = format!(
        "{} pid={} version={} {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S%.3f %:z"),
        std::process::id(),
        env!("CARGO_PKG_VERSION"),
        bounded_event,
    );
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)?
        .write_all(report.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_directory() -> PathBuf {
        std::env::temp_dir().join(format!("topclock-crash-test-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn removes_only_legacy_logs() {
        let directory = test_directory();
        fs::create_dir_all(&directory).unwrap();
        for name in [
            "topclock.log",
            "topclock.log.old",
            "topclock-crash.log",
            "settings.json",
        ] {
            fs::write(directory.join(name), name).unwrap();
        }

        delete_legacy_logs(&directory);

        assert!(!directory.join("topclock.log").exists());
        assert!(!directory.join("topclock.log.old").exists());
        assert!(directory.join("topclock-crash.log").exists());
        assert!(directory.join("settings.json").exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn crash_report_replaces_prior_report_and_limits_event() {
        let directory = test_directory();
        let path = directory.join("topclock-crash.log");
        write_crash_report(&path, "first panic").unwrap();
        write_crash_report(&path, &"x".repeat(MAX_EVENT_CHARS + 100)).unwrap();

        let report = fs::read_to_string(&path).unwrap();
        assert!(!report.contains("first panic"));
        assert!(report.ends_with(&format!("{}\n", "x".repeat(MAX_EVENT_CHARS))));
        assert_eq!(report.lines().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }
}
