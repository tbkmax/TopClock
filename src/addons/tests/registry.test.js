import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createAddon } from '../model.js';
import { addonCatalog, addonDefinitions } from '../registry.js';
import { composeAddonFragments } from '../build-fragments.js';

test('bundled add-on views reject unknown slots and never use runtime HTML injection', () => {
    for (const page of ['index.html', 'settings.html']) {
        const html = composeAddonFragments(readFileSync(new URL(`../../../${page}`, import.meta.url), 'utf8'));
        assert.doesNotMatch(html, /<!-- addon-view:/);
        assert.doesNotMatch(html, /\bx-html\s*=/);
        assert.match(html, /addon-instance|addon-line/);
        if (page === 'settings.html') {
            assert.match(html, /class="addon-inspector-specific"/);
            assert.match(html, /id="addon-layout-rail"/);
            assert.match(html, /class="addon-select-button"/);
            assert.match(html, /class="addon-rail-remove"/);
            assert.match(html, /class="addon-catalog-icon"/);
            assert.match(html, /<path :d="item.iconPath"><\/path>/);
            assert.doesNotMatch(html, /addon-preview-clock|previewLayout\(\)/);
        }
    }
    assert.throws(() => composeAddonFragments('<!-- addon-view:unknown -->'), /Invalid add-on view slot/);
    assert.deepEqual(addonDefinitions.map(({ kind }) => kind), ['date', 'region_clock', 'timer', 'progress', 'counter', 'todo']);
    assert.ok(addonDefinitions.every(({ iconPath }) => typeof iconPath === 'string' && iconPath.startsWith('M')));
    assert.deepEqual(addonCatalog.map(({ iconPath }) => iconPath), addonDefinitions.map(({ iconPath }) => iconPath));
});

test('bundled definitions keep the native kind and action fixture', () => {
    const fixture = JSON.parse(readFileSync(new URL('../contracts.json', import.meta.url), 'utf8'));
    assert.deepEqual(addonDefinitions.map(({ kind }) => kind), Object.keys(fixture));
    for (const definition of addonDefinitions) {
        const addon = createAddon(definition.kind);
        if (addon.kind === 'progress') addon.options.mode = 'countdown';
        const actions = definition.actions(addon, { timerSession: null, progressTimerSessions: {} });
        assert.deepEqual(actions.map(({ id }) => id), fixture[definition.kind]);
    }
});
