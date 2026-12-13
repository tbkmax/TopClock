# Mouse palette frontend workflow

A successful Timer action or add-on switch reports `use-palette` after the existing host completes. The guide listens only while its palette practice step is active. Native release and error handling remain unchanged; see [tutorial workflow](../../tutorial/doc/workflow_diagram.md).

Release over Add Todo hides the palette, dispatches the host action, and opens the focused editor for typing. Release over Todo's add-on switch uses the existing targeted enable command. No text input is added to the radial palette.

The palette still resolves labels before drawing SVG sectors. Its translation import now comes from [i18n/index.js](../../i18n/index.js); selection and native release handling below are unchanged.

```mermaid
classDiagram
    class PalettePage {
      settings
      pointer
      page
      rootId
      secondId
      selectedNode
    }
    class PaletteModel {
      paletteTree()
      pageNodes()
      ringAndIndex()
      fitSectorLabel()
    }
    class AddonHost {
      menuEntries()
      toggleEntries()
      dispatch()
      dispatchMenuChoice()
      setEnabled()
    }
    PalettePage --> PaletteModel : derives rings and hit tests
    PalettePage --> AddonHost : reads and dispatches current actions
```

[palette.js](../palette.js) owns transient selection state; [palette-model.js](../palette-model.js) owns pure calculations; [host.js](../../addons/host.js) rechecks action availability before native dispatch. No class shown here is serialized. Saved enable/key fields belong to [native settings](../../../src-tauri/src/config/model.rs).

For a paired add-on, the model creates separate leaves for the two member IDs. A compact chain mark identifies the pair in each sector, while the current leaf's full localized Combined label appears in a bounded readout. Other long labels use the same readout. Choosing either leaf follows the same host and native switch sequence below and changes only that member; the Settings group switch is not a palette leaf.

```mermaid
sequenceDiagram
    participant Native as palette.rs
    participant Page as palette.js
    participant Model as palette-model.js
    participant Host as addons/host.js
    Native-->>Page: palette-open(center)
    Native-->>Page: palette-move(pointer)
    Page->>Model: Hit-test current ring and page
    Native-->>Page: palette-release(final pointer)
    Native->>Native: Hide overlay on key release
    Page->>Page: Hide overlay before awaiting action
    alt Leaf selected and available
        Page->>Host: Dispatch current action, choice, or switch
    else No leaf selected
        Page->>Page: Cancel
    end
    opt Action fails
        Page->>Page: Briefly show error, then hide
    end
```

The final release position is hit-tested again to avoid acting on a stale hover. Returning to the first ring replaces the outer choices; returning to the center clears selection. The center uses a short localized “Cancel” label; all sector labels scale to their available width. Confirmation-required choices open the existing [clock-menu confirmation](../../menu/menu.js) before the host call. The Settings sector invokes a palette-only toggle command, which asks the Settings page to run its save-and-close method when already visible. A mouse click, Escape, another modifier, or Tab cancels the native overlay. This diagram omits Quit's existing Tauri command and the native monitor's physical-window setup; see the [parent workflow](../../doc/workflow_diagram.md).

When the Add-on branch has one switch, the second ring is a complete annulus. [sectorPath](../palette-model.js) uses two SVG arcs per circular edge, while the same [ringAndIndex](../palette-model.js) selection flow accepts any angle in that ring; release still dispatches only the selected switch.
