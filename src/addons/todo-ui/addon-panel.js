import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { displayAddon } from '../model.js';
import { createTodoStore } from '../todo-store.js';
import { floatingSurfaceWindowSize } from '../../ui/floating-surface.js';
import { localizeDocument, resolveLanguage, translate } from '../../i18n/index.js';
import '../../ui/floating-surface.css';
import '../builtins/todo.css';
import './addon-panel.css';

const canvas = document.createElement('canvas');
const textContext = canvas.getContext('2d');
window.Alpine = Alpine;

Alpine.data('addonPanel', () => ({
    settings: null, addon: null, language: 'en', systemLocale: 'en',
    todoStore: null, todoVisibleLimit: 10, selectedTodoId: null,
    isInteractionActive: false, isOpen: false, unlisten: [], lastSize: '', measureFrame: null,
    t(key, vars) { return translate(this.language, key, vars); },
    async init() {
        this.todoStore = createTodoStore({ reactive: Alpine.reactive, onChange: () => this.refresh() });
        this.unlisten = await Promise.all([
            listen('ctrl-state', ({ payload }) => {
                this.isInteractionActive = payload;
                if (!payload) this.selectedTodoId = null;
            }),
            listen('addon-panel-shown', () => {
                this.isOpen = false;
                requestAnimationFrame(() => requestAnimationFrame(() => { this.isOpen = true; }));
            }),
            listen('addon-panel-hidden', () => { this.isOpen = false; }),
            listen('clock-settings-changed', ({ payload }) => this.applySettings(payload)),
            listen('clock-settings-preview', ({ payload }) => this.applySettings(payload)),
        ]);
        this.systemLocale = await invoke('get_system_locale').catch(() => navigator.language || 'en');
        this.applySettings(await invoke('get_settings'));
        await this.todoStore.start();
        this.refresh();
        this.$nextTick(() => {
            this.resizeObserver = new ResizeObserver(() => this.scheduleMeasure());
            this.resizeObserver.observe(this.$refs.surface);
            this.scheduleMeasure();
        });
    },
    destroy() {
        this.unlisten.forEach((dispose) => dispose());
        this.todoStore?.dispose();
        this.resizeObserver?.disconnect();
        if (this.measureFrame) cancelAnimationFrame(this.measureFrame);
    },
    applySettings(settings) {
        this.settings = settings;
        this.language = resolveLanguage(settings.language || 'system', this.systemLocale);
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
        this.refresh();
    },
    refresh() {
        const configured = this.settings?.addons?.find((item) => item.kind === 'todo' && item.enabled);
        this.addon = configured ? displayAddon(configured, new Date(), this.settings, {
            todos: this.todoStore?.snapshot.tasks || [], projects: this.todoStore?.snapshot.projects || [], language: this.language,
        }) : null;
        if (this.addon) {
            const fontSize = this.settings.font_size * (this.addon.effective_size_percent ?? this.addon.size_percent) / 100;
            document.documentElement.style.setProperty('--todo-font-size', `${Math.max(12, fontSize)}px`);
            document.documentElement.style.setProperty('--todo-panel-max-width', `${Math.max(160, Math.floor(screen.availWidth * .75) - 40)}px`);
            document.documentElement.style.setProperty('--todo-panel-max-height', `${Math.max(80, screen.availHeight - 72)}px`);
        }
        this.$nextTick(() => this.scheduleMeasure());
    },
    scheduleMeasure() {
        if (!this.addon || this.measureFrame) return;
        this.measureFrame = requestAnimationFrame(() => {
            this.measureFrame = null;
            const size = floatingSurfaceWindowSize(this.$refs.surface, this.$refs.host);
            const key = `${size.width}:${size.height}`;
            if (key === this.lastSize) return;
            this.lastSize = key;
            invoke('set_addon_panel_size', size).catch((error) => {
                this.lastSize = '';
                console.error(error);
            });
        });
    },
    visibleTodoRows(addon) {
        const tasks = addon.todos || [];
        const rows = tasks.slice(0, this.todoVisibleLimit);
        const selected = tasks.findIndex((task) => task.id === this.selectedTodoId);
        if (selected >= this.todoVisibleLimit && rows.length) rows[rows.length - 1] = tasks[selected];
        return rows;
    },
    todoProject(task) { return this.todoStore?.snapshot.projects.find((project) => project.id === task.project_id); },
    todoLinked(task) { return this.todoStore?.snapshot.dependencies.some((edge) => edge.prerequisite_id === task.id || edge.dependent_id === task.id); },
    todoTimestamp(value) { return value == null ? '' : new Intl.DateTimeFormat(this.language,{ dateStyle:'medium',timeStyle:'short' }).format(new Date(value)); },
    todoNameFontSize(name, addon) {
        const base = Math.max(12, this.settings.font_size * (addon.effective_size_percent ?? addon.size_percent) / 100);
        if (!textContext) return `${base}px`;
        textContext.font = `${base}px Inter, "Segoe UI", sans-serif`;
        const width = textContext.measureText(name).width;
        const room = Math.max(100, screen.availWidth * .75 - 110);
        return `${Math.max(12, Math.min(base, Math.floor(base * room / Math.max(width, 1))))}px`;
    },
    async toggleTodo(task) {
        if (!this.isInteractionActive) return;
        try {
            if (task.completed_at_ms != null) await this.todoStore.uncomplete(task.id);
            else await this.todoStore.complete(task.id);
            this.selectedTodoId = null;
        } catch (error) { console.error(error); }
    },
    openTodoSettings() { if (this.isInteractionActive) invoke('open_settings').catch(console.error); },
    openTodoCard(id) { if (this.isInteractionActive) this.selectedTodoId = this.selectedTodoId === id ? null : id; },
    async editTodo(id) {
        if (!this.isInteractionActive) return;
        try { await this.todoStore.openEditor(id); }
        catch (error) { console.error(error); }
    },
}));

Alpine.start();
