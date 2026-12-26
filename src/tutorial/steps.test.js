import test from 'node:test';
import assert from 'node:assert/strict';
import { settingStepCompleted, stepAlreadySatisfied, steps } from './steps.js';
import { tutorialText } from './copy.js';
import { guideActions, guideIconPaths } from './presentation.js';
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
            assert.ok(guideActions[step.id]?.length, `${step.id} needs readable action rows`);
            for (const key of [`${step.id}.title`, ...guideActions[step.id].map((action) => action.key)]) {
                assert.notEqual(tutorialText(language, key), key);
                assert.doesNotMatch(tutorialText(language, key), /\{\{[\w.]+\}\}/);
                assert.deepEqual(variables(tutorialText(language, key)), variables(tutorialText('en', key)));
            }
            for (const action of guideActions[step.id]) {
                assert.ok(guideIconPaths[action.icon], `${action.key} needs an icon`);
                if (action.hint?.type === 'gesture') assert.notEqual(tutorialText(language, action.hint.label), action.hint.label);
            }
        }
    }
});

test('guide navigation and named controls use the Settings labels in every language', () => {
    const labels = {
        welcomeBody: ['tab.general'],
        doneBody: ['palette.title', 'app.settings', 'tab.general'],
        paletteOffAfterTour: ['palette.title', 'app.settings', 'tab.general'],
        'open-settings.title': ['app.settings'],
        'add-date.title': ['addons.date'],
        'add-timer.title': ['addons.timer'],
        'combine.title': ['addons.date', 'addons.timer'],
        'split.title': ['addons.split', 'addons.combined'],
        'menu-timer.title': ['addons.timer'],
        'change-modifier.title': ['shortcuts.modifier'],
        'enable-palette.title': ['palette.title'],
        'use-palette.title': ['palette.title'],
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
        for (const actions of Object.values(guideActions)) for (const action of actions) {
            const keys = action.hint?.labels || (action.hint?.label && action.hint.type !== 'gesture' ? [action.hint.label] : []);
            for (const key of keys) {
                const label = translate(language, key);
                assert.notEqual(label, key, `Missing UI label ${key}`);
                assert.ok(tutorialText(language, action.key).includes(label), `${language} ${action.key} should include ${label}`);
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
