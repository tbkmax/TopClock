export const TIMER_WHEEL_UNITS = Object.freeze([
    { id: 'hours', divisor: 3600, max: 99, labelKey: 'addons.hours' },
    { id: 'minutes', divisor: 60, max: 59, labelKey: 'addons.minutes' },
    { id: 'seconds', divisor: 1, max: 59, labelKey: 'addons.seconds' },
]);

export function timerWheelValue(seconds, unit) {
    return Math.floor(seconds / unit.divisor) % (unit.max + 1);
}

export function timerWheelNeighbor(seconds, unit, offset) {
    const range = unit.max + 1;
    return (timerWheelValue(seconds, unit) + offset % range + range) % range;
}

export function stepTimerDuration(seconds, unit, direction) {
    const current = timerWheelValue(seconds, unit);
    const next = timerWheelNeighbor(seconds, unit, direction);
    const result = seconds + (next - current) * unit.divisor;
    return result >= 1 && result <= 359_999 ? result : seconds;
}

export function setTimerDurationPart(seconds, unit, text) {
    const entered = String(text).trim();
    if (!/^\d{1,2}$/.test(entered)) return seconds;
    const value = Number(entered);
    if (value > unit.max) return seconds;
    const result = seconds + (value - timerWheelValue(seconds, unit)) * unit.divisor;
    return result >= 1 && result <= 359_999 ? result : seconds;
}
