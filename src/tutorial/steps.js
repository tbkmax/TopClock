export const steps = [
    { id: 'move-clock', event: 'move-clock' },
    { id: 'open-menu', event: 'open-menu' },
    { id: 'open-settings', event: 'open-settings' },
    { id: 'add-date', setting: true },
    { id: 'add-timer', setting: true },
    { id: 'move-addon', setting: true },
    { id: 'combine', setting: true },
    { id: 'split', setting: true },
    { id: 'menu-timer', event: 'menu-timer' },
    { id: 'change-modifier', setting: true },
    { id: 'enable-palette', setting: true },
    { id: 'use-palette', event: 'use-palette' },
    { id: 'disable-palette', setting: true },
];

const hasKind = (settings, kind) => Boolean(settings?.addons?.some((addon) => addon.kind === kind));
const dateTimerPair = (settings) => {
    const byId = new Map((settings?.addons || []).map((addon) => [addon.id, addon.kind]));
    return Boolean(settings?.addon_pairs?.some((pair) =>
        [byId.get(pair.left_id), byId.get(pair.right_id)].sort().join(':') === 'date:timer'));
};
const layout = (settings) => (settings?.addons || [])
    .map((addon) => `${addon.id}:${addon.placement}`).join('|');

export function settingStepCompleted(id, before, after) {
    if (!after) return false;
    switch (id) {
        case 'add-date': return !hasKind(before, 'date') && hasKind(after, 'date');
        case 'add-timer': return !hasKind(before, 'timer') && hasKind(after, 'timer');
        case 'move-addon': return hasKind(after, 'date') && hasKind(after, 'timer') && layout(before) !== layout(after);
        case 'combine': return !dateTimerPair(before) && dateTimerPair(after);
        case 'split': return dateTimerPair(before) && !dateTimerPair(after);
        case 'change-modifier': return before?.shortcuts?.interaction_modifier !== after.shortcuts?.interaction_modifier;
        case 'enable-palette': return !before?.palette_enabled && after.palette_enabled;
        case 'disable-palette': return Boolean(before?.palette_enabled) && !after.palette_enabled;
        default: return false;
    }
}

export function stepAlreadySatisfied(id, settings) {
    switch (id) {
        case 'add-date': return hasKind(settings, 'date');
        case 'add-timer': return hasKind(settings, 'timer');
        case 'combine': return dateTimerPair(settings);
        case 'split': return !dateTimerPair(settings);
        case 'enable-palette': return Boolean(settings?.palette_enabled);
        case 'disable-palette': return !settings?.palette_enabled;
        default: return false;
    }
}
