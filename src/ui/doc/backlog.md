# Shared frontend UI backlog

- [ ] Live-check shared dropdown placement, thin dark scrollbar on long font lists, keyboard navigation, Tab order, disabled options, translated labels, and long font names in Settings and the Todo editor at narrow Windows window sizes.

- [ ] **Title:** Verify shared surface paint and controls in live Windows windows. **Problem or opportunity:** Vite cannot verify transparent shadow clipping, font rendering, or titlebar pointer targets. **Desired outcome:** Menu, Todo panel, notification, Settings, and tutorial retain their existing appearance and input bounds. **Scope:** Styles and measurement in this folder and their page consumers. **Acceptance criteria:** Check surface shadows near display edges, switch alignment and click targets, Counter and clock glow, and Settings/tutorial titlebar drag and buttons at normal and mixed DPI. **Dependencies and risks:** Requires a running WebView and suitable display setup. **Verification:** Run `npm run tauri:dev` and inspect a packaged build. **Priority:** Medium before release because these are shared visual primitives.

See the [parent backlog](../../doc/backlog.md) for the associated window checks.
