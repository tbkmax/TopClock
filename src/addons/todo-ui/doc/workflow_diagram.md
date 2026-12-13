# Todo window UI workflow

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
