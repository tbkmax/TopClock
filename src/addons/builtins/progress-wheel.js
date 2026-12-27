// Progress owns its wheel behavior independently of the Timer add-on.
export const PROGRESS_WHEEL_UNITS = Object.freeze([
    { id: 'hours', divisor: 3600, max: 99, labelKey: 'addons.hours' },
    { id: 'minutes', divisor: 60, max: 59, labelKey: 'addons.minutes' },
    { id: 'seconds', divisor: 1, max: 59, labelKey: 'addons.seconds' },
]);

export function progressWheelValue(seconds, unit) {
    return Math.floor(seconds / unit.divisor) % (unit.max + 1);
}

export function progressWheelNeighbor(seconds, unit, offset) {
    const range = unit.max + 1;
    return (progressWheelValue(seconds, unit) + offset % range + range) % range;
}

export function stepProgressDuration(seconds, unit, direction) {
    const current = progressWheelValue(seconds, unit);
    const next = progressWheelNeighbor(seconds, unit, direction);
    const result = seconds + (next - current) * unit.divisor;
    return result >= 1 && result <= 359_999 ? result : seconds;
}

export function setProgressDurationPart(seconds, unit, text) {
    const entered = String(text).trim();
    if (!/^\d{1,2}$/.test(entered)) return seconds;
    const value = Number(entered);
    if (value > unit.max) return seconds;
    const result = seconds + (value - progressWheelValue(seconds, unit)) * unit.divisor;
    return result >= 1 && result <= 359_999 ? result : seconds;
}
