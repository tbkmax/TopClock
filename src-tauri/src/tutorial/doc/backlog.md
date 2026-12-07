# Native tutorial backlog

In the first-run acceptance pass, compare a genuinely fresh Windows profile with a developer prompt reset and an existing profile that has no `tutorial_seen` field. Check both direct and Store-identity paths using the app's Open settings folder action.

## First-run and replay verification

- **Title:** Check guide lifecycle in direct and packaged Windows builds.
- **Problem or opportunity:** Serde and Rust unit tests cover the seen default; a native run is needed to verify window creation, focus, and persistence.
- **Desired outcome:** A fresh install opens the guide once, Skip and Finish suppress later automatic prompts, and General replays it.
- **Scope:** [mod.rs](../mod.rs), [configuration](../../config/model.rs), [Tauri windows](../../../tauri.conf.json), and [capability](../../../capabilities/default.json).
- **Acceptance criteria:** Test fresh, preexisting, migrated legacy, and interrupted first-run profiles; language choice persists; save failure keeps the guide visible; replay does not reset settings. Confirm the guide does not break click-through, tray actions, menu focus, or saved clock positions.
- **Dependencies and risks:** Use disposable configuration directories and a packaged Windows build. The first-run prompt is tied to the configuration file, not an installer receipt.
- **Verification:** Run `cargo test --manifest-path src-tauri/Cargo.toml`, then `npm run tauri:dev` and a packaged smoke pass.
- **Priority:** High before release because a startup or focus regression affects first use.
