# Todo window UI workflow

Recurring row Edit → native `open_todo_editor` request with `edit_future` → editor loads the active occurrence and selects This and future → `update_todo` with future scope on Save. Regular Edit requests omit the flag and still default to one occurrence. Cancel or hide performs no Todo database write. See [Settings flow](../../../settings/doc/workflow_diagram.md).


## Dependency choice flow (2026-12-27)

Open editor → load task snapshot and archive → show unfinished, same-project tasks in Depends on → leave saved completed links in the draft and connected graph. Saving another field sends those existing prerequisite IDs unchanged to the native Todo command; Undo can make a completed task eligible again.

The Settings-root Todo task deletion overlay inherits the same spacing values as other Todo dialogs. The spacing stylesheet has no task deletion state or command; [Settings workflow](../../../settings/doc/workflow_diagram.md#todo-task-deletion-2026-12-23) owns the interaction.

## Grouped editor flow (2026-12-20)

```mermaid
sequenceDiagram
    participant User
    participant Editor as todoEditor
    participant Native as Todo commands
    User->>Editor: Open Add or Edit request
    Editor->>Editor: Load task draft and close three sections
    User->>Editor: Edit essentials or expand a section
    Editor-->>User: Show current schedule, organize, and workflow summaries
    User->>Editor: Save
    Editor->>Native: create_todo or update_todo with existing input
    Native-->>Editor: Success or validation error
    Editor-->>User: Close on success or show error above Save
```

The section state is transient UI state in [todo-editor.js](../todo-editor.js); only the existing task draft is submitted. [todo-editor.html](../../../../windows/todo-editor.html) places edit scope beside repeat controls in Schedule, so changing future repeats remains discoverable. The form body scrolls while the footer stays reachable. Cancel still hides the native editor.

Editor native select → shared `x-dropdown` trigger and floating options → native `change` → existing Todo form state. The directive is owned by [shared UI](../../../ui/doc/workflow_diagram.md); Todo still owns the selected value and save action.

## Shared checkbox flow (2026-12-20)

Editor or delete-project label → native checkbox state → shared visual square/check in `choice.css`; Settings and editor keep their own save and cancel handlers.

## Spacing scale flow (2026-12-20)

Shared 4px-based Todo scale → editor field gaps and padding, checkbox targets, dependency rows, and footer; 24px and 32px steps separate larger groups in the Settings Todo list. Wrapped text increases height within the one page scroll area.

## Editor checkbox flow (2026-12-13)

Pointer or keyboard → native checkbox inside label → existing Alpine model or change handler → visual square and check; disabled recurrence choices remain inactive.

## Readable dependency flow (2026-12-13)

Dependency list → full-width wrapped labels → one editor-page scrollbar. Connected graph expands within the same page scroll; checkbox selection and native save are unchanged.

## Floating dropdown flow (2026-12-13)

Native select options and model → shared directive trigger and body-level panel → user chooses an option → native select `change` → existing Alpine action. Dynamic option, translation, and disabled changes refresh the trigger and panel.

```mermaid
classDiagram
    class addonPanel {
      init()
      measure()
      destroy()
    }
    class todoEditor {
      init()
      save()
    }
    class TodoStore {
      snapshot
      complete()
      uncomplete()
    }
    class NativeTodoCommands
    addonPanel --> TodoStore : renders and changes tasks
    TodoStore --> NativeTodoCommands : task actions and events
    todoEditor --> NativeTodoCommands : create or update
```

The first two names represent the Alpine page components in [addon-panel.js](../addon-panel.js) and [todo-editor.js](../todo-editor.js); the store is created by [todo-store.js](../../todo-store.js). The panel subscribes through the store to `todos-changed`, renders the current snapshot, measures itself, and reports bounds before Rust reveals it. The editor receives or reads its pending request and directly invokes create/update commands. Rust stores tasks and broadcasts a new snapshot; the page holds no durable task state. See the [parent add-on workflow](../../doc/workflow_diagram.md).

## Todo List improvement flow (2026-12-13)

Editor request → native task snapshot and archive → connected graph and form → scoped native update. A recurring edit defaults to this occurrence; the user can choose this and future.

## Todo display flow (2026-12-21)

Todo store project snapshot -> add-on display query -> panel rows and project color dots.

## Todo description flow (2026-12-21)

Edit Description -> Organize summary changes between Description and No description before save.
