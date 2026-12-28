import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createAddon } from '../model.js';
import { addonCatalog, addonDefinitions } from '../registry.js';
import { composeAddonFragments } from '../build-fragments.js';
import { composeSettingsFragments } from '../../../windows/settings/assemble.js';
import { catalogs, supportedLanguages } from '../../i18n/locales/index.js';

test('bundled add-on views reject unknown slots and never use runtime HTML injection', () => {
    for (const page of ['index.html', 'settings.html']) {
        const source = readFileSync(new URL(`../../../windows/${page}`, import.meta.url), 'utf8');
        const html = composeAddonFragments(page === 'settings.html' ? composeSettingsFragments(source) : source);
        assert.doesNotMatch(html, /<!-- addon-view:/);
        assert.doesNotMatch(html, /\bx-html\s*=/);
        assert.match(html, /addon-instance|addon-line/);
        if (page === 'settings.html') {
            assert.match(html, /class="addon-inspector-specific"/);
            assert.match(html, /@input="setCounterHaloIntensity\(/);
            assert.match(html, /@change="editAddonOption\(addon, 'format'/);
            assert.match(html, /t\('addons.counterTodayOnly'\)/);
            assert.match(html, /t\('addons.showAfterStart'\)/);
            assert.match(html, /t\('addons.hideFinishedAfter30Seconds'\)/);
            const cardOrder = ['addon-inspector-management"', 'addon-inspector-options"', 'addon-inspector-appearance"']
                .map((name) => html.indexOf(name));
            assert.ok(cardOrder.every((position) => position >= 0));
            assert.ok(cardOrder[0] < cardOrder[1] && cardOrder[1] < cardOrder[2]);
            assert.match(html, /class="addon-management-specific"/);
            assert.match(html, /class="addon-preferences-specific"/);
            assert.match(html, /class="timer-preferences-content countdown-presets-content"/);
            assert.match(html, /class="progress-preferences-content countdown-presets-content"/);
            assert.match(html, /progress-control-page/);
            assert.match(html, /@input="updateProgressAppearance\(addon.id, 'bar_length_percent'/);
            assert.doesNotMatch(html, /addon-view:details-types|openAddonDetails\(|activeAddonDetailsKind/);
            assert.match(html, /class="counter-balances-table"/);
            assert.match(html, /class="counter-chart-plot"/);
            assert.match(html, /class="counter-workbench"/);
            assert.match(html, /class="counter-workbench-action counter-workbench-reset"[^>]*@click="requestCounterReset\(\)"/);
            assert.match(html, /@click="confirmCounterReset\(\)"/);
            assert.ok(html.indexOf('addon-inspector-chart"') < html.indexOf('addon-inspector-management"'));
            assert.match(html, /saveCounterRename\(profile, \$event\.currentTarget\)/);
            assert.match(html, /cancelCounterRename\(\$event\.currentTarget\)/);
            assert.match(html, /class="todo-settings todo-management"/);
            assert.match(html, /class="todo-recurring"/);
            assert.match(html, /class="todo-retention-settings"/);
            assert.match(html, /class="todo-series-remove"[^>]*@click="manageTodoSeries\(series, 'remove'\)"/);
            assert.match(html, /@click="manageTodoSeries\(series, series\.paused \? 'resume' : 'pause'\)"/);
            assert.doesNotMatch(html, /manageTodoSeries\(series, 'stop'\)|series\.paused \? '▶' : 'Ⅱ'/);
            assert.doesNotMatch(html, /todoSeriesHint|todoRetentionHint/);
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
    assert.deepEqual(addonDefinitions.filter(({ managementViewKey }) => managementViewKey).map(({ kind }) => kind), ['counter', 'todo']);
    assert.deepEqual(addonDefinitions.filter(({ chartViewKey }) => chartViewKey).map(({ kind }) => kind), []);
    assert.deepEqual(addonDefinitions.filter(({ appearanceViewKey }) => appearanceViewKey).map(({ kind }) => kind), ['timer', 'progress', 'counter']);
    assert.deepEqual(addonDefinitions.filter(({ behaviorViewKey }) => behaviorViewKey).map(({ kind }) => kind), ['counter']);
    assert.deepEqual(addonDefinitions.filter(({ preferencesViewKey }) => preferencesViewKey).map(({ kind }) => kind), ['timer', 'progress', 'todo']);
    assert.equal(addonDefinitions.find(({ kind }) => kind === 'progress').preferencesVisible({ options: { mode: 'countdown' } }), true);
    assert.equal(addonDefinitions.find(({ kind }) => kind === 'progress').preferencesVisible({ options: { mode: 'date' } }), false);
    assert.equal(addonDefinitions.find(({ kind }) => kind === 'counter').settingsViewKey, 'counter-workbench');
    for (const field of ['managementTitleKey', 'behaviorTitleKey', 'preferencesTitleKey']) {
        assert.ok(addonDefinitions.every((definition) => !definition[field] ||
            supportedLanguages.every((language) => catalogs[language][definition[field]])));
    }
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
