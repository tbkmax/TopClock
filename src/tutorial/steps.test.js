import test from 'node:test';
import assert from 'node:assert/strict';
import { settingStepCompleted, stepAlreadySatisfied, steps } from './steps.js';
import { tutorialText } from './copy.js';
import { translate } from '../i18n/index.js';

const date = { id: 'd', kind: 'date', placement: 'below' };
const timer = { id: 't', kind: 'timer', placement: 'below' };
const base = { addons: [], addon_pairs: [], palette_enabled: false, shortcuts: { interaction_modifier: 'Ctrl' } };

test('tutorial steps are stable and action based', () => {
    assert.equal(new Set(steps.map((step) => step.id)).size, steps.length);
    assert.equal(steps[0].id, 'move-clock');
    assert.equal(steps.at(-1).id, 'use-palette');
    assert.equal(steps.some((step) => ['disable-palette', 'restore-palette'].includes(step.id)), false);
});

test('every guide step has complete localized copy', () => {
    const variables = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();
    for (const language of ['en', 'zh-Hans', 'zh-Hant', 'ja']) {
        for (const step of steps) {
            for (const part of ['title', 'body']) {
                const key = `${step.id}.${part}`;
                assert.notEqual(tutorialText(language, key), key);
                assert.doesNotMatch(tutorialText(language, key), /\{\{[\w.]+\}\}/);
                assert.deepEqual(variables(tutorialText(language, key)), variables(tutorialText('en', key)));
            }
        }
    }
});

test('guide navigation and named controls use the Settings labels in every language', () => {
    const labels = {
        welcomeBody: ['tab.general'],
        doneBody: ['palette.title', 'app.settings', 'tab.general'],
        paletteOffAfterTour: ['palette.title', 'app.settings', 'tab.general'],
        'open-menu.body': ['app.settings'],
        'open-settings.title': ['app.settings'],
        'open-settings.body': ['app.settings'],
        'add-date.title': ['addons.date'],
        'add-date.body': ['app.settings', 'tab.addons', 'addons.yours', 'addons.addButton', 'addons.date'],
        'add-timer.title': ['addons.timer'],
        'add-timer.body': ['tab.addons', 'addons.addButton', 'addons.timer'],
        'move-addon.body': ['tab.addons', 'addons.yours', 'addons.date', 'addons.timer'],
        'combine.title': ['addons.date', 'addons.timer'],
        'combine.body': ['addons.yours', 'addons.date', 'addons.timer'],
        'split.title': ['addons.split', 'addons.combined'],
        'split.body': ['addons.combined', 'addons.split', 'addons.date', 'addons.timer'],
        'menu-timer.title': ['addons.timer'],
        'menu-timer.body': ['addons.timer', 'addons.start', 'addons.pause', 'app.settings'],
        'change-modifier.title': ['shortcuts.modifier'],
        'change-modifier.body': ['tab.shortcuts', 'shortcuts.modifier'],
        'enable-palette.title': ['palette.title'],
        'enable-palette.body': ['tab.general', 'tab.shortcuts', 'palette.title', 'shortcuts.modifier'],
        'use-palette.title': ['palette.title'],
        'use-palette.body': ['addons.timer'],
    };
    for (const language of ['en', 'zh-Hans', 'zh-Hant', 'ja']) {
        for (const [step, keys] of Object.entries(labels)) {
            const body = tutorialText(language, step);
            assert.doesNotMatch(body, /\{\{[\w.]+\}\}/);
            for (const key of keys) {
                const label = translate(language, key);
                assert.notEqual(label, key, `Missing UI label ${key}`);
                assert.ok(body.includes(label), `${language} ${step} should include ${label}`);
            }
        }
    }
});

test('saved add-on and palette changes advance only their matching steps', () => {
    const withDate = { ...base, addons: [date] };
    const withBoth = { ...base, addons: [date, timer] };
    const paired = { ...withBoth, addon_pairs: [{ left_id: 'd', right_id: 't', size_percent: 100 }] };
    assert.equal(settingStepCompleted('add-date', base, withDate), true);
    assert.equal(settingStepCompleted('add-date', withDate, withDate), false);
    assert.equal(settingStepCompleted('move-addon', withBoth, { ...withBoth, addons: [timer, date] }), true);
    assert.equal(settingStepCompleted('combine', withBoth, paired), true);
    assert.equal(settingStepCompleted('split', paired, withBoth), true);
    assert.equal(settingStepCompleted('enable-palette', base, { ...base, palette_enabled: true }), true);
    assert.equal(stepAlreadySatisfied('add-timer', withBoth), true);
});
