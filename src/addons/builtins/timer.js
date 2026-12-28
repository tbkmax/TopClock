import { addPreset, removePreset, presetChoices } from './countdown-presets.js';
import { TIMER_WHEEL_UNITS, setTimerDurationPart, timerWheelNeighbor, timerWheelValue, stepTimerDuration } from './timer-wheel.js';

export function timerElapsed(session, nowMs) {
    if (!session) return 0;
    return session.elapsed_ms + (session.running ? Math.max(0, nowMs - (session.started_at_ms ?? nowMs)) : 0);
}
export function timerDurationEditable(session) {
    return !session?.running && !session?.finished && !session?.has_started
        && !(session?.elapsed_ms > 0);
}
export function timerText(addon, session, nowMs) {
    const elapsed = timerElapsed(session, nowMs);
    const remaining = addon.options.mode === 'countdown'
        ? Math.max(0, addon.options.duration_seconds * 1000 - elapsed) : elapsed;
    const totalSeconds = addon.options.mode === 'countdown'
        ? Math.ceil(remaining / 1000) : Math.floor(remaining / 1000);
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = totalSeconds % 60;
    return hours ? `${hours}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
        : `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function timerFinishedAtMs(addon, session) {
    if (addon.options.mode !== 'countdown' || !session) return null;
    if (session.finished) return session.finished_at_ms ?? null;
    if (!session.running || session.started_at_ms == null) return null;
    return session.started_at_ms + addon.options.duration_seconds * 1000 - (session.elapsed_ms ?? 0);
}
export const timerAddon = {
    kind: 'timer', label: 'Timer', labelKey: 'addons.timer',
    iconPath: 'M9 2h6M12 5v3M19 7l2-2M20 14a8 8 0 1 1-16 0 8 8 0 0 1 16 0ZM12 10v4l3 2',
    description: 'Count down or use a stopwatch.', maxInstances: 1,
    viewKey: 'shared', settingsViewKey: 'timer', appearanceViewKey: 'timer-appearance',
    preferencesViewKey: 'timer-preferences', preferencesTitleKey: 'addons.countdownPresets',
    preferencesVisible: (addon) => addon.options.mode === 'countdown',
    inspectorTitleKey: 'addons.controls',
    createOptions: () => ({ mode: 'countdown', duration_seconds: 300, show_after_start: false, hide_finished_after_30_seconds: false }),
    describe: (_addon, { t }) => ({ name: t('addons.timer'), subtitle: t('addons.timerSubtitle') }),
    display(addon, { now, session }) {
        const nowMs = now.getTime();
        const finishedAtMs = timerFinishedAtMs(addon, session);
        const finished = Boolean(session?.finished) || (finishedAtMs != null && nowMs >= finishedAtMs);
        const hideFinished = addon.options.hide_finished_after_30_seconds === true
            && finished && !session?.hold_finished_visible && finishedAtMs != null
            && nowMs >= finishedAtMs + 30_000;
        return {
            text: timerText(addon, session, nowMs),
            hidden: addon.options.show_after_start === true
                && (hideFinished || !(session?.has_started || session?.running || session?.finished || (session?.elapsed_ms ?? 0) > 0)),
            finished,
        };
    },
    actions(addon, state) {
        return [
            { id: 'toggle', labelKey: state.timerSession?.running ? 'addons.pause' : 'addons.start', roles: ['primary-click', 'settings-button', 'clock-menu'], primary: true, enabled: addon.enabled },
            { id: 'reset', labelKey: 'addons.reset', shortcutKey: 'timer_reset', roles: ['settings-button', 'clock-menu'], primary: false, enabled: addon.enabled },
        ];
    },
    menu: {
        grouped: true,
        sections(_addon, { settings, state, nowMs }) {
            const session = state.timerSession;
            const elapsed = timerElapsed(session, nowMs);
            const mode = settings.addons.find((item) => item.kind === 'timer')?.options.mode;
            return [
                { id: 'mode', labelKey: 'addons.mode', choices: ['countdown', 'stopwatch'].map((value) => ({
                    id: `mode-${value}`, value, selected: value === mode, labelKey: `addons.${value}`,
                    confirm: {
                        required: value !== mode && (session?.running || session?.has_started || elapsed > 0) && !settings.timer_reset_warning_dismissed,
                        titleKey: 'addons.timerModeResetTitle', bodyKey: 'addons.timerModeResetWarning',
                        acceptKey: 'addons.resetAndChange', allowDismiss: true,
                    },
                })) },
                ...(mode === 'countdown' ? [{ id: 'set', labelKey: 'addons.setPreset', choices: presetChoices(
                    settings.timer_countdown_presets, session, settings.timer_preset_warning_dismissed, nowMs,
                    { titleKey: 'addons.presetResetTitle', bodyKey: 'addons.timerPresetResetWarning', acceptKey: 'addons.resetAndStart' },
                    { countStarted: true },
                ) }] : []),
            ];
        },
    },
};

export const timerEditorMethods = {
    setOption(addon, field, value) {
        if (!['show_after_start', 'hide_finished_after_30_seconds'].includes(field) || typeof value !== 'boolean') return false;
        addon.options[field] = value;
        return true;
    },
    timerWheelUnits: TIMER_WHEEL_UNITS,
    timerWheelValue,
    timerWheelNeighbor,
    timerSyncNumberEdit(addon) {
        if (this.timerNumberEditUnit && (addon.kind !== 'timer'
            || addon.options.mode !== 'countdown' || !this.timerCanEditDuration())) {
            this.timerNumberEditUnit = null;
        }
    },
    timerBeginNumberEdit(addon, unit, source) {
        if (addon.options.mode !== 'countdown' || !this.timerCanEditDuration()) return;
        this.timerNumberEditUnit = unit.id;
        this.timerNumberEditValue = String(timerWheelValue(addon.options.duration_seconds, unit));
        const column = source.closest('.timer-wheel-column');
        this.$nextTick(() => {
            const input = column?.querySelector('.timer-wheel-input');
            input?.focus();
            input?.select();
        });
    },
    timerCommitNumberEdit(addon, unit, source, restoreFocus = false) {
        if (this.timerNumberEditUnit !== unit.id) return;
        const duration = setTimerDurationPart(addon.options.duration_seconds, unit, this.timerNumberEditValue);
        this.timerNumberEditUnit = null;
        this.timerNumberEditValue = '';
        if (duration !== addon.options.duration_seconds) this.timerChange('duration_seconds', duration);
        if (restoreFocus) this.$nextTick(() => source.closest('.timer-wheel-column')?.querySelector('.timer-wheel-value')?.focus());
    },
    timerCancelNumberEdit(source = null) {
        if (!this.timerNumberEditUnit) return;
        this.timerNumberEditUnit = null;
        this.timerNumberEditValue = '';
        if (source) this.$nextTick(() => source.closest('.timer-wheel-column')?.querySelector('.timer-wheel-value')?.focus());
    },
    timerCanEditDuration() { return timerDurationEditable(this.timerSession); },
    timerControlText(addon) { return timerText(addon, this.timerSession, this.todoNowMs); },
    timerControlProgress(addon) {
        if (addon.options.mode !== 'countdown') return 0;
        const duration = addon.options.duration_seconds * 1000;
        return Math.max(0, Math.min(100, 100 * (1 - timerElapsed(this.timerSession, this.todoNowMs) / duration)));
    },
    timerControlRingOffset(addon) {
        return 628.319 * (1 - this.timerControlProgress(addon) / 100);
    },
    timerWheelStep(addon, unit, direction) {
        if (addon.options.mode !== 'countdown' || this.pendingTimerChange
            || this.timerNumberEditUnit || !this.timerCanEditDuration()) return;
        const duration = stepTimerDuration(addon.options.duration_seconds, unit, direction);
        if (duration !== addon.options.duration_seconds) this.timerChange('duration_seconds', duration);
    },
    timerWheelScroll(event, addon, unit) {
        if (this.timerNumberEditUnit) {
            this.timerWheelScrollState = null;
            return;
        }
        const previous = this.timerWheelScrollState;
        const delta = previous?.unit === unit.id ? previous.delta + event.deltaY : event.deltaY;
        if (Math.abs(delta) < 40) {
            this.timerWheelScrollState = { unit: unit.id, delta };
            return;
        }
        this.timerWheelScrollState = { unit: unit.id, delta: 0 };
        this.timerWheelStep(addon, unit, delta > 0 ? 1 : -1);
    },
    timerWheelStart(event, unit) {
        if (event.button !== 0) return;
        if (event.target.closest('button, input')) return;
        (event.target.closest('.timer-wheel-value') || event.currentTarget).setPointerCapture(event.pointerId);
        this.timerWheelGesture = { pointerId: event.pointerId, y: event.clientY, unit };
    },
    timerWheelEnd(event, addon) {
        const gesture = this.timerWheelGesture;
        this.timerWheelGesture = null;
        if (!gesture || gesture.pointerId !== event.pointerId) return;
        const delta = event.clientY - gesture.y;
        if (Math.abs(delta) >= 18) {
            const steps = Math.min(8, Math.max(1, Math.round(Math.abs(delta) / 42)));
            this.timerWheelStep(addon, gesture.unit, (delta < 0 ? 1 : -1) * steps);
        } else if (event.target.closest('.timer-wheel-value')) {
            this.timerBeginNumberEdit(addon, gesture.unit, event.target);
        }
    },
    timerModeStart(event) {
        if (event.button !== 0) return;
        this.timerModeGesture = { pointerId: event.pointerId, x: event.clientX, y: event.clientY };
    },
    timerModeEnd(event, addon) {
        const gesture = this.timerModeGesture;
        this.timerModeGesture = null;
        if (!gesture || gesture.pointerId !== event.pointerId) return;
        const dx = event.clientX - gesture.x;
        const dy = event.clientY - gesture.y;
        if (Math.abs(dx) < 48 || Math.abs(dx) < Math.abs(dy) * 1.3) return;
        this.timerChange('mode', dx < 0 ? 'stopwatch' : 'countdown');
    },
    timerChange(field, value) {
        const timer = this.settings.addons.find((addon) => addon.kind === 'timer');
        if (!timer || timer.options[field] === value) return;
        if (field === 'duration_seconds') {
            if (this.timerCanEditDuration()) this.applyTimerChange(field, value);
            return;
        }
        if (field !== 'mode') return;
        if (timer.enabled) {
            const elapsed = timerElapsed(this.timerSession, Date.now());
            if ((this.timerSession?.running || this.timerSession?.has_started || elapsed > 0) && !this.settings.timer_reset_warning_dismissed) {
                this.pendingTimerChange = { field, value };
                this.suppressResetPrompt = false;
                return;
            }
            this.applyTimerMode(value, false);
            return;
        }
        this.applyTimerChange(field, value);
    },

    async applyTimerMode(mode, confirmedReset) {
        const timer = this.settings.addons.find((addon) => addon.kind === 'timer');
        if (!timer) return;
        try {
            const result = await this.addonHost.dispatchMenuChoice(timer.id, `mode-${mode}`, {
                confirmedReset, dontShowAgain: confirmedReset && this.suppressResetPrompt,
            });
            if (!result) return;
            this.error = '';
            this.pendingTimerChange = null;
        } catch (error) {
            this.error = this.t('error.timer', { error });
        }
    },

    applyTimerChange(field, value) {
        const timer = this.settings.addons.find((addon) => addon.kind === 'timer');
        if (!timer) return;
        timer.options[field] = value;
        const session = { running: false, elapsed_ms: 0, started_at_ms: null, finished: false, has_started: false };
        this.addonHost.setTimer(session);
        this.save();
    },

    confirmTimerChange() {
        if (!this.pendingTimerChange) return;
        this.applyTimerMode(this.pendingTimerChange.value, true);
    },

    cancelTimerChange() { this.pendingTimerChange = null; },

    addTimerPreset() {
        if (!addPreset(this.settings, 'timer_countdown_presets', this.presetInput)) {
            this.error = this.t('addons.invalidPreset');
            return;
        }
        this.presetInput = '';
        this.error = '';
        this.save();
    },
    removeTimerPreset(minutes) {
        removePreset(this.settings, 'timer_countdown_presets', minutes);
        this.save();
    },
    setTimerPresetWarning(enabled) {
        this.settings.timer_preset_warning_dismissed = !enabled;
        this.save();
    },
    setTimerModeWarning(enabled) {
        this.settings.timer_reset_warning_dismissed = !enabled;
        this.save();
    },

};

timerAddon.editor = timerEditorMethods;
