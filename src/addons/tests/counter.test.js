import assert from 'node:assert/strict';
import test from 'node:test';
import { createAddon, displayAddon } from '../model.js';
import { counterDisplay, counterValue } from '../builtins/counter.js';
import { counterDayChange, counterRunPoints } from '../builtins/counter-chart-data.js';
import { addonCatalog, addonDefinitions } from '../registry.js';
import { createAddonController } from '../controller.js';

test('Counter display keeps a signed balance and uses the selected format', async () => {
    const session = { value_ms: 2 * 3600000, running: true, direction: -1, started_at_ms: 1000 };
    const glowStyle = { '--text-glow-near-alpha': '0.900', '--text-glow-far-alpha': '0.500' };
    assert.deepEqual(counterDisplay(session, 1000), { text: '2:00:00', color: '#3b82f6', direction: 'positive', motion: 'down', glowStyle });
    assert.deepEqual(counterDisplay({ ...session, direction: 1 }, 1000),
        { text: '2:00:00', color: '#3b82f6', direction: 'positive', motion: 'up', glowStyle });
    assert.deepEqual(counterDisplay(session, 4 * 3600000 + 1000), { text: '2:00:00', color: '#ef4444', direction: 'negative', motion: 'down', glowStyle });
    assert.deepEqual(counterDisplay({ value_ms: 2 * 3600000, running: false, direction: -1 }, 0),
        { text: '2:00:00', color: '#93c5fd', direction: 'positive', motion: null, glowStyle: null });
    assert.deepEqual(counterDisplay({ value_ms: -2 * 3600000, running: false }, 0),
        { text: '2:00:00', color: '#fca5a5', direction: 'negative', motion: null, glowStyle: null });
    assert.deepEqual(counterDisplay({ value_ms: 0, running: false }, 0),
        { text: '0:00:00', color: null, direction: 'zero', motion: null, glowStyle: null });
    assert.deepEqual(counterDisplay({ value_ms: -2 * 3600000, running: true, direction: 1, started_at_ms: 0 }, 0),
        { text: '2:00:00', color: '#ef4444', direction: 'negative', motion: 'up', glowStyle });
    assert.deepEqual(counterDisplay({ value_ms: 0, running: true, direction: 1, started_at_ms: 0 }, 0),
        { text: '0:00:00', color: null, direction: 'zero', motion: 'up', glowStyle });
    assert.deepEqual(counterDisplay({ value_ms: 0, running: true, direction: -1, started_at_ms: 0 }, 0),
        { text: '0:00:00', color: null, direction: 'zero', motion: 'down', glowStyle });
    assert.deepEqual(counterDisplay(session, 1000, 0).glowStyle,
        { '--text-glow-near-alpha': '0.000', '--text-glow-far-alpha': '0.000' });
    assert.deepEqual(counterDisplay(session, 1000, 100).glowStyle,
        { '--text-glow-near-alpha': '1.000', '--text-glow-far-alpha': '1.000' });
    assert.equal(counterDisplay({ value_ms: 3723000, running: false }, 0).text, '1:02:03');
    assert.equal(counterDisplay({ value_ms: 12 * 3600000 + 123000, running: false }, 0).text, '12:02:03');
    assert.equal(counterDisplay({ value_ms: 100 * 3600000 - 1000, running: false }, 0).text, '99:59:59');
    assert.deepEqual(counterDisplay({ value_ms: 100 * 3600000, running: false }, 0),
        { text: '100:00:00', color: '#93c5fd', direction: 'positive', motion: null, glowStyle: null });
    assert.equal(counterDisplay({ value_ms: 1000 * 3600000 + 59 * 60000 + 59000, running: false }, 0).text, '1000:59:59');
    assert.equal(counterDisplay({ value_ms: 100 * 3600000, running: false }, 0, 50, 'dhm').text, '4:04:00');
    assert.equal(counterDisplay({ value_ms: 1000 * 3600000 + 59 * 60000, running: false }, 0, 50, 'dhm').text, '41:16:59');
    assert.equal(counterDisplay({ value_ms: -1000 * 3600000, running: false }, 0, 50, 'dhm').text, '41:16:00');
    const counter = createAddon('counter');
    assert.deepEqual(counter.options, {});
    const definition = addonDefinitions.find(({ kind }) => kind === 'counter');
    assert.equal(definition.appearanceViewKey, 'counter-appearance');
    assert.equal(definition.detailsViewKey, undefined);
    assert.equal(addonCatalog.find(({ kind }) => kind === 'counter').hasDetails, false);
    assert.equal(definition.editor.setOption(counter, 'format', 'dhm'), true);
    assert.equal(displayAddon(counter, new Date(1000), {}, { counterSession: { value_ms: 100 * 3600000, running: false } }).text, '4:04:00');
    assert.equal(definition.editor.setOption(counter, 'format', 'automatic'), false);
    assert.equal(counter.options.format, 'dhm');
    assert.equal(displayAddon({ ...counter, options: {} }, new Date(1000), {}, { counterSession: { value_ms: 100 * 3600000, running: false } }).text, '100:00:00');
    assert.equal(definition.editor.setOption(counter, 'format', 'hms'), true);
    assert.deepEqual(counter.options, {});
    assert.deepEqual(displayAddon(counter, new Date(1000), {}, { counterSession: session }).glowStyle, glowStyle);
    assert.deepEqual(displayAddon(counter, new Date(1000), { counter_halo_intensity_percent: 75 }, { counterSession: session }).glowStyle,
        { '--text-glow-near-alpha': '1.000', '--text-glow-far-alpha': '0.750' });
    assert.deepEqual(displayAddon(counter, new Date(1000), { counter_halo_intensity_percent: 0 }, { counterSession: session }).glowStyle,
        { '--text-glow-near-alpha': '0.000', '--text-glow-far-alpha': '0.000' });
    const calls = [];
    const controller = createAddonController({
        getSettings: () => ({ addons: [counter] }),
        getState: () => ({ counterSession: session }),
        dispatchNative: async (_addon, action, options) => { calls.push([action, options]); return {}; },
    });
    assert.deepEqual(controller.menuEntries((key) => key)[0].actions.map((action) => action.id),
        ['start_positive', 'start_negative', 'stop']);
    assert.equal(controller.actionsFor(counter, 'primary-click').length, 0);
    assert.deepEqual(controller.actionsFor(counter, 'counter-reset').map((action) => action.id), ['reset']);
    await assert.rejects(controller.dispatch(counter.id, 'reset', 'clock-menu'), /unavailable/);
    await controller.dispatch(counter.id, 'reset', 'counter-reset', { confirmedReset: true });
    assert.deepEqual(calls, [['reset', { confirmedReset: true }]]);
});

test('Counter live display uses the monotonic receipt anchor after a clock adjustment', () => {
    const session = {
        value_ms: 30_000, running: true, direction: -1,
        started_at_ms: 1_000, received_at_perf_ms: 500,
    };
    assert.equal(counterValue(session, 1_000, 2_500), 28_000);
    assert.equal(counterValue(session, 9_000_000, 2_500), 28_000);
});

test('Counter Today only matches the chart change and leaves the saved balance intact', () => {
    const midnight = new Date(2026, 6, 15).getTime();
    const hour = 3_600_000;
    const snapshot = { opening_balance_ms: 2 * hour, runs: [
        { direction: -1, started_at_utc_ms: midnight + hour,
            ended_at_utc_ms: midnight + 2 * hour, measured_duration_ms: hour },
    ] };
    const today = counterDayChange(counterRunPoints(snapshot, midnight + 3 * hour), midnight + 3 * hour);
    const counter = createAddon('counter');
    const session = { value_ms: hour, running: false };
    assert.equal(today.change, -hour);
    assert.equal(displayAddon(counter, new Date(midnight + 3 * hour), { counter_today_only: true },
        { counterSession: session, counterTodayChange: today.change }).text, '1:00:00');
    assert.equal(displayAddon(counter, new Date(midnight + 3 * hour), { counter_today_only: true },
        { counterSession: session, counterTodayChange: today.change }).direction, 'negative');
    assert.equal(displayAddon(counter, new Date(midnight + 3 * hour), { counter_today_only: false },
        { counterSession: session }).direction, 'positive');
    assert.equal(displayAddon(counter, new Date(midnight + 3 * hour), { counter_today_only: true },
        { counterSession: session }).text, '—');
    assert.deepEqual(counter.options, {});
});
