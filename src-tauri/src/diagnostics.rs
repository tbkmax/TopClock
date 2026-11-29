//! Small local breadcrumbs for investigating an unexpected process exit.
//! An access violation cannot run Rust cleanup, so the last recorded event is
//! evidence of activity, not proof of which operation caused the crash.
use chrono::Local;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::UNIX_EPOCH,
};

const MAX_LOG_BYTES: u64 = 256 * 1024;
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static WRITE_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location() {
            record(&format!(
                "rust-panic {}:{}",
                location.file(),
                location.line()
            ));
        } else {
            record("rust-panic unknown-location");
        }
        previous(info);
    }));
}

pub(crate) fn init(settings_path: &Path) {
    if let Some(parent) = settings_path.parent() {
        if LOG_PATH.set(parent.join("topclock.log")).is_ok() {
            let executable_modified_ms = std::env::current_exe()
                .ok()
                .and_then(|path| fs::metadata(path).ok())
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis());
            record(&format!(
                "process-start version={} executable-modified-ms={}",
                env!("CARGO_PKG_VERSION"),
                executable_modified_ms
                    .map_or_else(|| "unknown".to_owned(), |time| time.to_string())
            ));
        }
    }
}

pub(crate) fn record(event: &str) {
    let Some(path) = LOG_PATH.get() else { return };
    let Ok(_guard) = WRITE_LOCK.try_lock() else {
        return;
    };
    let line = format!(
        "{} pid={} {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S%.3f %:z"),
        std::process::id(),
        event,
    );
    let _ = append_bounded(path, line.as_bytes());
}

fn append_bounded(path: &Path, line: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::metadata(path)
        .is_ok_and(|metadata| metadata.len().saturating_add(line.len() as u64) > MAX_LOG_BYTES)
    {
        let old = path.with_extension("log.old");
        if old.exists() {
            fs::remove_file(&old)?;
        }
        fs::rename(path, old)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_before_the_current_log_exceeds_its_limit() {
        let directory =
            std::env::temp_dir().join(format!("topclock-log-test-{}", uuid::Uuid::new_v4()));
        let path = directory.join("topclock.log");
        append_bounded(&path, &vec![b'a'; MAX_LOG_BYTES as usize]).unwrap();
        append_bounded(&path, b"next event\n").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"next event\n");
        assert_eq!(
            fs::metadata(path.with_extension("log.old")).unwrap().len(),
            MAX_LOG_BYTES
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
