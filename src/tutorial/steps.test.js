import test from 'node:test';
import assert from 'node:assert/strict';
import { settingStepCompleted, stepAlreadySatisfied, steps } from './steps.js';
import { tutorialText } from './copy.js';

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
                assert.deepEqual(variables(tutorialText(language, key)), variables(tutorialText('en', key)));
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
