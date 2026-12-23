# Built-in definitions backlog

- [ ] Verify the Counter chart resumes at the correct width after Controls → Settings → Controls, and that the plot, cursor, right-axis drag, and running pulse remain aligned in a narrow Windows WebView.

- [ ] Check the Timer preset and warning card in a live Settings WebView in countdown and stopwatch modes, including add/remove, both switches, fold state, translations, and narrow-width layout. The existing save and native menu paths must remain synchronized after reopening Settings.

- [ ] Live-check the task deletion warning at the smallest Settings size in all four languages, including a long task name, recurring scope dropdown, action visibility, and scrolling within the dialog when needed. See the [Settings acceptance check](../../../settings/doc/backlog.md).

- [ ] **Title:** Confirm Todo glass rendering after interactions. **Problem or opportunity:** The reported first-open transparency difference has no confirmed app-state cause; transparent WebView2 backdrop rendering needs a live check. **Desired outcome:** The chosen background percentage looks consistent from first show through task interaction and reopening. **Scope:** [Todo style](../todo.css), [panel view](../../views/clock-todo.html), and [following window](../../../../src-tauri/src/windows/addon_panel.rs). **Acceptance criteria:** Compare computed CSS background and reduced-transparency media result with visible pixels at first show and after use; check whether opacity changes inside the rounded card or across its full native rectangle. **Dependencies and risks:** Requires a reproducible Windows session; preserve the existing blur and accessibility fallback. **Verification:** `npm run tauri:dev` with a disposable Todo instance. **Priority:** High because the cause remains unconfirmed by static inspection.

- [ ] Check Todo query and transfer controls and Counter chart average trigger at minimum Settings width in a live Windows WebView.

- [ ] Check delete-project checkbox alignment, focus, and long translated label text in the native Settings dialog.

- [ ] Compare the roomier Tasks layout with the native Settings window at the smallest supported width, including long translated task names, archive, and list scrolling.

- [ ] Inspect Todo panel rows, task actions, search, and project/tag/transfer dialogs at minimum Settings width and with long translated text after the spacing update.

- [ ] Check the On-top Display heading and project/sort controls at minimum Settings width in each language.

- [ ] Check long tag/project names, modal height, focus styles, and button wrapping at the minimum Settings size.

- [ ] Inspect project strip scrolling, filter/sort label wrapping, and project/tag dialogs at minimum Settings width and with long project names.

## Todo UI live acceptance

- [ ] Live-check panel resizing on a narrow display and long unbroken task names; confirm the transfer overlay remains visible above the Add-ons inspector.

Live-check Timer wheel rollover at 00:00:01 and 99:59:59, mouse-wheel and drag sensitivity, click-to-type entry for all three columns, invalid/zero rejection, Enter/Escape/blur focus behavior, wheel locking after Pause and completion, Reset restoring the wheel, and save failure recovery in the Windows WebView. The pure helper test covers duration bounds and edit eligibility but cannot prove native gesture behavior.

Check the Counter Chart's calendar range boundaries, Auto versus fixed average values, local-midnight rollover, zero-baseline percentage, cursor values, conditional loading text, and live update cost after a large number of runs in a Windows WebView. Verify averages remain continuous while panning and switching ranges, the selected period survives Settings and app restarts, the right scale drag stays responsive, and the pulse disappears on Stop or when the endpoint leaves the viewport. Unit tests cover transition slopes, idle gaps, time weighting, range availability, and matching average values across visible ranges; the [Settings backlog](../../../settings/doc/backlog.md) owns interaction and layout acceptance.

Check Counter's two format choices and Direction glow in Appearance after restart; verify the separate AFK Behavior card and Controls actions remain available with no Counter Settings fragment.

Confirm a selected Counter shows Direction glow in Appearance at 0%, 50%, and 100%, while the Add catalog no longer offers Counter Details. Reopen Settings to verify persistence.

Named Counter balances and their management view are implemented. Live selection, restart, and cross-window behavior remain in the [Settings acceptance item](../../../settings/doc/backlog.md#add-on-content-cards-live-acceptance) and [host backlog](../../doc/backlog.md).

Check the six bundled icons at native display scaling, including narrow monitor fitting and translated names. Confirm icon shape and contrast remain clear in both the Add catalog and paired rail rows.

## Todo live acceptance

- An isolated Windows dev screenshot confirmed the full Todo shadow and opaque detail card over a bright patterned desktop. Still check long translated task names, high task counts and the remainder link on small displays, screen-edge shadow paint, and reduced-transparency styling. Pure display tests cover ordering and the three-minute cutoff.

Check the Counter formatter against a live Windows wall-clock adjustment and sleep/resume. The new unit case covers wall-clock correction while running, but a WebView check must confirm the displayed Stop result and direction glow stay aligned with the native database.

The localization import move is complete. Existing visual and native checks below still cover weekday and Region labels in supported languages.

Confirm Counter's default `H:MM:SS` per-second display through 100 and 1,000 hours, and the manually selected `D:HH:MM` display with minutes retained, and blue/red running versus light blue/red stopped text on both dark and light desktop backgrounds. Verify the direction text glow follows active count direction across sign changes and disappears on Stop, including at zero and in a pair. Exercise 0%, the 50% default, and 100% glow intensity; compare 50% with the Ctrl-held clock and confirm both clock and preview update and retain the setting after restart. Verify zero uses the configured text color and that the text color changes promptly after Stop or restart; see the [frontend Counter checklist](../../../doc/backlog.md#counter-live-windows-acceptance).


Confirm Timer preset edits stay independent of Progress and that stopwatch hides Set while both modes retain Mode, Start/Pause, and Reset in the [live Timer checklist](../../../doc/backlog.md#timer-menu-live-windows-acceptance). Frontend choice tests cover the definition path; native WebView interaction remains open.

Region country/city matching and test-runtime zone coverage are unit-tested. Refresh the bundled [IANA country map](../zone-country-codes.js) when updating tzdb/ICU data. Verify the [Settings-only picker](../region-picker.js) keyboard navigation, focus, localized labels, and list scrolling in the running Windows WebView as part of the [frontend dashboard acceptance](../../../doc/backlog.md#add-on-dashboard-live-verification).

Verify Progress preset choices and warning behavior in a native multi-display session, including a changed preset list while the menu is open. See the [frontend checklist](../../../doc/backlog.md#separate-menu-live-acceptance).


Live verification of the new Progress menu labels and two independent countdowns remains in the [frontend preset checklist](../../../doc/backlog.md#progress-preset-menu-live-acceptance).

No folder-specific feature is pending from this refactor. The [host backlog](../../doc/backlog.md) tracks live Start/Pause and cross-window verification, and the [frontend backlog](../../../doc/backlog.md) tracks Progress styling, layout, localization, and display acceptance. Future installable or connected add-ons remain proposals in the [refactor plan](../../../../doc/feature/ADDON_REFACTOR_PLAN.md), not implemented behavior.

- [ ] **Todo List live acceptance:** Live-check long task names, project marker colors, and dependency cues at narrow panel widths. The frontend build and automated tests cover static contracts, but cannot prove native WebView behavior.

- [ ] Live-check the on-top marker colors, project filter, sort, and +x remainder link together in the native panel.

- [ ] Live-check a task due far in the future appears in the panel and the +x remainder link remains reachable.
