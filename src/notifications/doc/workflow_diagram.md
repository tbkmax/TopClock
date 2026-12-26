# Notification popup workflow

```mermaid
classDiagram
    class notificationPopup {
      init()
      updateCountdown()
      destroy()
    }
    class NativeNotice {
      id
      kind
    }
    notificationPopup --> NativeNotice : renders current payload
```

`notificationPopup` is the Alpine component in [notification-popup.js](../notification-popup.js); `NativeNotice` denotes the event payload supplied by Rust, not a JavaScript class or local durable record. The page subscribes before reading the active notice so an event received during the read wins. `notification-show` reveals the card; `notification-resolved` shows a return result; a button sends `notification_action` and Rust decides the committed outcome. Closing the WebView clears the visual timer and listeners. The [native workflow](../../../src-tauri/src/notifications/doc/workflow_diagram.md) owns queue and persistence details.

On initial settings read and later `clock-settings-changed` events, the popup resolves its language, updates the HTML `lang`, and localizes its marked page title through the same catalog as its Alpine `t()` labels.

## Todo List improvement flow (2026-12-13)

Native notification event → popup or inbox. Keep/Skip goes through the native notification action; Review asks Rust to redeliver the pending batch notice.
