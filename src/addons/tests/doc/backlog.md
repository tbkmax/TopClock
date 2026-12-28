# Add-on test backlog

## Timer live review (2026-12-28)

- [ ] Check actual WebView visibility and native notification action ordering for Snooze and Stop; pure display tests cannot verify cross-window event delivery or window bounds.

## Progress live review (2026-12-27)

- [ ] Validate the corresponding WebView geometry and native interactions on Windows; pure tests cannot measure actual pixels or focus behavior.

No test-only work remains for the Add-ons overview width, Counter Today only, Progress fragment registration, or single current-row selection. Live WebView drag, scrolling, Progress time-field auto-save and invalid draft handling, Controls/Settings transitions, narrow translated mode buttons, and midnight behavior still need the [Settings acceptance check](../../../settings/doc/backlog.md) and [clock acceptance check](../../../clock/doc/backlog.md).
