import { PROGRESS_WEEKDAYS, localDateValue, nextLocalDateValue, progressDisplay, timeMinutes, validDateValue } from './progress-display.js';
import { weekdayText } from '../../i18n/index.js';
import { addPreset, removePreset, presetChoices } from './countdown-presets.js';

import { PROGRESS_WHEEL_UNITS, progressWheelValue, progressWheelNeighbor, stepProgressDuration, setProgressDurationPart } from './progress-wheel.js';

export const progressAddon = {
    kind: 'progress', label: 'Progress', labelKey: 'addons.progress',
    iconPath: 'M4 5v14M4 19h17M8 15l4-5 3 3 5-7',
    description: 'Track a date, daily time ranges, or a countdown.', maxInstances: 16,
    viewKey: 'shared', settingsViewKey: 'progress', appearanceViewKey: 'progress-appearance',
    preferencesViewKey: 'progress-preferences', preferencesTitleKey: 'addons.countdownPresets',
    preferencesVisible(addon) { return addon.options.mode === 'countdown'; },
    createOptions({ now = new Date() } = {}) {
        return {
            mode: 'date', start_date: localDateValue(now), end_date: nextLocalDateValue(now),
            ranges: [{ start: '09:00', end: '17:00' }], auto_hide: false,
            show_percentage: false, bar_length_percent: 85, bar_thickness_percent: 100,
            countdown_seconds: 300,
        };
    },
    describe(addon, { t, settings }) {
        const options = addon.options;
        let subtitle;
        if (options.mode === 'date') subtitle = `${options.start_date} → ${options.end_date}`;
        else if (options.mode === 'countdown') subtitle = t('addons.progressCountdownDurationSubtitle', {
            duration: progressCountdownText(options.countdown_seconds ?? 300, null, 0),
        });
        else subtitle = t('addons.progressRangeCount', { count: options.ranges.length });
        const count = settings?.addons?.filter((item) => item.kind === 'progress')
            .findIndex((item) => item.id === addon.id) + 1;
        return { name: count > 0 ? t('addons.progressInstance', { count }) : t('addons.progress'), subtitle };
    },
    display(addon, { now, progressSessions }) {
        const progress = progressDisplay(addon.options, now, progressSessions[addon.id]);
        return { progress, hidden: progress.hidden };
    },
    actions(addon, state) {
        if (addon.options.mode !== 'countdown') return [];
        const session = state.progressTimerSessions?.[addon.id];
        return [
            { id: 'toggle', labelKey: session?.running ? 'addons.pause' : 'addons.start', roles: ['primary-click', 'settings-button', 'clock-menu'], primary: true, enabled: addon.enabled },
            { id: 'reset', labelKey: 'addons.reset', roles: ['settings-button', 'clock-menu'], primary: false, enabled: addon.enabled },
        ];
    },
    menu: {
        grouped: true,
        choices(addon, { settings, state, nowMs }) {
            const session = state.progressTimerSessions?.[addon.id];
            return presetChoices(settings.progress_countdown_presets, session,
                settings.progress_preset_warning_dismissed, nowMs, {
                    titleKey: 'addons.presetResetTitle',
                    bodyKey: 'addons.presetResetWarning', acceptKey: 'addons.resetAndStart',
                });
        },
    },
};

const MAX_PROGRESS_RANGES = 8;
function timeValue(minutes) {
    return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;
}

function validRanges(ranges) {
    return ranges.length >= 1 && ranges.length <= MAX_PROGRESS_RANGES && ranges.every((range, index) => {
        const start = timeMinutes(range.start);
        const end = timeMinutes(range.end);
        if (start === null || end === null || start >= end || (index && start < timeMinutes(ranges[index - 1].start))) return false;
        return ranges.slice(0, index).every((previous) => {
            if (start >= timeMinutes(previous.end)) return true;
            return PROGRESS_WEEKDAYS.every((day) => !rangeRunsOnDay(range, day) || !rangeRunsOnDay(previous, day));
        });
    });
}

function rangeRunsOnDay(range, day) {
    return !range.days?.length || range.days.includes(day);
}

function validRangeName(value) {
    const name = String(value).trim();
    return name.length > 0 && [...name].length <= 40 && !/\p{Cc}/u.test(name);
}

export function progressCountdownEditable(session) {
    return !session?.running && !session?.finished && !session?.has_started
        && !(session?.elapsed_ms > 0);
}

export function progressCountdownElapsed(session, nowMs) {
    return (session?.elapsed_ms ?? 0) + (session?.running
        ? Math.max(0, nowMs - (session.started_at_ms ?? nowMs)) : 0);
}

export function progressCountdownText(seconds, session, nowMs) {
    const remaining = Math.max(0, seconds * 1000 - progressCountdownElapsed(session, nowMs));
    const total = Math.ceil(remaining / 1000);
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const rest = total % 60;
    return hours ? `${hours}:${String(minutes).padStart(2, '0')}:${String(rest).padStart(2, '0')}`
        : `${minutes}:${String(rest).padStart(2, '0')}`;
}

function availableProgressRange(ranges) {
    // Prefer a daytime hour, then an earlier hour, on each day where it is free.
    const starts = [...Array.from({ length: 15 }, (_, hour) => (hour + 9) * 60),
        ...Array.from({ length: 9 }, (_, hour) => hour * 60)];
    for (const start of starts) {
        const end = start + 60;
        if (end > 1439) continue;
        const days = PROGRESS_WEEKDAYS.filter((day) => ranges.every((range) =>
            !rangeRunsOnDay(range, day) || end <= timeMinutes(range.start) || start >= timeMinutes(range.end)));
        if (days.length) {
            return { start: timeValue(start), end: timeValue(end), ...(days.length === 7 ? {} : { days }) };
        }
    }
    return null;
}

export const progressEditorMethods = {
    progressWheelUnits: PROGRESS_WHEEL_UNITS,
    progressWheelValue,
    progressWheelNeighbor,
    progressCountdownSession(addon) { return this.progressTimerSessions[addon.id]; },
    progressCountdownCanEdit(addon) { return progressCountdownEditable(this.progressCountdownSession(addon)); },
    progressCountdownControlText(addon) {
        return progressCountdownText(addon.options.countdown_seconds ?? 300,
            this.progressCountdownSession(addon), this.todoNowMs);
    },
    progressCountdownRingOffset(addon) {
        const duration = (addon.options.countdown_seconds ?? 300) * 1000;
        const remaining = Math.max(0, Math.min(1,
            1 - progressCountdownElapsed(this.progressCountdownSession(addon), this.todoNowMs) / duration));
        return 628.319 * (1 - remaining);
    },
    progressSyncNumberEdit(addon) {
        if (this.progressNumberEditUnit && (this.progressNumberEditId !== addon.id
            || addon.options.mode !== 'countdown' || !this.progressCountdownCanEdit(addon))) {
            this.progressNumberEditUnit = null;
        }
    },
    progressBeginNumberEdit(addon, unit, source) {
        if (!this.progressCountdownCanEdit(addon)) return;
        this.progressNumberEditId = addon.id;
        this.progressNumberEditUnit = unit.id;
        this.progressNumberEditValue = String(progressWheelValue(addon.options.countdown_seconds, unit));
        const column = source.closest('.progress-countdown-wheel-column');
        this.$nextTick(() => {
            const input = column?.querySelector('.progress-countdown-wheel-input');
            input?.focus();
            input?.select();
        });
    },
    progressCommitNumberEdit(addon, unit, source, restoreFocus = false) {
        if (this.progressNumberEditId !== addon.id || this.progressNumberEditUnit !== unit.id) return;
        const seconds = setProgressDurationPart(addon.options.countdown_seconds, unit, this.progressNumberEditValue);
        this.progressNumberEditUnit = null;
        this.progressNumberEditValue = '';
        if (seconds !== addon.options.countdown_seconds) this.updateProgressCountdownSeconds(addon.id, seconds);
        if (restoreFocus) this.$nextTick(() => source.closest('.progress-countdown-wheel-column')?.querySelector('.progress-countdown-wheel-value')?.focus());
    },
    progressCancelNumberEdit(source = null) {
        if (!this.progressNumberEditUnit) return;
        this.progressNumberEditUnit = null;
        this.progressNumberEditValue = '';
        if (source) this.$nextTick(() => source.closest('.progress-countdown-wheel-column')?.querySelector('.progress-countdown-wheel-value')?.focus());
    },
    progressWheelStep(addon, unit, direction) {
        if (this.progressNumberEditUnit || !this.progressCountdownCanEdit(addon)) return;
        const seconds = stepProgressDuration(addon.options.countdown_seconds, unit, direction);
        if (seconds !== addon.options.countdown_seconds) this.updateProgressCountdownSeconds(addon.id, seconds);
    },
    progressWheelScroll(event, addon, unit) {
        if (this.progressNumberEditUnit) {
            this.progressWheelScrollState = null;
            return;
        }
        const previous = this.progressWheelScrollState;
        const delta = previous?.unit === unit.id ? previous.delta + event.deltaY : event.deltaY;
        if (Math.abs(delta) < 40) {
            this.progressWheelScrollState = { unit: unit.id, delta };
            return;
        }
        this.progressWheelScrollState = { unit: unit.id, delta: 0 };
        this.progressWheelStep(addon, unit, delta > 0 ? 1 : -1);
    },
    progressWheelStart(event, unit) {
        if (event.button !== 0 || event.target.closest('button, input')) return;
        (event.target.closest('.progress-countdown-wheel-value') || event.currentTarget).setPointerCapture(event.pointerId);
        this.progressWheelGesture = { pointerId: event.pointerId, y: event.clientY, unit };
    },
    progressWheelEnd(event, addon) {
        const gesture = this.progressWheelGesture;
        this.progressWheelGesture = null;
        if (!gesture || gesture.pointerId !== event.pointerId) return;
        const delta = event.clientY - gesture.y;
        if (Math.abs(delta) >= 18) {
            const steps = Math.min(8, Math.max(1, Math.round(Math.abs(delta) / 42)));
            this.progressWheelStep(addon, gesture.unit, (delta < 0 ? 1 : -1) * steps);
        } else if (event.target.closest('.progress-countdown-wheel-value')) {
            this.progressBeginNumberEdit(addon, gesture.unit, event.target);
        }
    },
    progressRangeName(range, index) {
        return range.name || this.t('addons.progressRangeDefaultName', { number: index + 1 });
    },
    renameProgressRange(id, index, value) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        const range = addon?.options.ranges[index];
        if (!range) return false;
        const name = String(value).trim();
        if (!name) return true;
        if (!validRangeName(name)) {
            this.error = this.t('addons.invalidProgressRangeName');
            return false;
        }
        if (range.name === name || (!range.name && name === this.progressRangeName(range, index))) return true;
        range.name = name;
        this.error = '';
        this.save();
        return true;
    },
    progressFocusRangeNameInput(source) {
        const cell = source.closest('th');
        this.$nextTick(() => {
            const input = cell?.querySelector('.progress-range-name-input');
            input?.focus();
            input?.select();
        });
    },
    progressFocusRangeNameButton(source) {
        const cell = source.closest('th');
        this.$nextTick(() => cell?.querySelector('.progress-range-name-button')?.focus());
    },
    progressControlPercent(addon) {
        const progress = progressDisplay(
            addon.options,
            new Date(this.todoNowMs),
            this.progressTimerSessions[addon.id],
        );
        return progress.rows[0]?.percentText ?? '0%';
    },
    addProgressPreset() {
        if (!addPreset(this.settings, 'progress_countdown_presets', this.progressPresetInput)) {
            this.error = this.t('addons.invalidPreset');
            return;
        }
        this.progressPresetInput = '';
        this.error = '';
        this.save();
    },
    removeProgressPreset(minutes) {
        removePreset(this.settings, 'progress_countdown_presets', minutes);
        this.save();
    },
    setProgressPresetWarning(enabled) {
        this.settings.progress_preset_warning_dismissed = !enabled;
        this.save();
    },
    progressWeekdays() { return [...PROGRESS_WEEKDAYS.slice(1), PROGRESS_WEEKDAYS[0]]; },
    progressWeekdayLabel(day) {
        return weekdayText(new Date(2023, 0, 1 + PROGRESS_WEEKDAYS.indexOf(day)), this.language);
    },
    progressWeekdaySelected(range, day) { return rangeRunsOnDay(range, day); },
    setProgressWeekday(id, index, day) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        const range = addon?.options.ranges[index];
        if (!range || (day !== null && !PROGRESS_WEEKDAYS.includes(day))) return;
        const next = { ...range };
        if (day === null) {
            delete next.days;
        } else {
            const selected = new Set(range.days?.length ? range.days : PROGRESS_WEEKDAYS);
            if (selected.has(day)) selected.delete(day);
            else selected.add(day);
            if (!selected.size) return;
            if (selected.size === 7) delete next.days;
            else next.days = PROGRESS_WEEKDAYS.filter((value) => selected.has(value));
        }
        const ranges = addon.options.ranges.map((item, current) => current === index ? next : item);
        if (!validRanges(ranges)) {
            this.error = this.t('addons.invalidProgressRange');
            return;
        }
        addon.options.ranges = ranges;
        this.error = '';
        this.save();
    },
    progressCountdownDurationLocked(id) {
        return !progressCountdownEditable(this.progressTimerSessions[id]);
    },

    setProgressMode(id, mode) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || !['date', 'time', 'countdown'].includes(mode)) return;
        if (mode === 'countdown' && !addon.options.countdown_seconds) addon.options.countdown_seconds = 300;
        addon.options.mode = mode;
        this.save();
    },

    updateProgressCountdownSeconds(id, seconds) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || this.progressCountdownDurationLocked(id)
            || !Number.isInteger(seconds) || seconds < 1 || seconds > 359_999) return;
        if (addon.options.countdown_seconds === seconds) return;
        addon.options.countdown_seconds = seconds;
        const nextSessions = {
            ...this.progressTimerSessions,
            [id]: { running: false, elapsed_ms: 0, started_at_ms: null, finished: false, has_started: false },
        };
        this.addonHost.setProgress(nextSessions);
        this.save();
    },

    updateProgressAppearance(id, field, value) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon) return;
        const valid = field === 'show_percentage' ? typeof value === 'boolean'
            : field === 'bar_length_percent' ? Number.isInteger(value) && value >= 50 && value <= 150
                : field === 'bar_thickness_percent' && Number.isInteger(value) && value >= 50 && value <= 200;
        if (!valid) return;
        addon.options[field] = value;
        this.save();
    },

    updateProgressDate(id, field, value) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || !['start_date', 'end_date'].includes(field) || !validDateValue(value)) {
            this.error = this.t('addons.invalidProgressDate');
            return;
        }
        if (field === 'end_date' && value <= addon.options.start_date) {
            this.error = this.t('addons.invalidProgressDate');
            return;
        }
        addon.options[field] = value;
        if (field === 'start_date' && addon.options.end_date <= value) {
            const [year, month, day] = value.split('-').map(Number);
            addon.options.end_date = nextLocalDateValue(new Date(year, month - 1, day));
        }
        this.error = '';
        this.save();
    },

    canAddProgressRange(addon) {
        const ranges = addon.options.ranges;
        return ranges.length < MAX_PROGRESS_RANGES && availableProgressRange(ranges) !== null;
    },

    addProgressRange(id) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || !this.canAddProgressRange(addon)) return;
        const range = availableProgressRange(addon.options.ranges);
        addon.options.ranges.push(range);
        addon.options.ranges.sort((a, b) => timeMinutes(a.start) - timeMinutes(b.start));
        this.save();
        return addon.options.ranges.indexOf(range);
    },

    removeProgressRange(id, index) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || addon.options.ranges.length <= 1) return;
        addon.options.ranges.splice(index, 1);
        this.save();
    },

    updateProgressRangeTimes(id, index, start, end) {
        const addon = this.settings.addons.find((item) => item.id === id && item.kind === 'progress');
        if (!addon || !addon.options.ranges[index]) return null;
        const ranges = addon.options.ranges.map((range) => ({ ...range }));
        const edited = ranges[index];
        edited.start = start;
        edited.end = end;
        ranges.sort((a, b) => timeMinutes(a.start) - timeMinutes(b.start));
        if (!validRanges(ranges)) {
            this.error = this.t('addons.invalidProgressRange');
            return null;
        }
        addon.options.ranges = ranges;
        this.error = '';
        this.save();
        return ranges.indexOf(edited);
    },
};

progressAddon.editor = {
    ...progressEditorMethods,
    setOption(addon, field, value) {
        if (field !== 'auto_hide' || typeof value !== 'boolean') return false;
        addon.options.auto_hide = value;
        return true;
    },
};
