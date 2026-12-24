import assert from 'node:assert/strict';
import test from 'node:test';
import { availableCounterRanges, counterAutoAverageWindow, counterAverageAvailable,
    counterAverageEvaluator, counterAverageWindow, counterDayChange, counterMovingAverage,
    counterRangeStart, counterRunPoints, valueAtCounterTime } from '../builtins/counter-chart-data.js';

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

test('Counter chart reconstructs slopes and idle gaps from transitions only', () => {
    const points = counterRunPoints({ opening_balance_ms: 0, runs: [
        { direction: 1, started_at_utc_ms: 0, ended_at_utc_ms: HOUR, measured_duration_ms: HOUR },
        { direction: -1, started_at_utc_ms: 2 * HOUR, ended_at_utc_ms: 3 * HOUR, measured_duration_ms: HOUR },
    ] }, 4 * HOUR);
    assert.deepEqual(points, [
        { x: 0, y: 0 }, { x: HOUR, y: HOUR }, { x: 2 * HOUR, y: HOUR },
        { x: 3 * HOUR, y: 0 }, { x: 4 * HOUR, y: 0 },
    ]);
    assert.equal(valueAtCounterTime(points, 30 * 60_000), HOUR / 2);
    assert.equal(valueAtCounterTime(points, 1.5 * HOUR), HOUR);
    const average = counterMovingAverage(points, 0, 4 * HOUR, HOUR);
    assert.equal(average[0].y, HOUR / 2);
    assert.equal(average.find((point) => point.x === 2 * HOUR).y, HOUR);
    const live = { opening_balance_ms: 1_000, runs: [
        { direction: 1, started_at_utc_ms: 0, ended_at_utc_ms: null, measured_duration_ms: null },
    ] };
    assert.deepEqual(counterRunPoints(live, 2 * HOUR, 2 * HOUR + 1_000), [
        { x: 0, y: 1_000 }, { x: 2 * HOUR, y: 2 * HOUR + 1_000 },
    ]);
    assert.equal(counterRunPoints(live, 3 * HOUR, 3 * HOUR + 1_000).length, 2);
});

test('Counter chart has one range before two days and calendar ranges later', () => {
    const now = new Date(2026, 6, 15).getTime();
    assert.deepEqual(availableCounterRanges(now - DAY, now).map(({ id }) => id), ['1D']);
    assert.deepEqual(availableCounterRanges(now - 2 * DAY, now).map(({ id }) => id), ['1D', '7D', 'All']);
    const older = availableCounterRanges(new Date(2024, 0, 1).getTime(), now).map(({ id }) => id);
    assert.deepEqual(older, ['1D', '7D', '1M', '6M', 'YTD', '1Y', '5Y', 'All']);
    assert.equal(counterRangeStart('1D', now), now - DAY);
    assert.equal(counterRangeStart('YTD', now), new Date(2026, 0, 1).getTime());
    assert.equal(counterRangeStart('1M', new Date(2026, 2, 31).getTime()), new Date(2026, 1, 28).getTime());
    assert.equal(counterRangeStart('1Y', new Date(2024, 1, 29).getTime()), new Date(2023, 1, 28).getTime());
    assert.equal(counterAverageWindow('short'), 10 * DAY);
    assert.equal(counterAverageWindow('middle'), 50 * DAY);
    assert.equal(counterAverageWindow('long'), 200 * DAY);
    assert.equal(counterAverageWindow('off'), 0);
    assert.equal(counterAverageAvailable('short', now - 9 * DAY, now), false);
    assert.equal(counterAverageAvailable('short', now - 10 * DAY, now), true);
    assert.equal(counterAverageAvailable('long', now - 199 * DAY, now), false);
    assert.equal(counterAverageAvailable('long', now - 200 * DAY, now), true);
    assert.equal(counterAverageAvailable('auto', null, now), true);
    assert.equal(counterAutoAverageWindow('1D', now - DAY, now, now - 7 * DAY), HOUR);
    assert.equal(counterAutoAverageWindow('7D', now - 7 * DAY, now, now - 7 * DAY), 12 * HOUR);
    assert.equal(counterAutoAverageWindow('1D', now - DAY, now, now - 2 * HOUR), 30 * 60_000);
    assert.equal(counterAutoAverageWindow('All', now - 300 * DAY, now, now - 300 * DAY), 15 * DAY);
});

test('fixed averages use full pre-range history and agree across visible ranges', () => {
    const points = [
        { x: 0, y: 0 },
        { x: 20 * DAY, y: 20 * DAY },
        { x: 210 * DAY, y: 20 * DAY },
    ];
    const short = counterMovingAverage(points, 24 * DAY, 25 * DAY, counterAverageWindow('short'));
    const middle = counterMovingAverage(points, 54 * DAY, 55 * DAY, counterAverageWindow('middle'));
    const full = counterMovingAverage(points, 0, 210 * DAY, counterAverageWindow('long'));
    const oneDay = counterMovingAverage(points, 209 * DAY, 210 * DAY, counterAverageWindow('long'));
    assert.ok(Math.abs(short.at(-1).y - 18.75 * DAY) < 1);
    assert.ok(Math.abs(middle.at(-1).y - 17.75 * DAY) < 1);
    assert.equal(full[0].x, 200 * DAY);
    assert.ok(Math.abs(full.at(-1).y - 19.75 * DAY) < 1);
    assert.ok(Math.abs(oneDay.at(-1).y - full.at(-1).y) < 1);
    assert.ok(Math.abs(counterAverageEvaluator(points)(210 * DAY, 200 * DAY) - full.at(-1).y) < 1);
    assert.equal(counterMovingAverage(points, 0, 199 * DAY, counterAverageWindow('long')).length, 0);
    assert.equal(counterMovingAverage(points, 209 * DAY, 220 * DAY, counterAverageWindow('long')).at(-1).x, 210 * DAY);
});

test('today change resets at local midnight and handles a zero baseline', () => {
    const midnight = new Date(2026, 6, 15).getTime();
    const points = [
        { x: midnight - DAY, y: 2 * HOUR },
        { x: midnight, y: 2 * HOUR },
        { x: midnight + HOUR, y: 3 * HOUR },
    ];
    assert.deepEqual(counterDayChange(points, midnight), {
        baseline: 2 * HOUR, current: 2 * HOUR, change: 0, percent: 0,
    });
    assert.deepEqual(counterDayChange(points, midnight + HOUR), {
        baseline: 2 * HOUR, current: 3 * HOUR, change: HOUR, percent: 50,
    });
    assert.equal(counterDayChange([
        { x: midnight, y: 0 }, { x: midnight + HOUR, y: HOUR },
    ], midnight + HOUR).percent, null);
});

test('today change splits a run crossing local midnight', () => {
    const midnight = new Date(2026, 6, 15).getTime();
    const snapshot = { opening_balance_ms: 2 * HOUR, runs: [
        { direction: -1, started_at_utc_ms: midnight - HOUR,
            ended_at_utc_ms: midnight + HOUR, measured_duration_ms: 2 * HOUR },
    ] };
    const day = counterDayChange(counterRunPoints(snapshot, midnight + HOUR), midnight + HOUR);
    assert.equal(day.baseline, HOUR);
    assert.equal(day.change, -HOUR);
});
