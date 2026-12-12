# Window pages

Each HTML file in this folder is a separate Tauri WebView entry. The clock uses `index.html`; the other entries are Settings, menu, palette, Todo editor and panel, tutorial, and notification popup. [Vite](../vite.config.js) lists all eight entries, and [Tauri configuration](../src-tauri/tauri.conf.json) plus the runtime Rust window builders load their `windows/*.html` URLs. Keep those paths aligned when adding or moving a page.

The Settings entry is a single Alpine page. Its five panel bodies are assembled from [settings/](settings/README.md) during the Vite HTML transform, before the existing add-on view transform. The built page contains ordinary static markup; there is no runtime fragment fetch. Page JavaScript and styles remain in [src/](../src/doc/architecture.md).
