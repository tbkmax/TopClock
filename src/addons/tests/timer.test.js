import assert from 'node:assert/strict';
import test from 'node:test';
import { createAddon, displayAddon } from '../model.js';
import { createAddonController } from '../controller.js';
import { timerAddon, timerDurationEditable, timerText } from '../builtins/timer.js';
import { TIMER_WHEEL_UNITS, setTimerDurationPart, stepTimerDuration, timerWheelNeighbor, timerWheelValue } from '../builtins/timer-wheel.js';

test('Timer menu separates mode and own presets with reset confirmation', async () => {
    const timer = createAddon('timer');
    const settings = { addons: [timer], timer_countdown_presets: [5, 15], timer_reset_warning_dismissed: false, timer_preset_warning_dismissed: false };
    const state = { timerSession: { running: true, elapsed_ms: 1000, started_at_ms: 0 } };
    const calls = [];
    const controller = createAddonController({
        getSettings: () => settings,
        getState: () => state,
        dispatchNative: async () => ({}),
        dispatchMenuChoiceNative: async (_addon, choice, confirmation) => {
            calls.push([choice.id, confirmation]);
            return { running: false };
        },
    });
    let entry = controller.menuEntries((key) => key, 2000)[0];
    assert.deepEqual(entry.sections.map((section) => section.id), ['mode', 'set']);
    assert.equal(entry.sections[0].choices[0].selected, true);
    assert.equal(entry.sections[0].choices[1].confirm.required, true);
    assert.deepEqual(entry.sections[1].choices.map((choice) => choice.value), [5, 15]);
    assert.equal(entry.sections[1].choices[0].confirm.required, true);
    await controller.dispatchMenuChoice(timer.id, 'mode-stopwatch', { confirmedReset: true, dontShowAgain: true });
    assert.deepEqual(calls, [['mode-stopwatch', { confirmedReset: true, dontShowAgain: true }]]);
    timer.options.mode = 'stopwatch';
    entry = controller.menuEntries((key) => key, 2000)[0];
    assert.deepEqual(entry.sections.map((section) => section.id), ['mode']);
    await assert.rejects(controller.dispatchMenuChoice(timer.id, 'preset-5'), /unavailable/);
    timer.enabled = false;
    assert.deepEqual(controller.menuEntries((key) => key), []);
});

test('Timer display formats a saved countdown session', () => {
    const timer = { options: { mode: 'countdown', duration_seconds: 300 } };
    assert.equal(timerText(timer, { running: false, elapsed_ms: 1000 }, new Date('2026-10-29T13:04:05.000Z').getTime()), '4:59');
    timer.options.duration_seconds = 60;
    assert.equal(timerText(timer, null, 0), '1:00');
    timer.options.duration_seconds = 30;
    assert.equal(timerText(timer, null, 0), '0:30');
});

test('Opt-in Timer display stays visible from first Start until Reset', () => {
    const timer = createAddon('timer');
    const now = new Date('2026-12-24T00:00:00.000Z');
    const hidden = (session) => displayAddon(timer, now, {}, { timerSession: session }).hidden;
    assert.equal(timer.options.show_after_start, false);
    assert.equal(hidden(null), false);
    assert.equal(timerAddon.editor.setOption(timer, 'show_after_start', true), true);
    assert.equal(hidden(null), true);
    assert.equal(hidden({ running: true, elapsed_ms: 0, has_started: true }), false);
    assert.equal(hidden({ running: false, elapsed_ms: 0, has_started: true }), false);
    assert.equal(hidden({ running: false, elapsed_ms: 300_000, finished: true }), false);
    assert.equal(hidden({ running: false, elapsed_ms: 1000 }), false); // older saved session
    assert.equal(hidden({ running: false, elapsed_ms: 0, finished: false, has_started: false }), true);
    timer.options.mode = 'stopwatch';
    assert.equal(hidden({ running: false, elapsed_ms: 0, has_started: true }), false);
    assert.equal(timerAddon.editor.setOption(timer, 'show_after_start', false), true);
    assert.equal(hidden(null), false);
    assert.equal(timerAddon.editor.setOption(timer, 'show_after_start', 'true'), false);
});

test('Finished Timer auto-hide is default off and holds after Snooze or Stop', () => {
    const timer = createAddon('timer');
    const finishedAtMs = 1_000_000;
    const hidden = (nowMs, session) => displayAddon(timer, new Date(nowMs), {}, { timerSession: session }).hidden;
    const finished = { running: false, elapsed_ms: 300_000, finished: true, finished_at_ms: finishedAtMs };
    timer.options.show_after_start = true;
    assert.equal(timer.options.hide_finished_after_30_seconds, false);
    assert.equal(hidden(finishedAtMs + 30_000, finished), false);
    assert.equal(timerAddon.editor.setOption(timer, 'hide_finished_after_30_seconds', true), true);
    assert.equal(hidden(finishedAtMs + 29_999, finished), false);
    assert.equal(hidden(finishedAtMs + 30_000, finished), true);
    assert.equal(hidden(finishedAtMs + 30_000, { ...finished, hold_finished_visible: true }), false);
    assert.equal(hidden(finishedAtMs + 30_000, { ...finished, finished_at_ms: null }), false);
    assert.equal(hidden(finishedAtMs + 30_000, { running: false, elapsed_ms: 1_000, has_started: true }), false);
    assert.equal(hidden(finishedAtMs + 30_000, null), true);
    timer.options.show_after_start = false;
    assert.equal(hidden(finishedAtMs + 30_000, finished), false);
    assert.equal(timerAddon.editor.setOption(timer, 'hide_finished_after_30_seconds', 'true'), false);
});

test('Running Timer completion uses its deadline before the native finish event', () => {
    const timer = createAddon('timer');
    timer.options.show_after_start = true;
    timer.options.hide_finished_after_30_seconds = true;
    const session = { running: true, elapsed_ms: 0, started_at_ms: 1_000, has_started: true };
    assert.equal(displayAddon(timer, new Date(330_999), {}, { timerSession: session }).hidden, false);
    assert.equal(displayAddon(timer, new Date(331_000), {}, { timerSession: session }).hidden, true);
});

test('Typing a wheel value updates one duration part within bounds', () => {
    const [hours, minutes, seconds] = TIMER_WHEEL_UNITS;
    assert.equal(setTimerDurationPart(300, hours, '87'), 313500);
    assert.equal(setTimerDurationPart(300, minutes, '45'), 2700);
    assert.equal(setTimerDurationPart(300, seconds, '07'), 307);
    assert.equal(setTimerDurationPart(300, minutes, '60'), 300);
    assert.equal(setTimerDurationPart(300, hours, '100'), 300);
    assert.equal(setTimerDurationPart(1, seconds, '0'), 1);
    assert.equal(setTimerDurationPart(3600, minutes, '0'), 3600);
});

test('Timer wheels edit hours, minutes, and seconds within the native duration range', () => {
    const [hours, minutes, seconds] = TIMER_WHEEL_UNITS;
    assert.deepEqual(TIMER_WHEEL_UNITS.map((unit) => timerWheelValue(3661, unit)), [1, 1, 1]);
    assert.equal(stepTimerDuration(3600, minutes, -1), 7140);
    assert.equal(timerWheelNeighbor(59, seconds, 1), 0);
    assert.equal(stepTimerDuration(59, seconds, 1), 59);
    assert.equal(stepTimerDuration(1, seconds, -1), 1);
    assert.equal(stepTimerDuration(359999, hours, 1), 3599);
});

test('Countdown duration remains locked after Pause until Reset', () => {
    assert.equal(timerDurationEditable(null), true);
    assert.equal(timerDurationEditable({ running: true, elapsed_ms: 0, has_started: true }), false);
    assert.equal(timerDurationEditable({ running: false, elapsed_ms: 0, has_started: true }), false);
    assert.equal(timerDurationEditable({ running: false, elapsed_ms: 1000 }), false);
    assert.equal(timerDurationEditable({ running: false, elapsed_ms: 0, finished: true }), false);
    assert.equal(timerDurationEditable({ running: false, elapsed_ms: 0, has_started: false }), true);
    assert.equal(timerAddon.preferencesVisible({ options: { mode: 'countdown' } }), true);
    assert.equal(timerAddon.preferencesVisible({ options: { mode: 'stopwatch' } }), false);
});

test('A paused zero-elapsed Timer still asks before menu reset', () => {
    const timer = createAddon('timer');
    const sections = timerAddon.menu.sections(timer, {
        settings: {
            addons: [timer],
            timer_countdown_presets: [5],
            timer_reset_warning_dismissed: false,
            timer_preset_warning_dismissed: false,
        },
        state: { timerSession: { running: false, elapsed_ms: 0, has_started: true } },
        nowMs: 1000,
    });
    assert.equal(sections[0].choices[1].confirm.required, true);
    assert.equal(sections[1].choices[0].confirm.required, true);
});
