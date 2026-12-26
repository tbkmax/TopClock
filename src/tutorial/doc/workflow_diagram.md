# Tutorial frontend workflow

Guide titlebar minimize minimizes the window without finishing the tutorial. Close follows Finish and saves `tutorial_seen` before hiding. After using Mouse palette, the guide completes without changing its enabled state. The completion copy says General can turn it off anytime; the guide reloads saved settings and shows an off-state reminder if the palette is disabled.

Each guide settings read or language event calls `syncLanguage()`, which sets HTML `lang` and localizes the marked page title. Alpine `t()` labels resolve the same language reactively.

On each step, [presentation.js](../presentation.js) supplies ordered action keys and hint metadata. The template translates one complete sentence per row and looks up the same Settings label for each illustrated control. The 500 × 580 window fits the bundled languages at normal text size; if text scaling causes overflow, entering another step resets the action-list scroll position. The heading, status, and arrow/Skip footer remain fixed. The hint does not send a command or advance the step.

```mermaid
classDiagram
    class tutorialApp {
      view
      index
      baseline
      settings
      +start()
      +advance()
      +finish()
    }
    class steps {
      +settingStepCompleted()
      +stepAlreadySatisfied()
    }
    class guideActions {
      key
      icon
      hint
    }
    class reportTutorialAction {
      +emitTo()
    }
    tutorialApp --> steps : checks current step
    tutorialApp --> guideActions : renders current rows
    reportTutorialAction ..> tutorialApp : tutorial-action event
```

The class diagram boxes represent the Alpine component, JavaScript module APIs, and plain guide action data, not native classes. [tutorial.js](../tutorial.js) changes step only when the expected action is reported or [steps.js](../steps.js) recognizes a committed settings change. Every step also has Skip; existing add-ons and switches expose Continue. Back retakes the current saved state as the baseline.

The Add-ons path is Settings → Add-ons catalog → Add on the Date card → Date detail page → Add-ons tab → + Add → Add on the Timer card → Timer detail page → Add-ons tab → centered Your Add-ons overview. Drag handles on that overview move or combine the two items; Split is on the Combined card. The guide's Back button changes its step only; the instructions name the Settings tab to return from each detail page. [copy.js](../copy.js) sends `tutorial.*` keys through the shared translator; control references resolve from the same locale catalog as their Settings labels.

```mermaid
sequenceDiagram
    participant User
    participant Page as Clock, menu, Settings, or palette
    participant Rust as Tauri configuration
    participant Guide as tutorialApp
    User->>Page: Perform a real action
    alt Saved settings action
        Page->>Rust: Existing settings command
        Rust-->>Guide: clock-settings-changed
    else Settings opened through menu or tray
        Page->>Rust: Open Settings
        Rust-->>Guide: tutorial-action after show and focus
    else Clock/menu/palette action
        Page-->>Guide: tutorial-action after success
    end
    Guide->>Guide: Check current step and advance
    User->>Guide: Skip step or end tutorial
    Guide->>Rust: finish_tutorial on end
```

The guide does not block normal application controls. Failed commands and settings writes do not satisfy the corresponding step. Closing the guide follows the same finish route as End tutorial.
