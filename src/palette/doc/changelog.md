# Mouse palette frontend changelog

### 2026-12-07 - Report successful palette practice

- The live tutorial can recognize a completed palette action or add-on switch. Canceled or failed selections still leave the guide waiting; ordinary palette behavior is unchanged.

### 2026-11-28 - Show a sole add-on switch ring

- Fixed the second palette ring when exactly one add-on is configured. Its complete circular sector now appears behind the label and remains selectable from any angle. No saved settings or native input behavior changed.

### 2026-11-25 - Add Todo List

- The palette now exposes the registered Todo quick-add action and Todo visibility switch through its existing host tree, without changing its input monitor.

### 2026-11-17 - Show full selected labels inside the window

- Paired switches use a compact chain mark in sectors instead of spelling out Combined there. The current full label appears in a bounded, wrapping readout at the top or bottom of the palette window, so long Japanese and other labels can be read without extending past the window. Selection and native action routing are unchanged.

### 2026-11-17 - List combined members separately

- The Add-on branch now has one switch per paired member, each labeled Combined. Selecting one changes only that member; existing ring paging and label fitting still apply.

### 2026-11-17 - Follow shared localization folder

- The palette now imports the relocated translation module. Labels and selection behavior remain compatible.

### 2026-11-16 - Move palette into its own frontend folder

- This folder and its four documentation files now sit under `src/` beside the other pages. The palette still uses the shared add-on host and existing native commands; settings require no migration.

### 2026-11-16 - Fit sector labels and toggle Settings

- Measured sector labels now shrink to fit their ring and sector, keeping combined names such as Date+Counter visible when possible; very long names use an ellipsis at the minimum size. Selecting Settings again requests its existing save-and-close flow instead of reopening it.

### 2026-11-16 - Close on release and fit the center label

- The page now hides before awaiting a selected action, so a slow action cannot keep the palette on screen. The center label is the short localized “Cancel”; action errors can still appear briefly after release. The native monitor also hides on release.

### 2026-11-16 - Create the palette folder

- Added this folder and its four documentation files. The optional palette reuses current add-on menu actions and switches, displays up to three rings, and pages crowded first-ring entries. Confirmation-required choices open the existing clock-menu panel. It remains off by default; existing saved add-ons require no migration.
