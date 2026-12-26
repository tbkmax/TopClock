// Visual hints are data, not translated markup. Labels always come from the
// same catalog keys as the controls that the guide asks the user to find.
export const guideActions = {
    'move-clock': [
        { key: 'move-clock.hold', icon: 'key', hint: { type: 'key', value: 'modifier' } },
        { key: 'move-clock.drag', icon: 'drag', hint: { type: 'gesture', label: 'dragHint' } },
        { key: 'move-clock.release', icon: 'pointer' },
    ],
    'open-menu': [
        { key: 'open-menu.hold', icon: 'key', hint: { type: 'key', value: 'modifier' } },
        { key: 'open-menu.click', icon: 'menu', hint: { type: 'gesture', label: 'rightClickHint' } },
    ],
    'open-settings': [
        { key: 'open-settings.menu', icon: 'menu', hint: { type: 'button', label: 'app.settings' } },
        { key: 'open-settings.tray', icon: 'pointer', alternate: true, hint: { type: 'gesture', label: 'trayHint' } },
    ],
    'add-date': [
        { key: 'add-date.open', icon: 'route', hint: { type: 'route', labels: ['app.settings', 'tab.addons'] } },
        { key: 'add-date.catalog', icon: 'button', hint: { type: 'button', label: 'addons.addButton', prefix: '+' } },
        { key: 'add-date.card', icon: 'button', hint: { type: 'button', label: 'addons.addButton' } },
    ],
    'add-timer': [
        { key: 'add-timer.return', icon: 'route', hint: { type: 'route', labels: ['tab.addons'] } },
        { key: 'add-timer.catalog', icon: 'button', hint: { type: 'button', label: 'addons.addButton', prefix: '+' } },
        { key: 'add-timer.card', icon: 'button', hint: { type: 'button', label: 'addons.addButton' } },
    ],
    'move-addon': [
        { key: 'move-addon.return', icon: 'route', hint: { type: 'route', labels: ['tab.addons'] } },
        { key: 'move-addon.drag', icon: 'drag', hint: { type: 'gesture', label: 'dragHint' } },
    ],
    'combine': [
        { key: 'combine.find', icon: 'route', hint: { type: 'choice', labels: ['addons.date', 'addons.timer'] } },
        { key: 'combine.drag', icon: 'drag', hint: { type: 'gesture', label: 'dragHint' } },
    ],
    'split': [
        { key: 'split.choose', icon: 'button', hint: { type: 'button', label: 'addons.split' } },
    ],
    'menu-timer': [
        { key: 'menu-timer.open', icon: 'menu', hint: { type: 'key', value: 'modifier' } },
        { key: 'menu-timer.choose', icon: 'button', hint: { type: 'choice', labels: ['addons.start', 'addons.pause'] } },
    ],
    'change-modifier': [
        { key: 'change-modifier.open', icon: 'route', hint: { type: 'route', labels: ['app.settings', 'tab.shortcuts'] } },
        { key: 'change-modifier.choose', icon: 'key', hint: { type: 'select', label: 'shortcuts.modifier' } },
        { key: 'change-modifier.use', icon: 'pointer' },
    ],
    'enable-palette': [
        { key: 'enable-palette.open', icon: 'route', hint: { type: 'route', labels: ['app.settings', 'tab.general'] } },
        { key: 'enable-palette.key', icon: 'key', hint: { type: 'route', labels: ['tab.shortcuts'] } },
        { key: 'enable-palette.switch', icon: 'button', hint: { type: 'switch', label: 'palette.title' } },
    ],
    'use-palette': [
        { key: 'use-palette.hold', icon: 'key', hint: { type: 'key', value: 'paletteKey' } },
        { key: 'use-palette.point', icon: 'pointer', hint: { type: 'gesture', label: 'pointerHint' } },
        { key: 'use-palette.release', icon: 'pointer' },
    ],
};

export const guideIconPaths = {
    key: 'M4 7h16v10H4z M7 10h1 M11 10h1 M15 10h1 M7 14h10',
    drag: 'M6 5v14 M3 8l3-3 3 3 M3 16l3 3 3-3 M18 6v12 M15 9l3-3 3 3 M15 15l3 3 3-3',
    pointer: 'M5 3l2 17 4-5 3 5 3-2-3-5 6-1z',
    menu: 'M5 6h14 M5 12h14 M5 18h14',
    route: 'M4 7h6v10H4z M14 7h6v10h-6z M11 12h2',
    button: 'M5 6h14v12H5z M9 12h6',
};
