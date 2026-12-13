import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { localizeDocument, resolveLanguage, translate } from '../../i18n/index.js';
import './todo-editor.css';

const emptyInput = () => ({ name: '', description: '', due_date: '', repeat_kind: 'none', repeat_days: [] });
window.Alpine = Alpine;
Alpine.data('todoEditor', () => ({
    input: emptyInput(), editingId: null, language: 'en', systemLocale: 'en', days: [], busy: false, error: '', requestRevision: 0, unlisten: null, unlistenSettings: null,
    t(key) { return translate(this.language, key); },
    async init() {
        const [settings, locale] = await Promise.all([
            invoke('get_settings'), invoke('get_system_locale').catch(() => navigator.language || 'en'),
        ]);
        this.systemLocale = locale;
        this.applyLanguage(settings);
        this.unlistenSettings = await listen('clock-settings-changed', ({ payload }) => this.applyLanguage(payload));
        this.unlisten = await listen('todo-editor-open', ({ payload }) => { this.requestRevision++; this.applyRequest(payload); });
        const before = this.requestRevision;
        const pending = await invoke('get_todo_editor_request');
        if (pending && this.requestRevision === before) this.applyRequest(pending);
    },
    destroy() { this.unlisten?.(); this.unlistenSettings?.(); },
    applyLanguage(settings) {
        this.language = resolveLanguage(settings.language || 'system', this.systemLocale);
        document.documentElement.lang = this.language;
        localizeDocument(this.language);
        this.days = Array.from({ length: 7 }, (_, i) => this.t(`addons.todoDay${i}`));
    },
    applyRequest(request) {
        const task = request.task;
        this.editingId = task?.id || null;
        this.input = task ? { name: task.name, description: task.description,
            due_date: task.due_date || '', repeat_kind: task.repeat_kind,
            repeat_days: [...task.repeat_days] } : emptyInput();
        this.error = '';
        this.$nextTick(() => this.$refs.name?.focus());
    },
    toggleDay(index) {
        this.input.repeat_days = this.input.repeat_days.includes(index)
            ? this.input.repeat_days.filter((day) => day !== index)
            : [...this.input.repeat_days, index].sort();
    },
    async close() { await invoke('hide_todo_editor'); },
    async save() {
        if (this.busy) return;
        this.busy = true; this.error = '';
        try {
            const input = { ...this.input, due_date: this.input.due_date || null };
            if (this.editingId) await invoke('update_todo', { id: this.editingId, input });
            else await invoke('create_todo', { input });
            await this.close();
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
}));
Alpine.start();
