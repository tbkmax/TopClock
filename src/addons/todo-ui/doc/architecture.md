# Todo window UI architecture

The [focused editor](../todo-editor.js) now accepts `edit_future` in its existing native open request. Recurring-tab Edit selects This and future initially; regular task entry points continue to select This occurrence. The same editor fields, save command, window, and dependency graph remain in use. See [native window ownership](../../../../src-tauri/src/windows/doc/architecture.md).


## Dependency choices (2026-12-27)

[todo-editor.js](../todo-editor.js) uses the [shared prerequisite selector](../../todo-graph.js) for the Depends on checkboxes. It offers only unfinished tasks in the same project, excluding the task being edited. The connected graph still includes completed tasks linked by saved edges, and the editor draft retains those edges when unrelated fields are saved.

The shared [Todo spacing scale](../spacing.css) applies to the panel, Settings Todo surfaces, editor, transfer dialogs, and their overlay. Task deletion now uses that existing overlay and dialog; the unused selector for the former inline warning is removed. [Settings](../../../settings/doc/architecture.md#todo-task-deletion-dialog-2026-12-23) owns the confirmation behavior.

## Grouped Add/Edit editor (2026-12-20)

[todo-editor.html](../../../../windows/todo-editor.html) keeps Task name, Project, and Due date visible. Schedule contains repeat controls and edit scope; due time and overdue alert appear when a date is set. Organize contains priority, status, tags, and description. Workflow contains dependencies and the related-task graph and appears when related tasks are available. [todo-editor.js](../todo-editor.js) holds the three open/closed states only for the current editor request, derives short summaries from the input, and resets the sections when a different task opens. It sends the same task fields to the native Todo commands, with overdue notification false when no due date is set. [todo-editor.css](../todo-editor.css) gives the fields one scroll area and keeps Save in a fixed footer at the 500×600 native window size. Explanatory helper sentences, the footer hint, and the created timestamp are omitted from this editor.

## Shared Todo checkbox (2026-12-20)

[choice.css](../choice.css) owns the square checkbox appearance for both the focused editor and the Settings delete-project dialog. Each label retains a native checkbox for focus, activation, and Alpine binding; the visible box is decorative. The shared style includes disabled and reduced-motion behavior.

## Todo spacing scale (2026-12-20)

[spacing.css](../spacing.css) defines the 4px, 8px, 12px, 16px, 24px, and 32px steps used by the built-in Todo surface and focused editor. [todo-editor.css](../todo-editor.css) uses them for form rows, labels, checkboxes, and footer; text lines use 4px-based heights, and dependency tree indentation advances by 16px per level. The editor keeps one scroll area as content grows. The [TopClock spacing guide](../../../../doc/design/SPACING.md) explains how to choose a step by the relationship between elements.

## Shared editor checkboxes (2026-12-13)

[todo-editor.css](../todo-editor.css) gives overdue alerts, repeat weekdays, tags, and dependency choices the same square check control inspired by the [Uiverse checkbox](https://uiverse.io/vishnupprajapat/wicked-catfish-29). Each choice keeps its native checkbox for keyboard input and its text label for a larger pointer target. Reduced motion disables the check animation.

## Readable dependency editor (2026-12-13)

[todo-editor.css](../todo-editor.css) keeps only the editor page scroll area. Dependency checkboxes use one full-width column and wrap task names; the connected graph grows with the page instead of creating another inner scrollbar. Task data and dependency validation remain in their existing owners.

## Floating Todo dropdowns (2026-12-13)

The [shared dropdown directive](../../../ui/dropdown.js) decorates the focused editor's native selects and Todo controls inside Settings. The native select remains the Alpine model and change-event source. The panel is appended to the document body so Settings inspector clipping cannot cut it off; the [shared style](../../../ui/dropdown.css) uses a dark translucent surface, blur, and yellow selection accents. Keyboard arrows, Home/End, Escape, Tab, outside click, and disabled values are handled by the shared directive.

The separate [panel entry](../../../../windows/addon-panel.html) loads [addon-panel.js](../addon-panel.js) and [addon-panel.css](../addon-panel.css); the focused [editor entry](../../../../windows/todo-editor.html) loads [todo-editor.js](../todo-editor.js) and [todo-editor.css](../todo-editor.css). These are two Alpine WebViews for one built-in Todo add-on. The panel reads the event-backed [Todo store](../../todo-store.js), measures the [shared floating surface](../../../ui/doc/architecture.md), and reports its size. The editor reads a pending native edit request after event subscription, so a cold page can still populate its form.

The Todo definition, fragments, registry, and store remain under the [parent add-on folder](../../doc/architecture.md). Rust owns task persistence, native window placement, and effective modifier input. This folder owns only transient panel and form presentation. No second data store, command path, or saved field was introduced by moving these pages.

## Todo List improvements (2026-12-13)

The Todo editor now edits project membership on creation, priority, active state, tags, optional due time/alert, recurrence end date, and dependency edges. Its graph lists all connected tasks and offers insertion on an edge. The panel shows compact task markers and detail timestamps.

## Todo display update (2026-12-21)

The floating Todo panel reads project records from its event-backed store to color each task dot and filter/sort displayed rows.

## Todo description visibility (2026-12-21)

The editor Organize summary reports whether Description has content alongside priority and optional tag count.
