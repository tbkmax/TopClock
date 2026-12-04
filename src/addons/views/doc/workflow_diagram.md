# Bundled view composition

The Counter fragment selects a stored balance, edits its name on change, adds a new selected balance, and confirms deletion of a nondefault balance. Settings invokes `counter_manage` for each operation and refreshes the collection from the native event. The shared format control continues saving through the ordinary settings route. Reset remains a separate confirmation for the selected balance.

Alpine inserts each rail member fragment and binds its localized name as text. The Settings fit-text directive measures that span after insertion and on later translation or rail-width changes. Clicking the surrounding button still selects the same add-on ID.

Vite also inserts `clock-todo.html` into the dedicated panel page. Alpine renders the task snapshot while the native panel is hidden; a size report and clock slot anchor precede the show event. The reveal transition affects paint only, so it cannot change clock geometry.

The build-time fragment composer selects Todo's clock and Settings views from the fixed registry. At runtime Alpine receives text-bound task snapshots; each checkbox dispatches complete or undo, while detail/edit controls open the focused editor. The Settings archive disclosure queries completed occurrences and can close without changing task state. Delete acts on the selected occurrence after confirmation. Other add-on fragments remain conditionally rendered.

The build still inserts allowlisted fragments before runtime. On insertion, [i18n/index.js](../../../i18n/index.js) observes new elements and translates their explicit static keys; Alpine updates reactive labels separately. The view selection flow below is unchanged.

Counter follows the existing static fragment flow below. [counter.html](../counter.html) offers `H:MM:SS` or `D:HH:MM` as a saved instance option; the selected Counter inspector opens [counter-details.html](../counter-details.html), which sends the Direction glow slider value through Settings' ordinary save path. [counter.html](../counter.html) keeps Reset in a separate confirmation modal and only its confirmed button dispatches the reset action. [clock-row.html](../clock-row.html) shows the semantic text color, accessible signed state, and motion glow returned by the definition. The existing clock container measurement resizes the native window when either format gains digits. Either position in a pair keeps the chosen intensity while the neighboring add-on stays uncolored. The menu uses the three action descriptors and has no Reset entry.

The production build loads the shared glow CSS before the clock page's base CSS. The Counter motion selectors include each clock row's class, so the later `.addon-line` text shadow does not cover the colored glow.

The Counter classes also set blur-distance variables to 4px and 8px. The common shadow rule uses those values in the desktop clock, while its 10px and 20px fallbacks retain the Ctrl-held clock treatment.


The Timer Settings fragment calls `timerChange('mode', value)` even while the session runs; Settings asks for confirmation when needed and sends the choice through the host. The selected inspector's shared Details action opens the allowlisted Timer preset editor. That editor changes only the Timer preset list and both Timer warning preferences through the ordinary Settings save controller. The menu disclosures are rendered in [menu.html](../../../../menu.html) from each compiled add-on's sections, with one expanded section at a time.

The [Region editor fragment](../region-clock.html) mounts only when its parent `addon` is a Region clock. It creates one local `regionZonePicker`, receives shared country/city/ID records from Settings, and displays city/country labels plus exact IDs. Focus opens the list, typing filters it, and a pointer or Enter commits a selected ID through the parent Settings method. Escape, Tab, or blur closes the list and restores the selected label. A Settings language change updates the records; search state is never serialized.

The [rail member fragment](../settings-row.html) has one root for each `x-for` item, including each member of a pair. Clicking its icon-and-name button selects one ID for the middle inspector and closes the Add catalog; clicking Remove calls the existing instance deletion path and clears any pair metadata for that member. Using a grip still reorders, swaps, combines, or splits through [instance-editor.js](../../instance-editor.js). Paired rows expose group and member switches, shared scale, and Split in the rail. The group switch is on when either member is enabled and turns both off when clicked; clicking it while off turns both on. Selection and catalog visibility are local and are not saved. See the [layout workflow](../../doc/workflow_diagram.md#pair-layout-and-editing).

A selected Progress instance calls `openAddonDetails(kind)` on the Settings Alpine component. The compiled definition selects the allowlisted `progress-details.html` fragment. The dialog edits shared presets through the ordinary Settings save controller; the view fragment does not invoke native commands. Its content stays in a vertical block above a separately styled modal action footer.

These are static HTML fragments and a build process, so a class diagram would imply runtime objects that do not exist. The sequence below shows the actual ownership boundary.

```mermaid
sequenceDiagram
    participant Vite as Vite transformIndexHtml
    participant Registry as addon registry
    participant Files as Local view files
    participant Page as index.html or settings.html
    participant Alpine as Alpine startup
    Vite->>Registry: Read registered view keys
    Vite->>Files: Resolve allowlisted row and type fragments
    alt Missing or unknown slot
        Vite-->>Vite: Fail composition
    else All fragments present
        Vite->>Page: Insert static markup
        Page->>Alpine: Initialize composed templates
    end
```

The [add-on build helper](../../build-fragments.js) performs the lookup. [clock-row.html](../clock-row.html) renders the common display shape from the type modules. [settings-row.html](../settings-row.html) renders selectable rail members, while registered Settings type fragments render in the selected inspector. Runtime data never becomes markup during this flow.
