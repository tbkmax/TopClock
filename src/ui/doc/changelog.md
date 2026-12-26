# Shared frontend UI changelog

### Fixed

#### 2026-12-25 - Restore selections after options load

- Floating dropdowns now show a saved value when its option arrives after the select first renders. Reconciliation does not fire a change event or write settings; unavailable values keep the current selection.

### Changed

#### 2026-12-23 - Share the translucent desktop surface

- Moved the Todo panel's existing glass paint into a shared style for the optional clock background. Todo and notification keep their former default colors, blur, border, shadow, and reduced-transparency fallback. No user action is required.

### Changed

#### 2026-12-20 - Match dropdown scrollbars to Settings

- Styled long dropdown lists with a thin dark scrollbar and a Windows WebView fallback, replacing the bright browser default.

#### 2026-12-20 - Share floating dropdown controls

- Moved the Todo select decorator into shared UI and applied it to Settings selects. The native selects still handle values and saves; the focused Todo editor retains the same menu.

#### 2026-12-12 - Create shared UI folder and documentation

- Collected the existing floating-surface helper and styles used by multiple windows. Their rendering and window-measurement contracts are unchanged. No migration or user action is required.
