# Todo window UI changelog

### 2026-12-28 - Preselect future recurrence edits

- Editing from the Recurring tab opens the existing Todo editor with This and future selected. Other task edits still default to one occurrence; saved task format and window behavior are unchanged.


### 2026-12-27 - Hide completed Todo prerequisite choices

- Depends on now offers only unfinished tasks in the same project. Saved links to completed tasks remain in the related-task graph and editor draft.

### 2026-12-23 - Remove unused inline warning selector

- Removed the spacing selector for the old task-card warning. The window-level task deletion dialog continues using the shared Todo overlay and dialog spacing.

### 2026-12-20 - Group Add/Edit Todo fields

- Kept task name, project, and due date at the top; moved other choices into Schedule, Organize, and Workflow with summaries.
- Kept Save visible at the bottom while fields scroll, reset open sections for each new editor request, and removed helper copy and the created timestamp from the form.

### 2026-12-20 - Use shared dropdown control

- The focused editor now imports the shared dropdown directive and style; its native select values and form actions remain the same.

### 2026-12-20 - Share Todo checkbox styling

- Moved the editor's checkbox appearance into one reusable style for the editor and delete-project dialog.

### 2026-12-20 - Share Todo spacing steps

- Added a Todo-local spacing scale and aligned editor padding, form gaps, line heights, checkbox placement, and graph indentation to it.
- Added a 32px step for larger Tasks section spacing.

### 2026-12-13 - Unify editor checkboxes

- Replaced mixed chip and browser checkboxes with one animated square style across alerts, weekdays, tags, and dependencies, while keeping native input and label behavior.

### 2026-12-13 - Make dependency names readable

- Replaced the clipped two-column dependency list and nested scroll areas with wrapped full-width rows and one editor-page scrollbar.

### 2026-12-13 - Share Todo floating dropdowns

- Added one Todo dropdown directive and style for Settings and editor selects. The original select remains the source of truth for existing form actions.

### 2026-12-13 - Improve Todo List

- The Todo editor now edits project membership on creation, priority, active state, tags, optional due time/alert, recurrence end date, and dependency edges. Its graph lists all connected tasks and offers insertion on an edge. The panel shows compact task markers and detail timestamps.

### Changed

#### 2026-12-12 - Create Todo UI folder and documentation

- Placed the separate Todo panel and editor page files together under the add-on owner. Task storage, action commands, and window behavior are unchanged. No migration or user action is required.

### 2026-12-21 - Todo display choices

- Connected panel project data to its filter, sort, and color markers.

### 2026-12-21 - Show Todo descriptions

- Made the Organize summary mention Description or No description.
