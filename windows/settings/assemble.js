import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const settingsEntry = resolve(import.meta.dirname, '../settings.html');
const panels = ['notifications', 'clock', 'addons', 'shortcuts', 'general'];
const panelFiles = new Map(panels.map((name) => [name, resolve(import.meta.dirname, `${name}.html`)]));

export function composeSettingsFragments(html) {
    let composed = html;
    for (const [name, file] of panelFiles) {
        const marker = new RegExp(`^[\\t ]*<!-- settings-view:${name} -->\\r?\\n`, 'gm');
        const matches = [...composed.matchAll(marker)];
        if (matches.length !== 1) throw new Error(`Expected one Settings panel slot: ${name}`);
        composed = composed.replace(marker, () => readFileSync(file, 'utf8'));
    }
    if (composed.includes('<!-- settings-view:')) throw new Error('Unknown Settings panel slot');
    return composed;
}

export function settingsFragmentsPlugin() {
    return {
        name: 'bundled-settings-fragments',
        transformIndexHtml(html, context) {
            return resolve(context.filename) === settingsEntry ? composeSettingsFragments(html) : html;
        },
        configureServer(server) {
            const files = new Set(panelFiles.values());
            server.watcher.add([...files]);
            server.watcher.on('change', (file) => {
                if (files.has(resolve(file))) server.ws.send({ type: 'full-reload', path: '/windows/settings.html' });
            });
        },
    };
}
