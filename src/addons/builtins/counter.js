import { DEFAULT_HALO_INTENSITY_PERCENT, signedBalanceAppearance } from './signed-balance-appearance.js';

export function counterValue(session, nowMs, monotonicNowMs = performance.now()) {
    if (!session) return 0;
    const elapsed = session.running
        ? Math.max(0, session.received_at_perf_ms == null
            ? nowMs - (session.started_at_ms ?? nowMs)
            : monotonicNowMs - session.received_at_perf_ms)
        : 0;
    return session.value_ms + elapsed * (session.direction || 0);
}

export function counterDisplay(session, nowMs, intensityPercent = DEFAULT_HALO_INTENSITY_PERCENT, format = 'hms', displayValue) {
    if (displayValue === null) return { text: '—', color: null, direction: 'zero', motion: null, glowStyle: null };
    const value = displayValue === undefined ? counterValue(session, nowMs) : displayValue;
    const totalSeconds = Math.floor(Math.abs(value) / 1000);
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = String(Math.floor(totalSeconds / 60) % 60).padStart(2, '0');
    const text = format === 'dhm'
        ? `${Math.floor(hours / 24)}:${String(hours % 24).padStart(2, '0')}:${minutes}`
        : `${hours}:${minutes}:${String(totalSeconds % 60).padStart(2, '0')}`;
    return { text, ...signedBalanceAppearance(value, session?.running === true, session?.direction, intensityPercent) };
}

export const counterAddon = {
    kind: 'counter', label: 'Counter', labelKey: 'addons.counter',
    inspectorTitleKey: 'addons.counterControls',
    iconPath: 'M3 16h4l3-7 4 9 3-6h4M17 5h4v4M21 5l-5 5',
    description: 'Keep a signed time balance.', maxInstances: 1,
    viewKey: 'shared', settingsViewKey: 'counter-workbench', appearanceViewKey: 'counter-appearance',
    behaviorViewKey: 'counter-afk', behaviorTitleKey: 'addons.counterAfkCard',
    managementViewKey: 'counter-management', managementTitleKey: 'addons.counterBalances',
    // An absent format means hours and keeps untouched instances readable by older builds.
    createOptions: () => ({}),
    describe: (_addon, { t }) => ({ name: t('addons.counter'), subtitle: t('addons.counterSubtitle') }),
    display(addon, { now, settings, counterSession, counterTodayChange }) {
        return counterDisplay(counterSession, now.getTime(), settings?.counter_halo_intensity_percent,
            addon.options.format, settings?.counter_today_only ? counterTodayChange ?? null : undefined);
    },
    actions(addon) {
        return [
            { id: 'start_positive', labelKey: 'addons.countUp', roles: ['clock-menu', 'settings-button'], enabled: addon.enabled },
            { id: 'start_negative', labelKey: 'addons.countDown', roles: ['clock-menu', 'settings-button'], enabled: addon.enabled },
            { id: 'stop', labelKey: 'addons.stop', roles: ['clock-menu', 'settings-button'], enabled: addon.enabled },
            { id: 'reset', labelKey: 'addons.reset', roles: ['counter-reset'], enabled: addon.enabled },
        ];
    },
    menu: { grouped: true, sections: () => [] },
    editor: {
        setOption(addon, field, value) {
            if (field !== 'format' || !['hms', 'dhm'].includes(value)) return false;
            if (value === 'hms') delete addon.options.format;
            else addon.options.format = value;
            return true;
        },
    },
};
