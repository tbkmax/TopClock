import { emitTo } from '@tauri-apps/api/event';

// Existing windows report only real, completed actions. The guide owns all
// step order and interpretation, so normal application behavior is unchanged.
export function reportTutorialAction(action) {
    emitTo('tutorial', 'tutorial-action', action).catch(console.error);
}
