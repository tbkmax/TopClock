# Counter AFK stop design

For user-facing behavior and privacy details, see [Counter away detection](../feature/COUNTER_AFK.md).

Status: implemented in source on 2026-12-12; live Windows acceptance remains open.

## Chosen idle behavior

When a running Counter reaches its saved idle threshold since the last keyboard or mouse input in its Windows session, show an “Are you still there?” notification for its saved grace duration. The defaults are 60 and five minutes. Any new keyboard or mouse input during that window counts as a response. By default, a response keeps the current run and all its elapsed time; the Counter AFK card also offers a switch to stop and remove idle time on response. If the prompt expires without a timely response, Counter always stops at the last input. With the defaults, a 95-minute run whose last input was at minute 30 keeps 30 minutes when the prompt expires at minute 95. A response at minute 93 keeps the run active by default, or stops it at 30 minutes with the alternate setting. Do not inspect YouTube, media sessions, foreground applications, browser content, or input details. The AFK enabled flag, both durations, and return choice belong to Counter as a whole and default for older settings. A grace edit during an open question adjusts its deadline and displayed countdown.

Sleep, session lock, screen saver, and display off stop at their transition, retaining time counted until then. No countdown prompt is needed for those states. A later input does not restart Counter.

## Existing notification service and privacy decision

The owner chose TopClock's existing in-app notification popup and durable inbox. AFK prompts therefore leave local notice timestamps in `notifications.db`. A priority prompt temporarily takes the popup slot from a Timer notice and restores it afterward. On timely return, the result is saved, the question transforms into a short confirmation, and only then does the popup close. The prompt is visual even if the ordinary notification mode is sound only, because a response question needs to be seen. Its animations use only the popup WebView; no activity samples or input details enter notification history.

## Goal and current boundary

Counter has one running balance at a time. `src-tauri/src/addons/counter_db.rs` owns the accepted value, run duration, close reason, and transition event in `topclock.db`. The WebViews display that state and must not independently decide when a run stops. Existing Counter actions commit before `counter-state-changed` reaches every window. Settings are in `settings.json`; older files need a default for any new preference. Keep the v2 Default tables readable by the preceding Counter build.

AFK stop should default on, use only local Windows signals, add no input hook or network access, and record no activity samples, application names, media titles, or AFK diagnostic logs. Reading an instantaneous last-input time is enough for a timeout. The existing Counter run/event history will still record the resulting Stop and its reason; that is Counter data, not an activity log.

## Signals and limits

- Actual suspend/resume, session lock/unlock, screen saver running, and session display off can establish that normal desktop interaction ended. Observe actual state rather than trying to infer it from the user's configured Windows sleep timeout, which may be disabled, overridden by an app, or changed while TopClock runs.
- `GetLastInputInfo` reports the last input in TopClock's Windows session. It does not identify an app, key, pointer position, or content. Its timestamp is a 32-bit tick and may not increase on every event; timeout arithmetic must handle wraparound, invalid readings, and resume. Compare it with a compatible tick clock, not wall-clock time.
- No keyboard or mouse input cannot distinguish walking away from reading or watching a video. Windows media-session information covers only apps that publish a media session and still says nothing about reading. Do not scan foreground apps, browser tabs, processes, windows, or media metadata as an AFK workaround.
- A single native Counter policy worker samples every five seconds, or every second during a prompt. One hidden Windows message window receives suspend, lock, and session-display events; screen saver state is sampled on the same interval. A failed last-input read cannot trigger a correction. The only added WebView timer exists inside an active AFK popup to render the countdown.

## Implementation boundary

1. Put Windows activity observation in a single `platform` service, returning only current last-input time and lifecycle events. Keep Counter's threshold and stop policy in `addons/counter_afk.rs`; the existing 30 ms click-through loop does not query the Counter database for AFK.
2. Save the AFK enabled flag, idle threshold, grace duration, and response choice with Serde defaults and validation. Expose these in a separate Counter AFK card with the existing settings save route and four-language messages. Older settings default to enabled, 60 idle minutes, five grace minutes, and continuing on timely return; use app-wide Counter preferences because the Counter runtime has one selected, running balance. No developer-mode switch is needed.
3. Under the existing config-then-database lock order, recheck the enabled flag, selected running balance, and signal before closing. Use a dedicated native AFK stop operation that records a distinct local close reason in the existing transaction and emits the full Counter collection only after commit. Do not add an action available to WebView callers. Preserve signed direction and named-balance selection semantics.
4. Native `stop_at` writes the signed balance, measured duration, run end, and transition event together. It ignores an away event older than a newly started run. Startup acknowledges a prior process's unfinished AFK prompt so the old question cannot reappear after a crash.
5. Automated tests cover last-input tick wrap, timeout defaults, 30-of-95-minute correction, signed direction, and stale events. Live Windows checks remain for actual sleep/resume, display-off, screen saver, lock, notification preemption, races, click-through, persistence, and position restore.

## Windows API references

- [GetLastInputInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo) and [LASTINPUTINFO](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-lastinputinfo)
- [Windows time and GetTickCount64](https://learn.microsoft.com/en-us/windows/win32/sysinfo/windows-time)
- [Power broadcast messages](https://learn.microsoft.com/en-us/windows/win32/power/wm-powerbroadcast) and [session display status](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids)
- [Session lock notifications](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change) and [screen saver state](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow)
- [Windows media-session scope](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)
