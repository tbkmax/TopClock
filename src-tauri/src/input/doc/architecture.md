# Native input architecture

The palette monitor records bounded key-down, suppression, open, cancel, release, and show-failure stages through [local diagnostics](../../diagnostics.rs). It does not log pointer coordinates, task names, or every movement sample; the 20 ms input loop remains independent of log write success.

This folder owns the clock modifier monitor, optional palette-key monitor, and configured global shortcuts. The [Rust application architecture](../../doc/architecture.md) describes the settings and windows they use.

| File | Responsibility |
| --- | --- |
| [interaction.rs](../interaction.rs) | Poll each clock window, maintain click-through, follow the add-on panel, observe menu input and proximity, and check Timer completion |
| [palette.rs](../palette.rs) | Poll the palette key, show/hide its nonactivating Webview, and publish pointer events |
| [hotkeys.rs](../hotkeys.rs) | Parse enabled shortcut strings and register/dispatch Win32 global hotkeys |
| [mod.rs](../mod.rs) | Module declarations |

The interaction modifier and palette preference are saved in [configuration](../../config/doc/architecture.md). The monitors are runtime threads; they do not persist key or pointer state. `interaction::set_click_through` maintains `WS_EX_TRANSPARENT` while preserving layered style. Display reconciliation calls it before a clock is shown; the interaction monitor checks actual style on every visible pass and calls the shared panel positioning path. The input poll no longer persists arbitrary clock-window moves; [display position commands](../../displays/doc/architecture.md) save digit drags and settled layout offsets. The palette monitor keeps its Webview nonactivating and click-through and cancels on competing input.

This code uses local Win32 input and window handles, not network services. Global shortcut conflicts are recorded in `ClockState.hotkey_errors`. The current polling intervals and focus behavior are part of the existing interaction contract; the [backlog](backlog.md) identifies live checks that Rust tests cannot prove.
