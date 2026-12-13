# Clock menu workflow

```mermaid
classDiagram
    class clockMenu {
      init()
      open()
      close()
      destroy()
    }
    class AddonHost {
      menuEntries()
      dispatch()
    }
    class floatingSurfaceWindowSize {
      measure content and inset
    }
    clockMenu --> AddonHost : current choices and actions
    clockMenu --> floatingSurfaceWindowSize : requested bounds
```

The diagram describes the Alpine component in [menu.js](../menu.js) and its imported contracts, not inheritance. On `clock-menu-open`, the menu reads current settings, derives actions, measures content and the paint inset, then invokes `show_clock_menu`. Dismissal calls `close_clock_menu`; an action is revalidated by the host and native handler before a saved change. A rejected action displays an error without committing menu state. See the [parent menu workflow](../../doc/workflow_diagram.md#clock-menu-add-on-switches).
