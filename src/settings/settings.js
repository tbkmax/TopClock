import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { getVersion } from '@tauri-apps/api/app';
import { timeLayouts, timeParts } from '../clock/time-format.js';
import { colonAnimations, numberAnimations } from '../clock/clock-animations.js';
import { addonCatalog, addonName, availableTimeZones } from '../addons/model.js';
import { getAddonDefinition } from '../addons/registry.js';
import { createAddonHost } from '../addons/host.js';
import { createTodoStore } from '../addons/todo-store.js';
import { todoMethods, readSorts } from './settings-todo.js';
import { composeSettingsMethods } from './settings-composition.js';
import { counterDisplay } from '../addons/builtins/counter.js';
import { counterChart } from '../addons/builtins/counter-chart.js';
import { DEFAULT_HALO_INTENSITY_PERCENT, haloIntensityPercent } from '../addons/builtins/signed-balance-appearance.js';
import { createTimeZoneOptions, regionZonePicker } from '../addons/builtins/region-picker.js';
import { languageOptions, localizeDocument, resolveLanguage, translate } from '../i18n/index.js';
import { addonMethods } from '../addons/instance-editor.js';
import { DEFAULT_SHORTCUTS, shortcutMethods } from './settings-shortcuts.js';
import { updateMethods } from './settings-updates.js';
import { createSettingsPersistence } from './settings-persistence.js';
import { nextSettingsTab } from './settings-tabs.js';
import { createSettingsTicker, createTickerMethods } from './settings-ticker.js';
import { subscribeSettingsEvents } from './settings-events.js';
import { readAddonSessions } from './settings-recovery.js';
import { registerFitTextDirective } from './fit-text.js';
import { registerRangeControlMotion } from './range-control.js';
import { registerDropdown } from '../ui/dropdown.js';
import { isInspectorSectionOpen, readInspectorFolds, retainInspectorFolds, setInspectorSectionsOpen, toggleInspectorSection, writeInspectorFolds } from './settings-inspector.js';
import { notificationMethods } from './settings-notifications.js';
import '../ui/window-titlebar.css';
import './settings.css';
import '../ui/text-glow.css';
import '../addons/builtins/progress.css';
import '../addons/builtins/todo.css';
import '../ui/dropdown.css';
import '../addons/builtins/counter-chart.css';
import '../addons/builtins/timer-control.css';
import '../addons/builtins/progress-control.css';
import './settings-workspace.css';
import './settings-pages.css';
import './settings-notifications.css';
import './range-control.css';

const settingsWindow = getCurrentWindow();
const timeZones = availableTimeZones();
const COUNTER_AFK_DEFAULTS = Object.freeze({
    counter_afk_stop_enabled: true,
    counter_afk_idle_minutes: 60,
    counter_afk_grace_minutes: 5,
    counter_afk_continue_on_return: true,
});
let settingsTicker;
window.Alpine = Alpine;

Alpine.data('regionZonePicker', regionZonePicker);
Alpine.data('counterChart', counterChart);
registerFitTextDirective(Alpine);
registerRangeControlMotion();
registerDropdown(Alpine);
Alpine.data('settingsApp', () => composeSettingsMethods({
    tab: 'clock',
    notifications: [],
    notificationRequest: 0,
    get notificationAttentionCount() { return this.notifications.filter((item) => item.read_at_ms == null || (item.requires_ack && item.acknowledged_at_ms == null)).length; },
    notificationSettingsOpen: false,
    clearingNotifications: false,
    systemLocale: 'en',
    language: 'en',
    languageOptions,
    settings: {
        language: 'system',
        colon_animation: 'pulse',
        number_animation: 'tick',
        font_color: '#ffffff',
        outline_color: '#000000',
        outline_width: 1.5,
        font_size: 42,
        font_family: 'Segoe UI',
        twenty_four_hour: true,
        show_ampm: true,
        time_layout: 'hms',
        default_transparency_percent: 0,
        clock_background_enabled: false,
        clock_background_transparency_percent: 16,
        show_only_on_hour: false,
        show_on_half_hour: false,
        auto_check_updates: true,
        palette_enabled: false,
        shortcuts: { ...DEFAULT_SHORTCUTS },
        addons: [],
        addon_pairs: [],
        counter_halo_intensity_percent: DEFAULT_HALO_INTENSITY_PERCENT,
        counter_today_only: false,
        ...COUNTER_AFK_DEFAULTS,
        timer_reset_warning_dismissed: false,
        timer_countdown_presets: [10, 30, 60],
        timer_preset_warning_dismissed: false,
        progress_countdown_presets: [10, 30, 60],
        progress_preset_warning_dismissed: false,
        notifications: { mode: 'sound_message', sound: 'chime', force_mode: false, force_sound: false, retention_seconds: 3600, timer_snooze_minutes: 5, addons: {} },
    },
    recordingAction: null,
    recordListener: null,
    startupEnabled: false,
    isPackaged: true,
    displays: [],
    resettingPositions: false,
    appVersion: '0.0.0',
    updateStatusKey: 'updates.currentVersion',
    updateStatusVars: { version: '0.0.0' },
    isCheckingUpdate: false,
    isInstallingUpdate: false,
    updateAvailable: false,
    latestReleaseUrl: 'https://github.com/tbkmax/TopClock/releases/latest',
    latestReleaseTag: '',
    addonHost: null,
    todoStore: null,
    todoArchive: [],
    todoSeries: [],
    todoSeriesRequest: 0,
    todoSeriesBusy: null,
    todoRetention: 'never',
    todoRetentionChoice: 'never',
    todoRetentionPending: null,
    todoArchiveOpen: false,
    todoArchiveMinute: -1,
    todoArchiveRequest: 0,
    todoNowMs: Date.now(),
    selectedTodoProject: 'all',
    todoSearch: '',
    todoSorts: readSorts(),
    newTodoProjectName: '',
    todoProjectCreateOpen: false,
    newTodoProjectColor: '#faff69',
    editingTodoProjectId: null,
    todoProjectNameDraft: '',
    todoProjectColorDraft: '#faff69',
    pendingTodoProjectDelete: null,
    deleteTodoCompleted: false,
    todoTransferId: null,
    todoTransferName: '',
    todoTransferProjectId: null,
    todoMoveConnected: true,
    pendingTodoDelete: null,
    todoDeleteScope: 'one',
    newTodoTagName: '',
    todoTagManageOpen: false,
    todoTagManageQuery: '',
    todoTagCreateProjectId: '__none__',
    editingTodoTagId: null,
    todoTagNameDraft: '',
    railClockText() {
        return timeParts(new Date(this.todoNowMs), this.settings).map(({ text }) => text).join('');
    },
    get timerSession() { return this.addonHost?.snapshot.timerSession ?? null; },
    get progressTimerSessions() { return this.addonHost?.snapshot.progressTimerSessions ?? {}; },
    get counterSession() { return this.addonHost?.snapshot.counterSession ?? null; },
    get counterState() { return this.addonHost?.snapshot.counterState ?? null; },
    counterManagePending: false,
    counterEditingId: null,
    counterNameDraft: '',
    pendingCounterReset: null,
    pendingTimerChange: null,
    timerWheelGesture: null,
    timerWheelScrollState: null,
    timerNumberEditUnit: null,
    timerNumberEditValue: '',
    timerModeGesture: null,
    progressWheelGesture: null,
    progressWheelScrollState: null,
    progressNumberEditId: null,
    progressNumberEditUnit: null,
    progressNumberEditValue: '',
    suppressResetPrompt: false,
    selectedAddonId: null,
    addonPageId: null,
    catalogOpen: false,
    addonPageSection: 'main',
    inspectorFolds: readInspectorFolds(),
    isInspectorSectionOpen(id, section) {
        return isInspectorSectionOpen(this.inspectorFolds, id, section);
    },
    toggleInspectorSection(id, section) {
        this.inspectorFolds = toggleInspectorSection(this.inspectorFolds, id, section);
        writeInspectorFolds(this.inspectorFolds);
    },
    addonHasSettingsTab(kind) { return ['todo', 'timer', 'counter', 'progress'].includes(kind); },
    addonHasFlatControls(kind) { return ['timer', 'counter', 'progress'].includes(kind); },
    inspectorSections(addon) {
        if (addon.kind === 'counter') return ['behavior', 'appearance'];
        if (['timer', 'progress'].includes(addon.kind)) return [
            ...(this.addonHasPreferences(addon) ? ['preferences'] : []), 'appearance',
        ];
        if (addon.kind === 'todo') return ['options', 'preferences', 'appearance'];
        return [
            ...(this.addonHasChart(addon.kind) ? ['chart'] : []),
            ...(this.addonHasManagement(addon.kind) ? ['management'] : []),
            'options',
            ...(this.addonHasBehavior(addon.kind) ? ['behavior'] : []),
            ...(this.addonHasPreferences(addon) ? ['preferences'] : []),
            'appearance',
        ];
    },
    setAllInspectorSections(addon, open) {
        this.inspectorFolds = setInspectorSectionsOpen(
            this.inspectorFolds, addon.id, this.inspectorSections(addon), open);
        writeInspectorFolds(this.inspectorFolds);
    },
    presetInput: '',
    progressPresetInput: '',
    draggedAddonId: null,
    addonPointer: null,
    addonDragOffsetY: 0,
    addonDragOffsetX: 0,
    addonDropTarget: null,
    dragWholePair: false,
    addonCatalog,
    addonName,
    timeZones,
    timeZoneOptions: createTimeZoneOptions(timeZones),
    layouts: timeLayouts,
    colonAnimations,
    numberAnimations,
    fontFamilies: [],
    fontsLoading: true,
    fontListError: false,
    error: '',
    saveController: null,
    disposeEvents: null,

    async init() {
        settingsTicker = createSettingsTicker(settingsWindow, () => this.updateSettingsTime());
        this.systemLocale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
        this.settings = await invoke('get_settings');
        this.inspectorFolds = retainInspectorFolds(this.inspectorFolds, this.settings.addons || []);
        writeInspectorFolds(this.inspectorFolds);
        this.syncLanguage();
        this.saveController = createSettingsPersistence({
            write: (settings) => invoke('update_settings', { settings }),
            preview: (settings) => emit('clock-settings-preview', settings),
            onCommit: () => { this.error = ''; },
            recover: async (fallback) => {
                try {
                    return await invoke('get_settings');
                } catch (error) {
                    console.error('Could not reload settings after failed save:', error);
                    return fallback;
                }
            },
            onRollback: async (settings, isCurrent) => {
                const { timerSession, progressTimerSessions, counterSession } = await readAddonSessions(invoke, {
                    timerSession: this.timerSession,
                    progressTimerSessions: this.progressTimerSessions,
                    counterSession: this.counterState,
                });
                if (!isCurrent()) return;
                this.settings = settings;
                this.syncLanguage();
                this.addonHost.setTimer(timerSession);
                this.addonHost.setProgress(progressTimerSessions);
                this.addonHost.setCounter(counterSession);
            },
            onError: (error) => { this.error = this.t('error.save', { error }); },
        });
        this.saveController.setCommitted(this.settings);
        await this.initNotifications();
        this.addonHost = createAddonHost({
            reactive: Alpine.reactive,
            getSettings: () => this.settings,
            beforeAction: () => this.saveController.flush(),
        });
        await this.addonHost.start();
        this.todoStore = createTodoStore({ reactive: Alpine.reactive, onChange: () => {
            this.updateSettingsTime();
            if (this.todoArchiveOpen) this.refreshTodoArchive();
            if (this.addonPageSection === 'recurring') this.refreshTodoSeries();
        } });
        await this.todoStore.start();
        try {
            this.todoRetention = await invoke('get_todo_retention');
            this.todoRetentionChoice = this.todoRetention;
        } catch (error) { this.error = String(error); }
        this.hotkeyErrors = await invoke('get_hotkey_errors');
        this.appVersion = await getVersion().catch(() => '0.0.0');
        this.isPackaged = await invoke('is_packaged').catch((error) => {
            console.error('Could not determine package identity:', error);
            return true;
        });
        this.setUpdateStatus(this.isPackaged ? 'updates.store' : 'updates.currentVersion', { version: this.appVersion });
        await this.loadFontFamilies();
        await this.refreshStartupState();
        try {
            this.displays = await invoke('get_displays');
        } catch (error) {
            this.error = this.t('error.displays', { error });
        }
        this.disposeEvents = await subscribeSettingsEvents({
            listen, settingsWindow,
            onSettingsChanged: (settings) => {
                if (!this.saveController.hasPending()) {
                    this.settings = settings;
                    this.inspectorFolds = retainInspectorFolds(this.inspectorFolds, settings.addons || []);
                    writeInspectorFolds(this.inspectorFolds);
                    this.syncLanguage();
                    this.saveController.setCommitted(settings);
                }
            },
            onHotkeyErrorsChanged: (errors) => { this.hotkeyErrors = errors; },
            onDisplaysChanged: (displays) => { this.displays = displays; },
            onPaletteClose: () => this.close(),
            onClose: () => this.close(),
            onFocus: (focused) => {
                if (focused) this.refreshStartupState();
                this.syncSettingsTicker();
            },
            onResize: () => this.syncSettingsTicker(),
        });
        await this.syncSettingsTicker();
        if (!this.isPackaged && this.settings.auto_check_updates) {
            this.checkForUpdates(false);
        }
    },

    destroy() {
        this.disposeEvents?.();
        this.addonHost?.dispose();
        this.todoStore?.dispose();
        this.notificationDispose?.();
        this.stopRecording();
    },

    addonActions(addon, role = 'settings-button') {
        return this.addonHost?.actionsFor(addon, role) || [];
    },
    async runAddonAction(addon, action) {
        try {
            const result = await this.addonHost.dispatch(addon.id, action.id, 'settings-button');
            if (result) this.error = '';
        } catch (error) {
            const key = addon.kind === 'progress' ? 'error.progressTimer'
                : addon.kind === 'counter' ? 'error.counter' : 'error.timer';
            this.error = this.t(key, { error });
        }
    },
    counterName(profile) {
        if (!profile) return '';
        return profile.name || (profile.ordinal === 0
            ? this.t('addons.counterDefaultName')
            : this.t('addons.counterGeneratedName', { number: profile.ordinal }));
    },
    counterBalanceText(profile, addon) {
        const live = profile.running && this.counterState?.selected_id === profile.id;
        const display = counterDisplay(live ? this.counterSession : profile, live ? this.todoNowMs : 0,
            undefined, addon.options.format);
        return `${display.direction === 'negative' ? '−' : display.direction === 'positive' ? '+' : ''}${display.text}`;
    },
    counterStatus(profile) {
        return this.t(!profile.running ? 'addons.counterStopped'
            : profile.direction > 0 ? 'addons.counterRunningUp' : 'addons.counterRunningDown');
    },
    async manageCounter(operation, id = null, name = null, confirmedDelete = false) {
        if (this.counterManagePending) return false;
        this.counterManagePending = true;
        try {
            if (!await this.saveController.flush()) return false;
            await this.addonHost.manageCounter(operation, id, name, confirmedDelete);
            this.error = '';
            return true;
        } catch (error) { this.error = this.t('error.counter', { error }); }
        finally { this.counterManagePending = false; }
        return false;
    },
    startCounterRename(profile, button) {
        this.counterEditingId = profile.id;
        this.counterNameDraft = this.counterName(profile);
        this.$nextTick(() => {
            const input = button.closest('tr')?.querySelector('.counter-balance-name');
            input?.focus();
            input?.select();
        });
    },
    cancelCounterRename(source = null) {
        const row = source?.closest('tr');
        this.counterEditingId = null;
        this.counterNameDraft = '';
        if (row) this.$nextTick(() => row.querySelector('.counter-balance-name-button')?.focus());
    },
    async saveCounterRename(profile, source) {
        const name = this.counterNameDraft.trim();
        if (!name || name === this.counterName(profile)) { this.cancelCounterRename(source); return; }
        if (await this.manageCounter('rename', profile.id, name)) this.cancelCounterRename(source);
    },
    deleteCounter(profile) {
        if (!profile || profile.ordinal === 0) return;
        if (window.confirm(this.t('addons.counterDeleteConfirm', { name: this.counterName(profile) }))) {
            this.manageCounter('delete', profile.id, null, true);
        }
    },
    requestCounterReset() { this.pendingCounterReset = this.counterState?.selected_id ?? null; },
    async confirmCounterReset() {
        const counter = this.settings.addons.find((addon) => addon.kind === 'counter');
        if (!counter || !this.pendingCounterReset) { this.pendingCounterReset = null; return; }
        try {
            await this.addonHost.dispatch(counter.id, 'reset', 'counter-reset', {
                confirmedReset: true, expectedSelectedId: this.pendingCounterReset,
            });
            this.error = '';
            this.pendingCounterReset = null;
        } catch (error) { this.error = String(error); }
    },
    editAddonOption(addon, field, value) {
        if (getAddonDefinition(addon.kind)?.editor.setOption?.(addon, field, value)) this.save();
    },
    addonHasPreferences(addon) {
        const definition = getAddonDefinition(addon.kind);
        return Boolean(definition?.preferencesViewKey) && (definition.preferencesVisible?.(addon) ?? true);
    },
    addonPreferencesTitleKey(kind) { return getAddonDefinition(kind)?.preferencesTitleKey ?? 'app.settings'; },
    addonInspectorTitleKey(kind) { return getAddonDefinition(kind)?.inspectorTitleKey ?? 'app.settings'; },
    addonHasManagement(kind) { return Boolean(getAddonDefinition(kind)?.managementViewKey); },
    addonHasChart(kind) { return Boolean(getAddonDefinition(kind)?.chartViewKey); },
    addonHasBehavior(kind) { return Boolean(getAddonDefinition(kind)?.behaviorViewKey); },
    addonBehaviorTitleKey(kind) { return getAddonDefinition(kind)?.behaviorTitleKey ?? ''; },
    addonChartTitleKey(kind) { return getAddonDefinition(kind)?.chartTitleKey ?? ''; },
    addonManagementTitleKey(kind) { return getAddonDefinition(kind)?.managementTitleKey ?? ''; },
    addonIconPath(kind) { return getAddonDefinition(kind)?.iconPath ?? ''; },

    ...createTickerMethods(() => settingsTicker),
    resetCounterAfkDefaults() {
        Object.assign(this.settings, COUNTER_AFK_DEFAULTS);
        this.save();
    },
    counterHaloIntensity() { return haloIntensityPercent(this.settings.counter_halo_intensity_percent); },
    setCounterHaloIntensity(value) {
        if (!Number.isInteger(value) || value < 0 || value > 100) return;
        this.settings.counter_halo_intensity_percent = value;
        this.save();
    },

    rangeStyle(value, min, max) {
        const fraction = Math.max(0, Math.min(1, (Number(value) - min) / (max - min)));
        return {
            '--range-progress': `${fraction * 100}%`,
            '--range-bubble-position': `calc(${11 - 22 * fraction}px + ${fraction * 100}%)`,
        };
    },

    async loadFontFamilies() {
        try {
            this.fontFamilies = await invoke('get_font_families');
            if (!this.fontFamilies.includes(this.settings.font_family)) {
                this.settings.font_family = this.fontFamilies.includes('Segoe UI')
                    ? 'Segoe UI' : this.fontFamilies[0];
                this.save();
            }
        } catch (error) {
            this.fontListError = true;
            this.error = this.t('error.fonts', { error });
        } finally {
            this.fontsLoading = false;
        }
    },

    save() {
        this.syncLanguage();
        this.saveController.schedule(this.settings);
    },

    syncLanguage() {
        this.settings.notifications ??= { mode: 'sound_message', sound: 'chime', force_mode: false, force_sound: false, retention_seconds: 3600, timer_snooze_minutes: 5, addons: {} };
        this.settings.notifications.addons ??= {};
        this.settings.notifications.addons.timer ??= { mode: 'inherit', sound: 'inherit', always_read: false };
        const language = resolveLanguage(this.settings.language, this.systemLocale);
        if (this.language !== language) this.timeZoneOptions = createTimeZoneOptions(this.timeZones, language);
        this.language = language;
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
    },

    t(key, vars) { return translate(this.language, key, vars); },

    setUpdateStatus(key, vars = {}) {
        this.updateStatusKey = key;
        this.updateStatusVars = vars;
    },

    get updateStatusText() { return this.t(this.updateStatusKey, this.updateStatusVars); },

    localizedAddonName(addon) {
        return getAddonDefinition(addon.kind)?.describe(addon, {
            t: (key, vars) => this.t(key, vars), settings: this.settings,
        }).name
            || addonName(addon);
    },

    shortcutActionKey(key) {
        return { open_settings: 'openSettings', quit: 'quit', timer_toggle: 'timerToggle', timer_reset: 'timerReset' }[key];
    },

    shortcutEnableKey(key) {
        const action = this.shortcutActionKey(key);
        return `shortcuts.enable${action[0].toUpperCase()}${action.slice(1)}`;
    },

    getConflictLabel(actionKey) {
        const label = this.getConflict(actionKey);
        const keys = {
            'Open Settings': 'shortcuts.openSettings',
            'Quit TopClock': 'shortcuts.quit',
            'Timer Start / Stop': 'shortcuts.timerToggle',
            'Timer Reset': 'shortcuts.timerReset',
        };
        return label ? this.t(keys[label]) : null;
    },

    hotkeyErrors: [],

    setInteractionModifier(value) {
        if (this.settings.palette_enabled && value === this.settings.shortcuts.palette_key) {
            this.error = this.t('palette.keyConflict');
            return;
        }
        this.settings.shortcuts.interaction_modifier = value;
        this.error = '';
        this.save();
    },
    setInteractionActivationMode(value) {
        this.settings.shortcuts.interaction_activation_mode = value;
        this.save();
    },
    setPaletteKey(value) {
        if (this.settings.palette_enabled && value === this.settings.shortcuts.interaction_modifier) {
            this.error = this.t('palette.keyConflict');
            return;
        }
        this.settings.shortcuts.palette_key = value;
        if (!value) this.settings.palette_enabled = false;
        this.error = '';
        this.save();
    },
    togglePalette() {
        if (!this.settings.palette_enabled && (!this.settings.shortcuts.palette_key
            || this.settings.shortcuts.palette_key === this.settings.shortcuts.interaction_modifier)) {
            this.error = this.t('palette.keyConflict');
            this.selectTab('shortcuts');
            return;
        }
        this.settings.palette_enabled = !this.settings.palette_enabled;
        this.error = '';
        this.save();
    },

    ...addonMethods,
    ...updateMethods,
    ...shortcutMethods,
    ...notificationMethods,

    selectTab(nextTab, focus = false) {
        this.stopRecording();
        this.tab = nextTab;
        if (nextTab === 'addons') {
            this.addonPageId = null;
            this.catalogOpen = false;
        }
        if (focus) this.$nextTick(() => document.getElementById(`tab-${nextTab}`)?.focus());
    },

    openAddonPage(id) {
        if (!this.settings.addons.some((addon) => addon.id === id)) return;
        this.stopRecording();
        this.selectedAddonId = id;
        this.addonPageId = id;
        this.catalogOpen = false;
        this.addonPageSection = 'main';
        this.tab = 'addons';
    },

    onTabKeydown(event) {
        const next = nextSettingsTab(event.target.id?.replace('tab-', ''), event.key);
        if (!next) return;
        event.preventDefault();
        this.selectTab(next, true);
    },

    get timerAddonEnabled() {
        return (this.settings.addons || []).some((addon) => addon.kind === 'timer' && addon.enabled);
    },

    get hasAnyConflict() {
        return Boolean(
            this.getConflict('open_settings') ||
            this.getConflict('quit') ||
            this.getConflict('timer_toggle') ||
            this.getConflict('timer_reset')
        );
    },

    async refreshStartupState() {
        try {
            this.startupEnabled = await invoke('get_startup_enabled');
        } catch (error) {
            this.startupEnabled = false;
            this.error = this.t('error.startupRead', { error });
        }
    },

    async toggleStartup() {
        try {
            const enabled = !(await invoke('get_startup_enabled'));
            await invoke('set_startup_enabled', { enabled });
            this.error = '';
            await this.refreshStartupState();
        } catch (error) {
            this.startupEnabled = await invoke('get_startup_enabled').catch(() => false);
            this.error = this.t('error.startupUpdate', { error });
        }
    },

    async openSettingsFolder() {
        try {
            await invoke('open_settings_folder');
            this.error = '';
        } catch (error) {
            this.error = this.t('error.openFolder', { error });
        }
    },

    async replayTutorial() {
        try {
            if (!await this.saveController.flush()) return;
            await invoke('open_tutorial');
            this.error = '';
        } catch (error) { this.error = String(error); }
    },

    async resetClockPositions() {
        if (this.resettingPositions) return;
        this.resettingPositions = true;
        try {
            await invoke('reset_clock_positions');
            this.error = '';
        } catch (error) {
            this.error = this.t('error.resetPositions', { error });
        } finally {
            this.resettingPositions = false;
        }
    },

    displayLabel(display) {
        const rawName = typeof display.name === 'string' ? display.name : '';
        const devicePrefix = '\\\\.\\';
        const name = (rawName.startsWith(devicePrefix) ? rawName.slice(devicePrefix.length) : rawName).trim();
        const match = /^DISPLAY(\d+)/i.exec(name);
        return match ? this.t('general.displayNumber', { number: match[1] }) : name || this.t('general.display');
    },

    async toggleDisplay(display) {
        try {
            await invoke('set_display_enabled', { id: display.id, enabled: !display.enabled });
            this.displays = await invoke('get_displays');
            this.error = '';
        } catch (error) {
            this.error = this.t('error.displayVisibility', { error });
        }
    },

    startDrag(event) {
        if (event.button === 0 && !event.target.closest('button')) {
            settingsWindow.startDragging().catch(console.error);
        }
    },

    async close() {
        this.stopRecording();
        if (this.saveController && !await this.saveController.flush()) return;
        await invoke('hide_settings').then(() => this.syncSettingsTicker()).catch(console.error);
    },
    minimize() { return invoke('minimize_settings').then(() => this.syncSettingsTicker()).catch(console.error); },
}, todoMethods));

Alpine.start();
