# Todo window UI workflow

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
