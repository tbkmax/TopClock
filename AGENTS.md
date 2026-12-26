# Repository guidance for agents

This is a Windows desktop clock. Vite builds eight Alpine.js pages; Tauri 2 and Rust own the native windows, tray, settings persistence, and Windows input behavior. Read [README.md](README.md), then the nearest `doc/` directory before changing code. Source and configuration are authoritative if a document is stale.

The README is the first stop for people who only want general information about TopClock. Keep it short and focused on what the app does, how to get it, and basic controls. Put detailed feature behavior, configuration choices, storage and compatibility notes, and implementation guidance in the relevant `doc/` files instead; link to them when useful. The **Building from Source** section may retain the practical steps needed to build the app.

## Find the right code

| Area | Responsibility |
| --- | --- |
| `windows/*.html`, `windows/settings/`, `vite.config.js` | Window page entries, Settings panel fragments, and Vite build |
| `src/` | Clock and settings UI, styling, Tauri calls and events |
| `src-tauri/` | Tauri package, window configuration, capabilities and build setup |
| `src-tauri/src/` | Rust commands, persistent configuration, tray, click-through and pointer monitor |
| `scripts/` | Windows toolchain and Tauri command wrapper |

The clock's settings file lives in Tauri's app config directory. The sign-in launch setting uses the current user's Windows Run registry key. Keep the frontend command names, event names, serialized settings fields, and Tauri capabilities aligned when changing either side of a boundary. Preserve click-through behavior unless the user requests a change.

Before editing user-facing text or translation files, read [the localization architecture and contributor rules](src/i18n/doc/architecture.md#adding-or-changing-text). Keep named controls and tutorial references aligned in every supported language.

## Documentation in every code folder

Every maintained folder under `src/`, `src-tauri/`, or `scripts/` must have its **own** `doc/` folder containing `architecture.md`, `workflow_diagram.md`, `changelog.md`, and `backlog.md`. Apply this recursively: if `src/a/` or `src/a/b/` is added, each gets its own `doc/` folder, including asset and configuration subfolders. The repository root is exempt; its existing `doc/` folder is separate. Do not recurse into a `doc/` folder, dependencies, or generated output (`dist/`, `node_modules/`, `.tools/`, `src-tauri/target/`, and `src-tauri/gen/` are examples).

This require accept from user, not doing this automatically: Folders containing only tests and test fixtures, such as `src/addons/tests/`, are exempt from the per-folder `doc/` requirement. Describe their ownership and workflows in the nearest parent code folder's `doc/` files. If production code is added to a test-only folder, the normal `doc/` requirement applies.

Use the four prompts in [`templates/doc/`](templates/doc/) when creating or maintaining those files. Fill them with facts about that folder's actual code and links to the relevant files; do not merely copy the prompts or keep their first-edit instruction. Keep each document scoped to its folder and link to a parent document for wider context. If a template asks for a diagram or section that would misrepresent the code, briefly explain why it does not apply.

Before editing a code folder, read its `doc/` files and the parent code folder's `doc/` files. After a meaningful change, update the affected folders' architecture and workflow descriptions, add a dated changelog entry in `YYYY-MM-DD` form, and update the backlog if work remains or an item was completed. Creating a `doc/` folder is itself a changelog entry. Keep entries about observable behavior and preserve meaningful history, including compatibility and upgrade notes; summarize or remove superseded minor detail. Never treat backlog proposals as implemented behavior.

As the finishing step for a medium or larger change, review the related documentation beyond the new entries. Condense repetitive or obsolete detail, especially in changelogs, while keeping current architecture and core workflows accurate. Compare the documents with source and configuration; report conflicts, stale claims, and likely bugs. Fix small, low-risk issues within scope and ask the user to decide before a medium- or high-risk change.

## Work and verification

- DO NOT use commit, let user do that
- Preserve unrelated local edits. Check `git status --short` before modifying files.
- Use `npm run build` for frontend changes and `cargo test --manifest-path src-tauri/Cargo.toml` for Rust changes. Use `npm run tauri:dev` for interactive Windows behavior when needed.
- Check the clock, settings window, tray actions, Ctrl interactions, settings persistence, and position restore when changing their shared behavior.
- Keep documentation accurate to the current implementation; note any check that could not be run.
