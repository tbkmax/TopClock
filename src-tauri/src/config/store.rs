use crate::{
    addons::runtime::epoch_ms,
    addons::{self, progress_countdown_options, timer_options, CounterSession, TimerSession},
    config::{
        model::{ClockSettings, PersistedConfig},
        validation::valid_settings,
    },
};
use std::io::Write;
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(crate) fn save_config(settings_path: &Path, config: &PersistedConfig) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(config).map_err(|error| error.to_string())?;
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = settings_path.with_file_name(format!(".settings-{}.tmp", Uuid::new_v4()));
    let result = (|| {
        let mut file = fs::File::create(&temporary).map_err(|error| error.to_string())?;
        file.write_all(&data).map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        fs::rename(&temporary, settings_path).map_err(|error| error.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn legacy_settings_path(settings_path: &Path) -> Option<PathBuf> {
    Some(
        settings_path
            .parent()?
            .parent()?
            .join("com.maxtc.topclock")
            .join("settings.json"),
    )
}

pub(crate) fn has_prior_settings(settings_path: &Path) -> bool {
    settings_path.exists()
        || legacy_settings_path(settings_path).is_some_and(|path| path.exists())
}

pub(crate) fn load_config(settings_path: &Path) -> PersistedConfig {
    if !settings_path.exists() {
        if let Some(legacy_path) = legacy_settings_path(settings_path) {
            if legacy_path.exists() {
                if let Some(parent) = settings_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(&legacy_path, &settings_path);
            }
        }
    }
    let mut config = fs::read(&settings_path)
        .ok()
        .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
        .and_then(|raw| {
            serde_json::from_value::<PersistedConfig>(raw.clone())
                .ok()
                .or_else(|| {
                    let mut recovered = raw.clone();
                    recovered.as_object_mut()?.remove("counter_session");
                    serde_json::from_value::<PersistedConfig>(recovered).ok()
                })
                .or_else(|| {
                    let mut recovered = raw.clone();
                    recovered.as_object_mut()?.remove("progress_timer_sessions");
                    recovered.as_object_mut()?.remove("counter_session");
                    serde_json::from_value::<PersistedConfig>(recovered).ok()
                })
                .or_else(|| {
                    let mut recovered = raw;
                    let object = recovered.as_object_mut()?;
                    object.remove("addons");
                    object.remove("timer_session");
                    object.remove("progress_timer_sessions");
                    object.remove("counter_session");
                    serde_json::from_value::<PersistedConfig>(recovered).ok()
                })
        })
        .unwrap_or_default();
    if !addons::valid_addons(&config.settings.addons) {
        config.settings.addons.clear();
        config.settings.addon_pairs.clear();
        config.timer_session = TimerSession::default();
        config.progress_timer_sessions.clear();
    }
    // A downgraded build can edit the flat instances without knowing about pairs.
    // Keep those instances and dissolve only links that no longer describe a pair.
    config
        .settings
        .addon_pairs
        .retain(|pair| addons::valid_pairs(&config.settings.addons, std::slice::from_ref(pair)));
    let mut retained = Vec::new();
    for pair in config.settings.addon_pairs.drain(..) {
        retained.push(pair);
        if !addons::valid_pairs(&config.settings.addons, &retained) {
            retained.pop();
        }
    }
    config.settings.addon_pairs = retained;
    if !valid_settings(&config.settings) {
        config.settings = ClockSettings::default();
    }
    if config.settings.shortcuts.quit == "Ctrl+Q" {
        config.settings.shortcuts.quit = "Ctrl+Alt+Q".into();
    }
    if config.settings.timer_addon_enabled
        && !config
            .settings
            .addons
            .iter()
            .any(|addon| addon.kind == "timer")
    {
        config.settings.addons.push(addons::legacy_timer());
    }
    config.settings.timer_addon_enabled = false;
    if config.timer_session.running != config.timer_session.started_at_ms.is_some()
        || (config.timer_session.running && config.timer_session.finished)
    {
        config.timer_session = TimerSession::default();
    }
    if let Some((mode, duration)) = timer_options(&config.settings.addons) {
        let mode = mode.to_owned();
        config.timer_session.normalize(epoch_ms(), &mode, duration);
    } else {
        config.timer_session = TimerSession::default();
    }
    let countdowns = progress_countdown_options(&config.settings.addons);
    let now_ms = epoch_ms();
    config.progress_timer_sessions.retain(|id, session| {
        if !countdowns.contains_key(id)
            || session.running != session.started_at_ms.is_some()
            || (session.running && session.finished)
        {
            return false;
        }
        session.normalize(now_ms, "countdown", countdowns[id]);
        // Older persisted sessions predate the explicit edit lock.
        session.restore_progress_started();
        true
    });
    if !config.legacy_counter_session.valid() {
        config.legacy_counter_session = CounterSession::default();
    } else if config.legacy_counter_session.running {
        // A previous process did not complete its normal quit path. Keep the
        // saved checkpoint, but never count time while TopClock was closed.
        config.legacy_counter_session.running = false;
        config.legacy_counter_session.started_at_ms = None;
    }
    config
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn first_run_detection_preserves_current_and_legacy_installations() {
        let root = std::env::temp_dir().join(format!("topclock-first-run-{}", Uuid::new_v4()));
        let current = root.join("topclock").join("settings.json");
        let legacy = root.join("com.maxtc.topclock").join("settings.json");

        assert!(!has_prior_settings(&current));
        fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        fs::write(&legacy, b"{}").unwrap();
        assert!(has_prior_settings(&current));
        fs::remove_file(&legacy).unwrap();
        fs::create_dir_all(current.parent().unwrap()).unwrap();
        fs::write(&current, b"{}").unwrap();
        assert!(has_prior_settings(&current));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loading_without_counter_addon_retains_saved_balance() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("topclock-counter-{nonce}.json"));
        let mut config = PersistedConfig::default();
        config.legacy_counter_session.value_ms = 60_000;
        config.legacy_counter_session.direction = 1;
        config.legacy_counter_session.running = true;
        config.legacy_counter_session.started_at_ms = Some(1_000);
        let mut legacy = serde_json::to_value(&config).unwrap();
        legacy["counter_session"] = serde_json::json!({
            "value_ms": 60_000, "direction": 1, "running": true,
            "started_at_ms": 1_000
        });
        fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();

        let loaded = load_config(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.settings.addons.is_empty());
        assert_eq!(loaded.legacy_counter_session.value_ms, 60_000);
        assert!(!loaded.legacy_counter_session.running);
        assert_eq!(loaded.legacy_counter_session.started_at_ms, None);
    }

    #[test]
    fn replacing_settings_omits_legacy_counter_and_keeps_valid_json() {
        let path = std::env::temp_dir().join(format!("topclock-settings-{}.json", Uuid::new_v4()));
        let mut config = PersistedConfig::default();
        config.legacy_counter_session.value_ms = 123_000;
        save_config(&path, &config).unwrap();
        config.settings.font_size = 70;
        save_config(&path, &config).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["font_size"], 70);
        assert!(saved.get("counter_session").is_none());
        fs::remove_file(path).unwrap();
    }
}
