const DAY = 86_400_000;

export const counterChartRanges = Object.freeze([
    { id: '1D', minAge: 0 },
    { id: '7D', minAge: 2 * DAY },
    { id: '1M', minAge: 7 * DAY },
    { id: '6M', minAge: 30 * DAY },
    { id: 'YTD', minAge: 0 },
    { id: '1Y', minAge: 180 * DAY },
    { id: '5Y', minAge: 365 * DAY },
    { id: 'All', minAge: 2 * DAY },
]);

export function availableCounterRanges(earliest, now) {
    const age = earliest == null ? 0 : Math.max(0, now - earliest);
    const yearStart = new Date(new Date(now).getFullYear(), 0, 1).getTime();
    return counterChartRanges.filter(({ id, minAge }) => age >= minAge
        && (id !== 'YTD' || (age >= 2 * DAY && earliest < yearStart)));
}

export function counterRangeStart(id, now, earliest) {
    const date = new Date(now);
    if (id === '1D') return now - DAY;
    if (id === '7D') return now - 7 * DAY;
    if (id === '1M' || id === '6M') {
        const day = date.getDate();
        date.setDate(1);
        date.setMonth(date.getMonth() - (id === '1M' ? 1 : 6));
        const lastDay = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
        date.setDate(Math.min(day, lastDay));
        return date.getTime();
    }
    if (id === 'YTD') return new Date(date.getFullYear(), 0, 1).getTime();
    if (id === '1Y' || id === '5Y') {
        const day = date.getDate();
        date.setDate(1);
        date.setFullYear(date.getFullYear() - (id === '1Y' ? 1 : 5));
        const lastDay = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
        date.setDate(Math.min(day, lastDay));
        return date.getTime();
    }
    return earliest ?? now - DAY;
}

const averageDays = Object.freeze({ short: 10, middle: 50, long: 200 });
const AUTO_WINDOWS = Object.freeze({ '1D': 60 * 60_000, '7D': 12 * 60 * 60_000,
    '1M': 3 * DAY, '6M': 14 * DAY, YTD: 14 * DAY,
    '1Y': 30 * DAY, '5Y': 90 * DAY });

export function counterAverageWindow(term) {
    return (averageDays[term] ?? 0) * DAY;
}

export function counterAverageAvailable(term, earliest, now) {
    if (term === 'auto') return true;
    const windowMs = counterAverageWindow(term);
    return windowMs > 0 && earliest != null && now - earliest >= windowMs;
}

export function counterAutoAverageWindow(range, from, now, firstPoint) {
    const nominal = AUTO_WINDOWS[range]
        ?? Math.max(60 * 60_000, Math.min(90 * DAY, (now - from) / 20));
    const history = Math.max(0, now - (firstPoint ?? now));
    return Math.max(60_000, Math.round(Math.min(nominal, Math.max(60_000, history / 4)) / 60_000) * 60_000);
}

function append(points, x, y) {
    const last = points.at(-1);
    if (last?.x === x) last.y = y;
    else if (!last || x > last.x) points.push({ x, y });
}

// Runs contain transitions only. No snapshots are persisted while a balance is idle.
export function counterRunPoints(snapshot, now, liveValueMs) {
    const runs = snapshot?.runs ?? [];
    let value = snapshot?.opening_balance_ms ?? 0;
    const points = [];
    if (!runs.length) append(points, now - DAY, value);
    for (const run of runs) {
        append(points, run.started_at_utc_ms, value);
        if (run.ended_at_utc_ms == null) {
            append(points, now, liveValueMs ?? value);
        } else {
            value += run.direction * (run.measured_duration_ms ?? 0);
            append(points, run.ended_at_utc_ms, value);
        }
    }
    append(points, now, runs.at(-1)?.ended_at_utc_ms == null ? (liveValueMs ?? value) : value);
    return points;
}

export function valueAtCounterTime(points, time) {
    if (!points.length) return 0;
    if (time <= points[0].x) return points[0].y;
    if (time >= points.at(-1).x) return points.at(-1).y;
    let low = 0, high = points.length - 1;
    while (high - low > 1) {
        const mid = (low + high) >>> 1;
        if (points[mid].x <= time) low = mid;
        else high = mid;
    }
    const a = points[low], b = points[high];
    return a.y + (b.y - a.y) * (time - a.x) / (b.x - a.x);
}

export function counterDayChange(points, now) {
    const start = new Date(now);
    start.setHours(0, 0, 0, 0);
    const baseline = valueAtCounterTime(points, start.getTime());
    const current = valueAtCounterTime(points, now);
    const change = current - baseline;
    return { baseline, current, change,
        percent: baseline === 0 ? (change === 0 ? 0 : null) : change / Math.abs(baseline) * 100 };
}

export function counterAverageEvaluator(points) {
    if (points.length < 2) return () => null;
    const area = [0];
    for (let i = 1; i < points.length; i++) {
        const a = points[i - 1], b = points[i];
        area.push(area.at(-1) + (a.y + b.y) * (b.x - a.x) / 2);
    }
    const integral = (time) => {
        if (time <= points[0].x) return 0;
        let low = 0, high = points.length - 1;
        while (high - low > 1) {
            const mid = (low + high) >>> 1;
            if (points[mid].x <= time) low = mid;
            else high = mid;
        }
        const a = points[low], x = Math.min(time, points[high].x);
        return area[low] + (a.y + valueAtCounterTime(points, x)) * (x - a.x) / 2;
    };
    return (time, windowMs) => {
        if (windowMs <= 0 || time < points[0].x + windowMs || time > points.at(-1).x) return null;
        return (integral(time) - integral(time - windowMs)) / windowMs;
    };
}

export function counterMovingAverage(points, from, now, windowMs, averageAt = counterAverageEvaluator(points)) {
    if (points.length < 2 || windowMs <= 0) return [];
    const last = Math.min(now, points.at(-1).x);
    const first = Math.max(from, points[0].x + windowMs);
    if (first > last) return [];
    const sampleTimes = new Set([first, last]);
    const eventStride = Math.max(1, Math.ceil(points.length / 1200));
    for (let i = 0; i < points.length; i += eventStride) {
        if (points[i].x >= first && points[i].x <= last) sampleTimes.add(points[i].x);
    }
    for (let i = 1; i < 320; i++) sampleTimes.add(first + (last - first) * i / 320);
    return [...sampleTimes].sort((a, b) => a - b)
        .map((x) => ({ x, y: averageAt(x, windowMs) }));
}
