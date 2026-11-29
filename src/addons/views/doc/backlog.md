# Bundled view backlog

## Side panel visual acceptance

Check long task names, expanded details, remainder link, scroll, and reduced-motion rendering near every screen edge.

## Todo live acceptance

- Inspect Todo row fitting, keyboard focus, detail-card growth, archive disclosure and deletion, and the per-add-on switch in the fixed Settings window and on small displays.

Check the three paired-card controls in live Settings at 760 × 650: both member switches must remain clickable and keyboard accessible, and the Combined thumb must show on when either member is on with no middle position. Check either lone member in the clock and preview at small and large shared sizes. The [combined add-on checklist](../../../doc/backlog.md#combined-add-on-live-acceptance) owns the full Windows acceptance.

The static-key conversion is complete. Existing live Settings checks below still need to confirm newly inserted fragments and language switching in WebView2.

Check the Counter buttons, Reset dialog focus and Escape dismissal, spoken signed state, and menu fit in the fixed-size Settings and native clock windows. Open Counter Details only from the catalog, before and after adding Counter, including when paired. Drag Direction glow through 0%, default 50%, and 100%, then reopen Details to verify the saved value. Compare the default glyph glow with the clock's Ctrl glow and check that it remains on Counter alone in both pair positions and stays legible on light and dark backgrounds. Include all supported languages and the 100-hour display transition in the [frontend Counter checklist](../../../doc/backlog.md#counter-live-windows-acceptance).

Recheck the built clock at 50% and 100% to confirm the higher-specificity motion rule visibly overrides `.addon-line` in the live WebView; inspect both the standalone Counter and both pair positions.

Compare the tightened 4px/8px Counter glow against the supplied screenshot in the live desktop clock and Settings preview at small text sizes. Confirm it remains close to the glyphs without merging into the signed text color.


Check Timer Details and mode confirmation with mouse, keyboard, all supported languages, and combined add-on cards in the [live Timer checklist](../../../doc/backlog.md#timer-menu-live-windows-acceptance). The bundled fragment build check passes; a running WebView is still needed for focus and layout acceptance.

Check the Region search list with country, city, and ID queries; keyboard selection and dismissal; localized country labels; no-match text; and single/paired card layout in the running 760 × 650 Settings window. Confirm a selected zone persists after reopening; see the [frontend dashboard checklist](../../../doc/backlog.md#add-on-dashboard-live-verification).

Check combined-card left/right columns, shared Edit/Done focus and toggle behavior, divider height, expanded editor fit, drag cues, translated labels, and narrow-window wrapping in the [frontend combined add-on acceptance](../../../doc/backlog.md#combined-add-on-live-acceptance).

The catalog Add/Details alignment and Progress dialog layout passed a native 760 × 650 WebView visual check. Verify translated labels, keyboard focus, and an empty preset list in the broader acceptance pass.


Verify that the Progress details entry button opens the same preset dialog as the catalog card at the fixed Settings window size and in every supported language. This is part of the [frontend preset live acceptance](../../../doc/backlog.md#progress-preset-menu-live-acceptance).

## Native WebView layout check

- **Title:** Inspect all extracted views in the running clock and Settings window.
- **Problem or opportunity:** Vite and unit tests verify composition, but they cannot prove Alpine scope, focus, or pixel layout in WebView2.
- **Desired outcome:** Date, Region clock, Timer, and Progress controls render and update in both stacks and the live preview without clipped content or duplicate IDs.
- **Scope:** [clock-row.html](../clock-row.html), [settings-row.html](../settings-row.html), [preview-row.html](../preview-row.html), the four Settings type fragments, and [the Vite helper](../../build-fragments.js).
- **Acceptance criteria:** Check zero and 16 instances, every type, above/below placement, expanded Settings details, progress week grid, immediate Start/Pause labels, menu geometry, translated labels, and keyboard focus at the fixed Settings size. Confirm development and production builds show the same controls.
- **Dependencies and risks:** Requires an interactive Windows WebView2 session and disposable settings. Multiple monitors and mixed DPI broaden the acceptance pass.
- **Verification:** Run `npm run tauri:dev`; compare with a production build where available. Record screenshots and input behavior.
- **Priority:** High before release because build success does not prove Alpine runtime scope.
