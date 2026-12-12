# Native input architecture

Notification popups remain associated with clock displays for lifecycle and work-area placement, but accept ordinary clicks independent of the interaction modifier. The clock monitor keeps each popup near its display's bottom-right corner and reconciles native input style after a show. Popup bounds no longer extend the near-clock activation area or receive `ctrl-state`. The [notification service](../../notifications/doc/architecture.md) owns popup creation and actions.

The configured interaction key uses one per-clock `InteractionActivation` state in [interaction.rs](../interaction.rs), whether that key is Ctrl, Alt, or Shift. Immediate is the default. Brief hold activates at once within 60 physical pixels of the clock and after 250 ms elsewhere; Near clock activates only in that area. Win32 `GetWindowRect` supplies physical clock bounds for the `GetCursorPos` sample. A visible Todo panel or this clock's menu also counts as near, and an active mouse press keeps near interaction engaged through a drag. When Settings or the Todo editor is foreground and the pointer is away, that key press stays passive until release or until the pointer moves near the clock. The resulting active state controls native click-through, Todo panel visibility/input, and the legacy `ctrl-state` event consumed by clock and panel WebViews.

The palette monitor does not write diagnostic activity. Its key, cursor, open, cancel, and release state stays in memory and WebView events; [local diagnostics](../../diagnostics.rs) writes only if Rust panics. The 20 ms input loop has no diagnostic file I/O.

This folder owns the clock modifier monitor, optional palette-key monitor, and configured global shortcuts. The [Rust application architecture](../../doc/architecture.md) describes the settings and windows they use.

| File | Responsibility |
| --- | --- |
| [interaction.rs](../interaction.rs) | Poll each clock window, maintain click-through, follow the add-on panel, observe menu input and proximity, and check Timer completion |
| [palette.rs](../palette.rs) | Poll the palette key, show/hide its nonactivating Webview, and publish pointer events |
| [hotkeys.rs](../hotkeys.rs) | Parse enabled shortcut strings and register/dispatch Win32 global hotkeys |
| [mod.rs](../mod.rs) | Module declarations |

The interaction modifier and palette preference are saved in [configuration](../../config/doc/architecture.md). The monitors are runtime threads; they do not persist key or pointer state. `interaction::set_click_through` maintains `WS_EX_TRANSPARENT` while preserving layered style. Display reconciliation calls it before a clock is shown; the interaction monitor checks actual style on every visible pass and calls the shared panel positioning path. The input poll no longer persists arbitrary clock-window moves; [display position commands](../../displays/doc/architecture.md) save digit drags and settled layout offsets. The palette monitor keeps its Webview nonactivating and click-through and cancels on competing input.

This code uses local Win32 input and window handles, not network services. Global shortcut conflicts are recorded in `ClockState.hotkey_errors`. The current polling intervals and focus behavior are part of the existing interaction contract; the [backlog](backlog.md) identifies live checks that Rust tests cannot prove.
