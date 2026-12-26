# Notification popup architecture

[windows/notification.html](../../../windows/notification.html) loads [notification-popup.js](../notification-popup.js) and [notification.css](../notification.css). The Alpine `notificationPopup` renders a native notice, listens for show, resolve, reveal, and settings events, and dispatches a typed `notification_action`. On cold load it asks Rust for the active notice. Counter's countdown and translated return result are presentation only; Rust owns the cutoff, queue, action validation, SQLite history, and window placement. The popup uses [shared floating-surface styling](../../ui/doc/architecture.md) and bundled Todo surface styling. See the [parent frontend architecture](../../doc/architecture.md) and [native notifications architecture](../../../src-tauri/src/notifications/doc/architecture.md).

The popup also passes its page title through the [shared localization runtime](../../i18n/doc/architecture.md) on load and after language changes. The title references the same Notifications name as Settings.

The page keeps transient countdown and animation state in its WebView and disposes event listeners and timer on destruction. Settings has a separate inbox. No settings schema, notification event, network service, or native capability changed with this move.

## Todo List improvements (2026-12-13)

The shared popup renders actionable missed-repeat batch choices and the task-specific overdue message. The existing inbox adds a small Review action for a pending batch; it reopens the shared popup. Ordinary notices retain their existing controls.
