# Platform service changelog

### 2026-12-23 - Enable sign-in launch for new users

- New Store and direct-build profiles now request sign-in launch once after their first settings save. An existing startup entry, user-disabled task, or existing settings profile keeps its prior Windows state. No operator action is required; installed-package behavior still needs a live check.

### 2026-12-12 - Observe local away states

- Added one Windows observer for last input, screen saver, sleep, lock, and session display off. It reads no input content and makes no network call. No operator action is required.

### Changed

#### 2026-11-17 - Group Windows services and add folder documentation

- WebView2, locale, fonts, sign-in launch, and Store update code now share a platform folder. Their commands and direct-versus-packaged behavior remain unchanged; no user action is required.

Earlier platform history remains in the [Rust application changelog](../../doc/changelog.md).
