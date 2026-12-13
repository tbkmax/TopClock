# Clock page workflow

The page keeps its existing WebView lifecycle and native boundaries after the folder move.

```mermaid
classDiagram
    class clockApp {
      init()
      destroy()
      applySettings()
    }
    class timeParts {
      format date and settings
    }
    class clockContentOpacity {
      compute opacity
    }
    class clockWindowLayout {
      compute bounds
    }
    clockApp --> timeParts : renders digits
    clockApp --> clockContentOpacity : renders content
    clockApp --> clockWindowLayout : requests native resize
```

These are the Alpine component in [main.js](../main.js) and pure functions in this folder, not a class hierarchy. `clockApp` receives saved settings and native events, renders the current time and add-on rows, then asks Rust to resize or save a dragged position. A failed native call is reported by the page; this folder has no durable storage. See the [parent workflows](../../doc/workflow_diagram.md) for menu, Todo, and modifier interactions.
