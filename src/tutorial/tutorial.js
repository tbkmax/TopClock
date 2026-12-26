import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { languageOptions, localizeDocument, resolveLanguage, translate } from '../i18n/index.js';
import { tutorialText } from './copy.js';
import { guideActions, guideIconPaths } from './presentation.js';
import { settingStepCompleted, stepAlreadySatisfied, steps } from './steps.js';
import '../ui/window-titlebar.css';
import './tutorial.css';

const tutorialWindow = getCurrentWindow();
const snapshotSettings = (settings) => JSON.parse(JSON.stringify(settings));
window.Alpine = Alpine;

Alpine.data('tutorialApp', () => ({
    view: 'welcome',
    index: 0,
    steps,
    guideActions,
    guideIconPaths,
    settings: null,
    baseline: null,
    systemLocale: 'en',
    languageOptions,
    busy: false,
    error: '',
    unlisten: [],
    get step() { return this.steps[this.index]; },
    get language() { return resolveLanguage(this.settings?.language || 'system', this.systemLocale); },
    get already() { return this.view === 'step' && stepAlreadySatisfied(this.step?.id, this.settings); },
    t(key, vars) { return tutorialText(this.language, key, vars); },
    label(key) { return translate(this.language, key); },
    hintValue(value) {
        return value === 'modifier' ? this.settings?.shortcuts?.interaction_modifier || 'Ctrl'
            : this.settings?.shortcuts?.palette_key || this.label('shortcuts.none');
    },
    resetActionScroll() {
        this.$nextTick(() => { if (this.$refs.actionList) this.$refs.actionList.scrollTop = 0; });
    },
    syncLanguage() {
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
    },

    startDrag(event) {
        if (event.button === 0 && !event.target.closest('button')) {
            tutorialWindow.startDragging().catch((error) => { this.error = String(error); });
        }
    },
    async minimize() {
        try { await tutorialWindow.minimize(); }
        catch (error) { this.error = String(error); }
    },

    async init() {
        try {
            this.unlisten.push(await listen('tutorial-action', ({ payload }) => this.onAction(payload)));
            this.unlisten.push(await listen('tutorial-restart', () => this.restart()));
            this.unlisten.push(await listen('clock-settings-changed', ({ payload }) => this.onSettings(payload)));
            this.unlisten.push(await tutorialWindow.onCloseRequested((event) => {
                event.preventDefault();
                this.finish();
            }));
            this.systemLocale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
            this.settings = await invoke('get_settings');
            this.syncLanguage();
        } catch (error) { this.error = String(error); }
    },
    destroy() { for (const stop of this.unlisten.splice(0)) stop(); },
    async restart() {
        this.view = 'welcome';
        this.index = 0;
        this.error = '';
        try { this.settings = await invoke('get_settings'); this.syncLanguage(); }
        catch (error) { this.error = String(error); }
    },
    async changeLanguage(language) {
        this.busy = true;
        try {
            this.settings = await invoke('set_tutorial_language', { language });
            this.syncLanguage();
            this.error = '';
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
    async start() {
        if (this.busy) return;
        this.busy = true;
        try {
            this.settings = await invoke('get_settings');
            this.syncLanguage();
            this.baseline = snapshotSettings(this.settings);
            this.index = 0;
            this.view = 'step';
            this.error = '';
            this.resetActionScroll();
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
    async enter(index) {
        const settings = await invoke('get_settings');
        this.settings = settings;
        this.syncLanguage();
        this.baseline = snapshotSettings(settings);
        this.index = index;
        this.error = '';
        this.resetActionScroll();
    },
    async advance() {
        if (this.busy || this.view !== 'step') return;
        this.busy = true;
        try {
            if (this.index + 1 === this.steps.length) {
                this.settings = await invoke('get_settings');
                this.syncLanguage();
                this.view = 'done';
            }
            else await this.enter(this.index + 1);
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
    async back() {
        if (this.busy || this.index === 0) return;
        this.busy = true;
        try { await this.enter(this.index - 1); }
        catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
    onAction(action) {
        if (this.view === 'step' && !this.busy && this.step.event === action) void this.advance();
    },
    onSettings(settings) {
        const completed = this.view === 'step' && !this.busy && this.step.setting
            && settingStepCompleted(this.step.id, this.baseline, settings);
        this.settings = settings;
        this.syncLanguage();
        if (completed) void this.advance();
    },
    async finish() {
        if (this.busy) return;
        this.busy = true;
        try {
            await invoke('finish_tutorial');
            this.view = 'welcome';
            this.index = 0;
            this.error = '';
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
}));

Alpine.start();
