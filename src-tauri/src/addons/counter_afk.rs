//! Counter AFK policy. Windows activity samples are kept in memory only.
use crate::{
    addons::counter_db::{epoch_ms, tick_ms},
    notifications,
    platform::activity::{self, AwayEvent},
    state::ClockState,
};
use std::{sync::Arc, thread, time::Duration};
use tauri::Emitter;

struct Pending {
    notice_id: String,
    selected_id: String,
    run_start_tick: u64,
    last_input_tick: u64,
    prompted_tick: u64,
}

struct CurrentRun {
    selected_id: String,
    start_tick: u64,
    idle_ms: u64,
    grace_ms: u64,
    continue_on_return: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum PromptOutcome {
    Waiting,
    Continue,
    StopOnReturn,
    StopOnExpiry,
}

fn prompt_outcome(
    last_input_tick: u64,
    prompted_tick: u64,
    now_tick: u64,
    grace_ms: u64,
    continue_on_return: bool,
) -> PromptOutcome {
    let deadline = prompted_tick.saturating_add(grace_ms);
    if last_input_tick >= prompted_tick && last_input_tick < deadline {
        if continue_on_return {
            PromptOutcome::Continue
        } else {
            PromptOutcome::StopOnReturn
        }
    } else if now_tick >= deadline {
        PromptOutcome::StopOnExpiry
    } else {
        PromptOutcome::Waiting
    }
}

fn finish_returned(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    notice_id: &str,
    outcome_key: &str,
) {
    if notifications::announce_priority_resolution(app, state, notice_id, outcome_key)
        .unwrap_or(false)
    {
        thread::sleep(Duration::from_millis(1_300));
    }
    let _ = notifications::finish_priority(app, state, notice_id, Some(outcome_key));
}

fn stop_at(
    app: &tauri::AppHandle,
    state: &Arc<ClockState>,
    event: AwayEvent,
) -> Result<bool, String> {
    let config = state.config.lock().unwrap();
    if !config.settings.counter_afk_stop_enabled {
        return Ok(false);
    }
    let mut db = state.counter_db.lock().unwrap();
    let snapshot = db.stop_at(
        epoch_ms(),
        tick_ms(),
        event.tick_ms,
        event.epoch_ms,
        event.reason,
    )?;
    drop(db);
    drop(config);
    if let Some(snapshot) = snapshot {
        let _ = app.emit("counter-state-changed", snapshot);
        Ok(true)
    } else {
        Ok(false)
    }
}

fn current_run(state: &Arc<ClockState>) -> Result<Option<CurrentRun>, String> {
    let config = state.config.lock().unwrap();
    if !config.settings.counter_afk_stop_enabled {
        return Ok(None);
    }
    let idle_ms = u64::from(config.settings.counter_afk_idle_minutes) * 60_000;
    let grace_ms = u64::from(config.settings.counter_afk_grace_minutes) * 60_000;
    let continue_on_return = config.settings.counter_afk_continue_on_return;
    let db = state.counter_db.lock().unwrap();
    let collection = db.collection(epoch_ms(), tick_ms())?;
    let running = collection
        .profiles
        .iter()
        .any(|p| p.id == collection.selected_id && p.session.running);
    Ok(if running {
        db.active_start_tick().map(|start_tick| CurrentRun {
            selected_id: collection.selected_id,
            start_tick,
            idle_ms,
            grace_ms,
            continue_on_return,
        })
    } else {
        None
    })
}

pub(crate) fn start_monitor(app: tauri::AppHandle, state: Arc<ClockState>) {
    let events = activity::start_away_events();
    thread::spawn(move || {
        let mut pending: Option<Pending> = None;
        let mut queued_event: Option<AwayEvent> = None;
        loop {
            let now_tick = tick_ms();
            for event in queued_event.take().into_iter().chain(events.try_iter()) {
                if stop_at(&app, &state, event).unwrap_or(false) {
                    if let Some(question) = pending.take() {
                        let _ = notifications::finish_priority(
                            &app,
                            &state,
                            &question.notice_id,
                            Some("notifications.counterAfkStopped"),
                        );
                    }
                }
            }
            if activity::screen_saver_running() == Some(true) {
                let event = AwayEvent {
                    tick_ms: now_tick,
                    epoch_ms: epoch_ms(),
                    reason: "screen_saver",
                };
                if stop_at(&app, &state, event).unwrap_or(false) {
                    if let Some(question) = pending.take() {
                        let _ = notifications::finish_priority(
                            &app,
                            &state,
                            &question.notice_id,
                            Some("notifications.counterAfkStopped"),
                        );
                    }
                }
            }
            let run = match current_run(&state) {
                Ok(run) => run,
                Err(_) => {
                    queued_event = events.recv_timeout(Duration::from_secs(1)).ok();
                    continue;
                }
            };
            if pending.as_ref().is_some_and(|question| {
                run.as_ref().is_none_or(|current| {
                    current.selected_id != question.selected_id
                        || current.start_tick != question.run_start_tick
                })
            }) {
                if let Some(question) = pending.take() {
                    let _ = notifications::finish_priority(
                        &app,
                        &state,
                        &question.notice_id,
                        Some("notifications.counterAfkCanceled"),
                    );
                }
            }
            if let Some(current) = run {
                if let Some(last_input_tick) = activity::last_input_tick(now_tick) {
                    let effective_input = last_input_tick.max(current.start_tick);
                    if let Some(question) = pending.as_ref() {
                        let outcome = prompt_outcome(
                            last_input_tick,
                            question.prompted_tick,
                            now_tick,
                            current.grace_ms,
                            current.continue_on_return,
                        );
                        if outcome == PromptOutcome::Continue {
                            if let Some(question) = pending.take() {
                                finish_returned(
                                    &app,
                                    &state,
                                    &question.notice_id,
                                    "notifications.counterAfkContinued",
                                );
                            }
                        } else if matches!(
                            outcome,
                            PromptOutcome::StopOnReturn | PromptOutcome::StopOnExpiry
                        ) {
                            let cutoff = question.last_input_tick.max(question.run_start_tick);
                            let cutoff_epoch =
                                epoch_ms().saturating_sub(now_tick.saturating_sub(cutoff));
                            let event = AwayEvent {
                                tick_ms: cutoff,
                                epoch_ms: cutoff_epoch,
                                reason: "afk",
                            };
                            if stop_at(&app, &state, event).unwrap_or(false) {
                                if let Some(question) = pending.take() {
                                    if outcome == PromptOutcome::StopOnReturn {
                                        finish_returned(
                                            &app,
                                            &state,
                                            &question.notice_id,
                                            "notifications.counterAfkReturnedStopped",
                                        );
                                    } else {
                                        let _ = notifications::finish_priority(
                                            &app,
                                            &state,
                                            &question.notice_id,
                                            Some("notifications.counterAfkStopped"),
                                        );
                                    }
                                }
                            }
                        }
                    } else if now_tick.saturating_sub(effective_input) >= current.idle_ms {
                        if let Ok(notice_id) = notifications::publish_priority(
                            &app,
                            &state,
                            "counter",
                            "notifications.counterAfkPrompt",
                        ) {
                            pending = Some(Pending {
                                notice_id,
                                selected_id: current.selected_id,
                                run_start_tick: current.start_tick,
                                last_input_tick: effective_input,
                                prompted_tick: now_tick,
                            });
                        }
                    }
                }
            }
            queued_event = events
                .recv_timeout(if pending.is_some() {
                    Duration::from_secs(1)
                } else {
                    Duration::from_secs(5)
                })
                .ok();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{prompt_outcome, PromptOutcome};

    #[test]
    fn return_choice_applies_only_before_prompt_expiry() {
        let prompted = 60_000;
        let grace = 5_000;
        assert_eq!(
            prompt_outcome(0, prompted, 64_000, grace, true),
            PromptOutcome::Waiting
        );
        assert_eq!(
            prompt_outcome(63_000, prompted, 63_000, grace, true),
            PromptOutcome::Continue
        );
        assert_eq!(
            prompt_outcome(63_000, prompted, 63_000, grace, false),
            PromptOutcome::StopOnReturn
        );
        assert_eq!(
            prompt_outcome(0, prompted, 65_000, grace, true),
            PromptOutcome::StopOnExpiry
        );
        assert_eq!(
            prompt_outcome(65_000, prompted, 65_000, grace, true),
            PromptOutcome::StopOnExpiry
        );
    }
}
