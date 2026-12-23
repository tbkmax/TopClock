# Platform service workflow

`GetLastInputInfo` is compared with `GetTickCount64` using wrap-safe arithmetic. A hidden window forwards power, lock, and display-off transitions with captured times. Counter applies the stop policy; a failed last-input read cannot correct a balance.

The platform services are called by startup, Settings, tray, and update commands. See the [parent workflow](../../doc/workflow_diagram.md) for the complete application path.

## Service relationships

```mermaid
classDiagram
    class WinRtApartment
    class StartupTask {
      State
    }
    class StoreContext {
      GetAppAndOptionalStorePackageUpdatesAsync()
    }
    class WebviewWindow
    WinRtApartment --> StoreContext : initializes worker thread
    StoreContext --> WebviewWindow : dialog owner HWND
```

[startup.rs](../startup.rs) selects StartupTask or the direct-build Run key. [store_updates.rs](../store_updates.rs) owns `WinRtApartment` and uses `StoreContext` only for packaged builds. The diagram shows API relationships, not application-owned persisted fields.

## First-run sign-in launch

```mermaid
sequenceDiagram
    participant App as lib.rs
    participant Config as config/store.rs
    participant Startup as platform/startup.rs
    participant Windows as Windows startup state
    App->>Config: Check current and legacy settings paths
    App->>Config: Load and save settings.json
    alt New configuration saved
        App->>Startup: enable_on_first_run
        Startup->>Windows: Read StartupTask or Run value
        opt Not already enabled
            Startup->>Windows: Request enable or write Run value
        end
    else Prior settings or save failed
        App->>App: Keep Windows startup state
    end
```

The app logs an enable failure and continues opening its windows. Windows may refuse a task disabled by the user or policy; the Settings switch later reads the real OS state. The manifest declaration stays `Enabled="false"`; on a new packaged user's first launch, the runtime request can enable the Windows task state. Existing installations skip the request.

## Runtime startup gate

```mermaid
sequenceDiagram
    participant App as lib.rs
    participant Check as webview_runtime.rs
    participant Windows as WebView2 Runtime
    App->>Check: ensure_available
    Check->>Windows: Probe runtime
    alt Missing
        Check-->>App: Show native guidance and exit
    else Available
        App->>App: Load config and build Webviews
    end
```

The guard in [webview_runtime.rs](../webview_runtime.rs) runs before managed state or windows are created. The Store update flow is documented in the [package workflow](../../../doc/workflow_diagram.md).
