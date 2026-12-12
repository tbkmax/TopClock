# Counter AFK stop proposal

Status: awaiting the owner's choice of long-idle behavior. No runtime change is implemented by this plan.

## Goal and current boundary

Counter has one running balance at a time. `src-tauri/src/addons/counter_db.rs` owns the accepted value, run duration, close reason, and transition event in `topclock.db`. The WebViews display that state and must not independently decide when a run stops. Existing Counter actions commit before `counter-state-changed` reaches every window. Settings are in `settings.json`; older files need a default for any new preference. Keep the v2 Default tables readable by the preceding Counter build.

AFK stop should default on, use only local Windows signals, add no input hook or network access, and record no activity samples, application names, media titles, or AFK diagnostic logs. Reading an instantaneous last-input time is enough for a timeout. The existing Counter run/event history will still record the resulting Stop and its reason; that is Counter data, not an activity log.

## Signals and limits

- Actual suspend/resume, session lock/unlock, screen saver running, and session display off can establish that normal desktop interaction ended. Observe actual state rather than trying to infer it from the user's configured Windows sleep timeout, which may be disabled, overridden by an app, or changed while TopClock runs.
- `GetLastInputInfo` reports the last input in TopClock's Windows session. It does not identify an app, key, pointer position, or content. Its timestamp is a 32-bit tick and may not increase on every event; timeout arithmetic must handle wraparound, invalid readings, and resume. Compare it with a compatible tick clock, not wall-clock time.
- No keyboard or mouse input cannot distinguish walking away from reading or watching a video. Windows media-session information covers only apps that publish a media session and still says nothing about reading. Do not scan foreground apps, browser tabs, processes, windows, or media metadata as an AFK workaround.
- A coarse native observation interval (for example 15–30 seconds while Counter runs) is sufficient. No additional WebView loop or per-display worker is needed. Register OS notifications once per app if the chosen policy needs them. A failed signal read must not stop Counter.

## Required decision: long idle with the display still on

| Choice | Behavior | Benefit | Cost and risk |
| --- | --- | --- | --- |
| A. Conservative automatic stop | Stop on no input after a configurable period (proposed default 90 minutes), in addition to suspend, lock, screen saver, or display off. Count through the timeout; a user can start a new run. | Truly automatic, smallest state and maintenance cost; tolerates many reading and video sessions. | Longer reading and video sessions can still stop. A forgotten run includes up to 90 minutes of idle time, and starting again does not restore missed time. |
| B. Automatic backdated stop | After a configurable no-input period (proposed default 45 minutes), stop the run at the last input plus a five-minute grace period. Provide a temporary “Keep counting while I read/watch” control. Also stop on the OS signals above. | Excludes most forgotten time while still stopping without user action. | A reading or video session may be cut short and lose time unless the user had selected the temporary control. Backdating the durable run, event, and chart correctly is a larger database change. |
| C. Review when input returns | On a long no-input period, mark a local AFK candidate without changing the balance. When input returns, ask whether to keep the time or stop at the last activity plus a grace period. Still stop immediately on the OS signals above. | Preserves reading and video runs unless the user confirms a correction. | A forgotten run continues until the user returns; a deferred correction must safely rewrite a run and chart history or create a compensating event. This is the highest database and maintenance risk. |

Recommendation: A for a small, local default-on feature if allowing up to 90 minutes of idle time is acceptable. Choose B if excluding forgotten time matters more than avoiding an accidental stop while reading or watching video. The timeout should be editable in Counter settings, with a bounded range and a documented default. A manual “Keep counting” mode can avoid inspecting other applications.

## Implementation boundary after the choice

1. Put Windows activity observation in a single `platform` service, returning only current idle duration and lifecycle state. Keep Counter's threshold and stop policy in `addons`, so other features can reuse the observer without inheriting Counter rules. Avoid expanding the existing 30 ms click-through loop with database work.
2. Save the AFK enabled flag and timeout with Serde defaults and validation. Expose these in Counter settings with the existing settings save route and four-language messages. Older settings default to enabled; use an app-wide Counter preference because the Counter runtime has one selected, running balance.
3. Under the existing config-then-database lock order, recheck the enabled flag, selected running balance, and signal before closing. Use a dedicated native AFK stop operation that records a distinct local close reason in the existing transaction and emits the full Counter collection only after commit. Do not add an action available to WebView callers. Preserve signed direction and named-balance selection semantics.
4. Decide exact cutoff semantics for suspend and long idle before coding. A stop observed after resume must not count sleep; backdating or clamping requires matching the monotonic duration, run end timestamp, event timestamp, and chart projection. If a suspend message is missed, resume must be handled explicitly. Do not rewrite an earlier run implicitly.
5. Test timeout arithmetic (including 32-bit wrap), sleep/resume, failed signal reads, duplicate notifications, manual Stop races, selected-balance changes, failed database commit, and old-settings defaults. Run `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run build`, and live Windows checks for the clock, Settings, tray, Ctrl interaction, settings persistence, and position restore.

## Windows API references

- [GetLastInputInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo) and [LASTINPUTINFO](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-lastinputinfo)
- [Windows time and GetTickCount64](https://learn.microsoft.com/en-us/windows/win32/sysinfo/windows-time)
- [Power broadcast messages](https://learn.microsoft.com/en-us/windows/win32/power/wm-powerbroadcast) and [session display status](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids)
- [Session lock notifications](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change) and [screen saver state](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow)
- [Windows media-session scope](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)
