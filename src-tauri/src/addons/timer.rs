use super::{instance::AddonInstance, session::TimerSession};
use serde_json::{Map, Value};

pub(crate) fn legacy_timer() -> AddonInstance {
    AddonInstance {
        id: "timer".into(),
        kind: "timer".into(),
        enabled: true,
        modifier_only: false,
        placement: "below".into(),
        size_percent: 30,
        options: serde_json::json!({"mode":"countdown","duration_seconds":300}),
    }
}

pub(crate) fn timer_options(addons: &[AddonInstance]) -> Option<(&str, u64)> {
    addons
        .iter()
        .find(|addon| addon.kind == "timer" && addon.enabled)
        .and_then(|addon| {
            Some((
                addon.options.get("mode")?.as_str()?,
                addon.options.get("duration_seconds")?.as_u64()?,
            ))
        })
}

pub(super) fn valid_options(options: &Map<String, Value>) -> bool {
    (2..=4).contains(&options.len())
        && options.keys().all(|key| {
            matches!(
                key.as_str(),
                "mode" | "duration_seconds" | "show_after_start" | "hide_finished_after_30_seconds"
            )
        })
        && options.get("show_after_start").is_none_or(Value::is_boolean)
        && options.get("hide_finished_after_30_seconds").is_none_or(Value::is_boolean)
        && matches!(
            options.get("mode").and_then(Value::as_str),
            Some("countdown" | "stopwatch")
        )
        && options
            .get("duration_seconds")
            .and_then(Value::as_u64)
            .is_some_and(|seconds| (1..=359_999).contains(&seconds))
}

pub(super) fn apply_action(
    session: &mut TimerSession,
    action: &str,
    now_ms: u64,
    mode: &str,
    duration: u64,
) -> Result<(), String> {
    match action {
        "toggle" => {
            session.toggle(now_ms, mode, duration);
            session.has_started = true;
        }
        "reset" => *session = TimerSession::default(),
        _ => return Err("Unknown timer action".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_remembers_a_paused_start_until_reset() {
        let mut session = TimerSession::default();
        apply_action(&mut session, "toggle", 1_000, "countdown", 300).unwrap();
        apply_action(&mut session, "toggle", 1_000, "countdown", 300).unwrap();
        assert!(!session.running);
        assert_eq!(session.elapsed_ms, 0);
        assert!(session.has_started);
        apply_action(&mut session, "reset", 1_000, "countdown", 300).unwrap();
        assert!(!session.has_started);
    }

    #[test]
    fn optional_visibility_setting_keeps_legacy_timer_valid() {
        let mut options = serde_json::json!({"mode":"countdown","duration_seconds":300});
        assert!(valid_options(options.as_object().unwrap()));
        options["show_after_start"] = serde_json::json!(false);
        assert!(valid_options(options.as_object().unwrap()));
        options["show_after_start"] = serde_json::json!(true);
        assert!(valid_options(options.as_object().unwrap()));
        options["hide_finished_after_30_seconds"] = serde_json::json!(false);
        assert!(valid_options(options.as_object().unwrap()));
        options["hide_finished_after_30_seconds"] = serde_json::json!("false");
        assert!(!valid_options(options.as_object().unwrap()));
        options.as_object_mut().unwrap().remove("hide_finished_after_30_seconds");
        options["show_after_start"] = serde_json::json!("true");
        assert!(!valid_options(options.as_object().unwrap()));
        options.as_object_mut().unwrap().remove("show_after_start");
        options["unknown"] = serde_json::json!(true);
        assert!(!valid_options(options.as_object().unwrap()));
    }

    #[test]
    fn visibility_edit_does_not_reset_a_running_session() {
        let old = vec![legacy_timer()];
        let mut new = old.clone();
        new[0].options["show_after_start"] = serde_json::json!(true);
        let mut session = TimerSession::default();
        apply_action(&mut session, "toggle", 1_000, "countdown", 300).unwrap();
        let before = session.clone();
        assert!(!reconcile_settings(&old, &new, &mut session).unwrap());
        assert!(session == before);
        new[0].options["hide_finished_after_30_seconds"] = serde_json::json!(true);
        assert!(!reconcile_settings(&old, &new, &mut session).unwrap());
        assert!(session == before);
    }

    #[test]
    fn completion_visibility_hold_targets_only_its_notification() {
        let mut session = TimerSession::default();
        apply_action(&mut session, "toggle", 1_000, "countdown", 5).unwrap();
        assert!(session.normalize(7_000, "countdown", 5));
        assert_eq!(session.finished_at_ms, Some(6_000));
        session.completion_notification_id = Some("current".into());
        assert!(!session.hold_finished_for_notification("old"));
        assert!(session.hold_finished_for_notification("current"));
        assert!(!session.hold_finished_for_notification("current"));
        apply_action(&mut session, "reset", 8_000, "countdown", 5).unwrap();
        assert_eq!(session.finished_at_ms, None);
        assert!(!session.hold_finished_visible);
        assert!(!session.hold_finished_for_notification("current"));
    }

    #[test]
    fn older_timer_session_defaults_new_visibility_state_off() {
        let old = serde_json::json!({
            "running": false, "elapsed_ms": 300_000, "started_at_ms": null,
            "finished": true, "has_started": true
        });
        let session: TimerSession = serde_json::from_value(old).unwrap();
        assert_eq!(session.finished_at_ms, None);
        assert_eq!(session.completion_notification_id, None);
        assert!(!session.hold_finished_visible);
        let saved = serde_json::to_value(session).unwrap();
        assert!(saved.get("finished_at_ms").is_none());
        assert!(saved.get("completion_notification_id").is_none());
        assert!(saved.get("hold_finished_visible").is_none());
    }
}

pub(crate) fn reconcile_settings(
    old: &[AddonInstance],
    new: &[AddonInstance],
    session: &mut TimerSession,
) -> Result<bool, String> {
    let old_timer = timer_options(old);
    let new_timer = timer_options(new);
    if old_timer == new_timer {
        return Ok(false);
    }
    if session.running && new_timer.is_some() {
        return Err("Pause the timer before changing its mode or duration".into());
    }
    *session = TimerSession::default();
    Ok(true)
}
