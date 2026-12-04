# Counter compatibility rollout and final migration

## Compatibility stage implemented now

The single Counter add-on can contain any number of user-created, renameable balances. Default remains renameable but undeletable. Only the selected balance is shown on the clock, and switching stops the previous run. The display format belongs to the one add-on and is shared by every balance.

The original SQLite v2 `counter_state` row (`id = 1`), `counter_run`, and `counter_event` remain the authoritative Default balance and its history. Added balances use `counter_profile_state`, `counter_profile_run`, and `counter_profile_event` in the same `topclock.db`; `counter_meta` owns the selection, cached next ordinal, and Default's optional name. New balance numbering uses the highest ordinal still present plus one, or 1 with only Default; existing balances retain their ordinals and names. A stale cached next ordinal from an earlier build does not determine the new number. `PRAGMA user_version` remains 2. The immediately preceding v2 build therefore opens and edits Default using its unchanged SQL, while ignoring added balances. Returning to the new build shows any Default changes and retains the added balances and selected ID. The new build recovers abandoned runs in both groups at their last durable values on startup. See [Counter storage](../../src-tauri/src/addons/counter_db.rs) and the [native architecture](../../src-tauri/src/addons/doc/architecture.md).

A custom Default name is metadata in `counter_meta.default_name`. The preceding v2 build does not display it, but its Count, Stop, and Reset operations use only the original Default tables and leave the name intact. Returning to the new build displays the saved name again. The compatibility unit test covers that sequence using the v2 SQL; a real older binary still needs the live downgrade check below.

This is compatibility with the immediately preceding v2 build, not a promise that every earlier binary accepts current `settings.json`. Earlier builds may reject newer add-on options. Do not run old and new binaries concurrently against the same app-data directory; their separate processes cannot share a monotonic run clock.

## Release decision

The compatibility stage has no automatic release-count expiry. The owner will review Microsoft Partner Center adoption before scheduling the final migration. Roughly five updates was an example, not a condition in code. Also consider GitHub and developer installs, which Partner Center may not represent. Record the supported oldest version and release decision in the release notes. Until that decision, preserve the v2 Default tables and their write path.

## Final migration to one schema (future work, not implemented)

1. Before writing the migration, test both entry states: a pure v1/v2 database from a user who skipped every compatibility release, and a staged database with extra balances. Include an older-build Count, Stop, and Reset of Default between new-build runs.
2. Specify a unified schema with one state row per balance and balance-owned runs and events. Preserve Default's ID, custom name, current value, direction, revision, reset marker, and history; preserve each added balance's ID, ordinal, name, value, and history; preserve selection and recompute the next ordinal from the surviving balances. Remap run IDs, event sequences, and foreign keys where the two existing run/event tables have overlapping numeric IDs.
3. Make a recoverable backup of `topclock.db` before migration. In one SQLite transaction, create the unified tables, copy and validate every row, update selection references, replace the compatibility tables, and set `PRAGMA user_version = 3`. Abort without altering the original database on a validation or copy failure. Verify foreign keys and counts before considering the migration complete.
4. Remove the two-storage-path Counter code only after the unified migration and its tests pass. Keep a direct migration from pure v1/v2 to the final schema; users are not required to install intermediate releases. Update the Tauri command/event tests, repository architecture and workflow docs, release notes, and downgrade guidance.
5. Test clean upgrade, skipped-release upgrade, old-build edits of Default, old-build Reset, selected nondefault recovery, and migration rollback with disposable databases. Run frontend build and Rust tests, then exercise the real Windows app with disposable config data.

After that final release, the old v2 build will no longer open the migrated database. This change needs an explicit release decision after the adoption review; no current code or schedule triggers it automatically.
