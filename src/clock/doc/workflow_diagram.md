# Clock page workflow

## Clock tick (2026-12-28)

Every 200 ms → refresh the current time, live add-on displays, opacity input, and any Counter Today day/second change. Rebuild digit parts when the displayed second or settings change, or when the current number animation expires; otherwise retain the prior digit array. Settings preview and the Ctrl-click format toggle invalidate the digits immediately. The existing native resize observer responds only to actual rendered size changes.

## Progress names and controls (2026-12-27)

Display selects the current Daily time row and supplies one bar and optional percentage. Range names remain in Settings Controls and do not affect clock layout.

## Progress daily range display (2026-12-27)

Clock tick → add-on display calculation filters ranges for the local weekday → first unfinished range, otherwise final range → one rendered Progress row. Between ranges the next row is empty; after the last range it stays complete until the configured auto-hide time or midnight. The same selected row supplies the Settings Controls percentage. Existing clock sizing and click-through consume the resulting row without a new native command.

## Counter Today only (2026-12-23)

Today only on → selected Counter state or new local day → `get_counter_chart` from local midnight → once per displayed second, `counterRunPoints` and `counterDayChange` compute the signed change from the live Counter value. Today only off renders the selected all-time balance without a chart read. The query changes no stored run or window input behavior.

A failed history read keeps the dash and schedules at most three more attempts (2, 5, then 15 seconds). A new selected state or local day resets the budget; disabling Today only or destroying the clock cancels pending work. Requests from an older selection cannot overwrite a newer result.

Clock Settings switch and percentage → saved `ClockSettings` → `clock-settings-preview` or `clock-settings-changed` → [clock page](../../../windows/index.html) applies the shared glass class and alpha. [Clock visibility](../clock-visibility.js) then applies its existing whole-stack opacity; the separate Todo window never inherits it.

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
