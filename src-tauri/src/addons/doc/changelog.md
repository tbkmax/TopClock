# Native add-on changelog

## 2026-12-28

- Reduced allocations in the main clock's frequent Timer and Progress completion checks. Timer rollback state is copied only when its countdown is due, and Progress iterates borrowed configured entries rather than building a temporary map. Completion persistence, notices, and events are unchanged.

- Added Todo archive retention and recurring-series controls through schema 8. Never remains the retention default; week, calendar month, and calendar year choices apply after a linked group's final completion or deletion. Existing linked history starts aging on first observation after upgrade; older standalone completions retain their completion dates. Pause is reversible; confirmed Delete hides and deactivates the rule, clears future dependency templates, and converts every existing occurrence to a one-time task while preserving task data and links. Schema 8 repairs tasks left repeating after series removal in schema 7; older series stay visible. The separate permanent Stop command was removed from Recurring; previously stopped rows remain visible for deletion. No user migration step is required. Builds supporting only schema 7 or earlier cannot reopen the upgraded `todo.db`; back it up before downgrading.

- Accepted the optional default-off Timer finish auto-hide Boolean without resetting a running session. Countdown completion now saves its deadline and notification ID; matching Snooze or Stop holds the finished display until Reset. Older Timer settings and sessions remain readable.

## 2026-12-27

- Validated optional Progress range names. Retained acceptance of a previously saved name-visibility Boolean as an inert compatibility field, without migrating existing settings.

### 2026-12-24 - Validate Timer display visibility

- Added an optional Boolean Timer appearance option. Older settings files without it remain valid and default to the previous always-visible display; no migration or user action is required.

### 2026-12-23 - Validate Todo background transparency

- Added an optional 0–100% Todo panel background value to instance options. Existing instances and task data remain valid; no migration or user action is required.

### 2026-12-13 - Improve Todo List

- `todo.rs` owns schema 5 task occurrence migrations and scoped task mutations; `todo_management.rs` owns projects, tags, graph invariants, transfer, and manual order; `todo_recurrence.rs` owns calendar generation and overdue scans. Completion never controls recurrence. No project is nullable membership and a valid dependency group. The two-week default generation horizon follows the existing add-on option.

### 2026-12-12 - Separate Counter database tests from runtime code

- Moved the existing Counter database tests to a sibling test module. Runtime schema, transactions, saved data, and command behavior are unchanged; no operator action is required.

### 2026-12-12 - Remember Timer start until Reset

- Timer and Timer preset starts now set the existing session start flag. A paused zero-millisecond run still requires reset confirmation before changing mode; Reset clears the flag. Saved settings and command names are unchanged.

### 2026-12-12 - Hold detected-return feedback briefly

- Both timely return paths now announce a result and allow the popup transform before dismissal. A response after expiry still takes the expiry path.

### 2026-12-12 - Keep Counter running on timely return

- A response during the AFK prompt now keeps the current session by default. The saved alternate choice retains stop-and-correct behavior; timeout still stops and corrects. Added boundary tests for both choices.

### 2026-12-12 - Use saved Counter grace minutes

- The AFK worker reads the validated response duration instead of a fixed five-minute constant, including during an open question.

### 2026-12-12 - Stop Counter after unattended time

- Added default-on AFK stop and a five-minute response prompt. Confirmed idle time is removed from the current run; Windows away states stop at the transition. Default and named-balance tables remain compatible. No operator action is required.

### 2026-12-07 - Add a read-only Counter chart projection

- Added a selected-balance run query with an opening value for a requested time window. It is independent of the 1,000-run history-list cap and changes no database schema, action transaction, or older-build Default compatibility.

### 2026-12-03 - Reuse the next available Counter number after deletion

- New balances now use one more than the highest remaining generated ordinal. If only Default remains, the next balance is Counting 1, even when an older database retains a higher cached number. Deleting a balance does not rename any survivor.

### 2026-12-03 - Verify renamed Default across v2 use

- Extended the downgrade compatibility test to rename Default before an older-build Count/Stop and Reset sequence. The new build retains the custom name afterward; storage behavior and operator steps are unchanged.

### 2026-12-03 - Store named Counter balances with v2 Default compatibility

- Kept the original v2 Counter tables as Default and added separate state, run, event, and selection tables for user-created balances. Added add/select/rename/delete management, serial run enforcement, selected-only Reset, and collection events. The immediately previous v2 build can still open Default and its changes remain visible in the new build.

### 2026-12-03 - Validate Counter format option

- Counter instances now accept `hms` and `dhm` as a single optional format field. New and older empty options use hours and need no migration; invalid values are rejected without changing the database balance. An older build may reject a saved days choice on downgrade and remove configured add-ons if it then saves settings.


### 2026-11-25 - Keep generated repeats when undoing

- Todo completion can be undone, including from archive, without deleting later occurrences. Only the current recurrence head creates a successor. Deleting one occurrence preserves the others; deleting the active head stops future repeats. Existing Todo databases upgrade automatically to v2; an older build cannot read them afterward.

### 2026-11-25 - Add Todo List

- Added Todo SQLite persistence, recurrence, archive queries, and native validation. The Counter database and Timer/Progress sessions remain separate.

### 2026-11-19 - Move Counter balance and history into SQLite

- Counter actions now commit signed state, identified transitions, and measured intervals in `topclock.db`. First launch imports the last JSON balance once without inventing past intervals. Reset deletes all existing Counter runs and events and leaves a zeroed state; the latest Reset ID remains in state for retry protection. Normal Quit stores the final run; an unclean restart keeps the last checkpoint and records recovery. Existing Counter controls and events remain. Downgrading to an older binary does not expose the database balance.

### 2026-11-17 - Accept mixed pair visibility

- Pair validation now permits one enabled and one disabled member while retaining adjacency, placement, size, and unique membership checks. Older settings files need no migration. A pre-change build may dissolve a mixed pair if it saves the newer file, while retaining both flat instances.

### 2026-11-17 - Keep Timer command runtime with add-ons

- Timer and Progress command adapters and completion checks now live in `addons/runtime.rs`. Their command names, sessions, and events remain unchanged; no user action is required.

### 2026-11-17 - Keep Counter glow out of instance options

- Counter instances continue to use empty options. The 0–100% Direction glow preference is validated in shared Settings, so older Counter instances remain valid and their sessions and commands are unchanged.

### 2026-11-16 - Separate the palette from native add-ons

- Moved the global palette monitor out of the add-on module. Add-on validation, sessions, and commands keep their existing behavior.

### 2026-11-16 - Toggle Settings from the palette

- Added a palette-only Settings command that requests the existing save-and-close flow when Settings is visible and restores it when hidden or minimized. Other Settings entry points and saved fields are unchanged.

### 2026-11-16 - Hide the palette on key release

- The monitor now hides the topmost overlay as soon as it emits release, including a center cancellation. It reapplies nonactivation and click-through styles after showing, and a mouse button or Escape cancels a held palette. The page can still dispatch the selected action after the persistent WebView is hidden.

### 2026-11-16 - Add the palette input monitor in add-ons

- Added a dedicated monitor for the optional mouse palette. It shows a click-through, nonactivating WebView while a configured modifier is held and sends final cursor coordinates on release. It does not add an add-on instance or change Timer, Progress, or Counter sessions. Existing settings default to off with Alt selected; no migration action is needed.

### 2026-11-12 - Keep Counter state after removal

- Removing the Counter display now retains its separate signed session, including a running direction. Re-adding Counter reveals the continued balance; explicit disable still stops it, and normal Quit still checkpoints and stops it. No settings migration is required.

### 2026-11-12 - Validate Counter pairs

- Native settings validation now accepts a Counter paired with Date, Region clock, or Timer in either position. Progress remains ineligible, and pairing does not alter Counter, Timer, or Progress sessions. No saved settings migration is required.


### 2026-11-12 - Persist an independent signed Counter

- Added a singleton Counter session with signed balance, direction changes, Stop, and confirmed Reset. Normal Quit saves and stops its current balance; startup does not count time while the app was closed. Existing Timer and Progress sessions remain separate. No migration action is required for older settings.


## Added

### 2026-11-10 - Validate and save Timer menu choices

- A running Timer can change mode after confirmation and reset to idle; a countdown preset resets and starts it. Both commands validate current state under the config lock, save once, and emit settings and Timer events only after success. Timer and Progress preset lists remain separate.

### 2026-11-09 - Validate optional two-member layout links

- Pair records reference existing adjacent eligible instances, preserve the original add-on schema, and enforce one shared switch state. Old files need no migration; stale links are dissolved without removing their members.

### 2026-11-08 - Restart one Progress countdown from a shared preset

- Added a native action that validates the target and preset, asks for confirmation through the caller when progress would be cleared, and atomically persists the selected instance's new duration and running session. Settings and session events refresh all windows.

### 2026-11-07 - Create this folder's documentation

- Added architecture, workflow, changelog, and backlog documents for native add-on modules.

## Changed

### 2026-11-07 - Separate native validators and action service

- Built-in options and session rules now have named modules, while Timer commands and shortcuts route through one typed action service. Saved fields, command names, events, rollback, and existing cleanup behavior remain compatible. No user migration is required.
### 2026-12-11 - Publish Timer completion

- A successfully saved Timer countdown completion now enters the shared notification service using a pending UUID that survives restart and prevents a duplicate insert. A failed save restores the running in-memory session for retry; Progress and Todo completion paths remain unchanged.

### 2026-12-21 - Correct Todo display

- Accepted new Todo project and sort options while keeping legacy horizon-only configurations valid.
