# Native tutorial workflow

The Store installation itself does not call the startup hook. Launch loads `settings.json` from Tauri's app config directory; missing configuration gets the fresh default, while an existing or migrated file keeps its seen state. The guide appears when that state is false. Its close button uses the same finish command as Skip and Finish.

```mermaid
classDiagram
    class PersistedConfig {
      tutorial_seen
    }
    class tutorial {
      +show_on_first_run()
      +open_tutorial()
      +finish_tutorial()
      +report_native_action()
    }
    class WebviewWindow {
      label
      +show()
      +hide()
    }
    tutorial --> PersistedConfig : reads and saves seen flag
    tutorial --> WebviewWindow : shows or hides tutorial
```

The Rust module uses the managed configuration and Tauri's configured tutorial window. `tutorial_seen` is durable; the frontend step index is transient.

```mermaid
sequenceDiagram
    participant Startup as lib.rs
    participant Config as PersistedConfig
    participant Native as tutorial/mod.rs
    participant Window as tutorial WebView
    Startup->>Config: load and save configuration
    Startup->>Native: show_on_first_run
    alt tutorial_seen is false
        Native->>Window: show and focus
    end
    Window->>Native: finish_tutorial
    Native->>Config: save tutorial_seen = true
    alt save succeeds
        Native->>Window: hide
    else save fails
        Native-->>Window: error; remain open
    end
```

Replay is permitted only from Settings. Finish is permitted only from the tutorial WebView. The module does not intercept ordinary clock input or modify add-ons.
