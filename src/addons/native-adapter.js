import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// Preserve the public Tauri command and event contract; this mapping is bundled code.
export const nativeAddonAdapter = {
    getTimer: () => invoke('get_timer_state'),
    getProgress: () => invoke('get_progress_timer_states'),
    getCounter: () => invoke('get_counter_state'),
    manageCounter: (operation, id = null, name = null, confirmedDelete = false) =>
        invoke('counter_manage', { operation, id, name, confirmedDelete }),
    onTimer: (callback) => listen('timer-state-changed', ({ payload }) => callback(payload)),
    onProgress: (callback) => listen('progress-timer-states-changed', ({ payload }) => callback(payload)),
    onCounter: (callback) => listen('counter-state-changed', ({ payload }) => callback(payload)),
    setEnabled: (id, enabled) => invoke('set_addon_enabled', { id, enabled }),
    action(addon, action, confirmedReset = false, expectedSelectedId = null) {
        if (addon.kind === 'timer') return invoke('timer_action', { action });
        if (addon.kind === 'progress') return invoke('progress_timer_action', { id: addon.id, action });
        if (addon.kind === 'counter') return invoke('counter_action', {
            action, confirmedReset, expectedSelectedId, actionId: globalThis.crypto?.randomUUID?.(),
        });
        if (addon.kind === 'todo' && action === 'add') return invoke('open_todo_editor');
        return Promise.reject(new Error('Add-on has no native actions'));
    },
    menuChoice(addon, choice, confirmation) {
        if (addon.kind === 'timer' && choice.id === `mode-${choice.value}`) {
            return invoke('timer_set_mode', {
                mode: choice.value,
                confirmedReset: Boolean(confirmation.confirmedReset),
                dontShowAgain: Boolean(confirmation.dontShowAgain),
            });
        }
        if (addon.kind === 'timer' && choice.id === `preset-${choice.value}`) {
            return invoke('timer_set_preset', {
                minutes: choice.value,
                confirmedReset: Boolean(confirmation.confirmedReset),
                dontShowAgain: Boolean(confirmation.dontShowAgain),
            });
        }
        if (addon.kind === 'progress' && choice.id === `preset-${choice.value}`) {
            return invoke('progress_timer_set_preset', {
                id: addon.id, minutes: choice.value,
                confirmedReset: Boolean(confirmation.confirmedReset),
                dontShowAgain: Boolean(confirmation.dontShowAgain),
            });
        }
        return Promise.reject(new Error('Add-on menu choice is unavailable'));
    },
};
