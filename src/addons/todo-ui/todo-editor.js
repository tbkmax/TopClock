import Alpine from 'alpinejs';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { localizeDocument, resolveLanguage, translate } from '../../i18n/index.js';
import { createTodoStore } from '../todo-store.js';
import { availableTodoPrerequisites, connectedTodoRows } from '../todo-graph.js';
import { registerDropdown } from '../../ui/dropdown.js';
import './todo-editor.css';
import '../../ui/dropdown.css';

const emptyInput = (projectId = null) => ({ name: '', description: '', due_date: '', due_time: '',
    repeat_kind: 'none', repeat_days: [], repeat_end_date: '', project_id: projectId || '',
    priority: 'medium', status: 'no', tags: [], prerequisites: [], notify_overdue: false });
window.Alpine = Alpine;
registerDropdown(Alpine);
Alpine.data('todoEditor', () => ({
    input: emptyInput(), editingId: null, editScope: 'one', language: 'en', systemLocale: 'en', days: [],
    editorSections: { schedule: false, organize: false, workflow: false },
    busy: false, error: '', requestRevision: 0, unlisten: null, unlistenSettings: null,
    todoStore: null, archive: [],
    get projects() { return this.todoStore?.snapshot.projects || []; },
    get tags() { return (this.todoStore?.snapshot.tags || []).filter((tag) => tag.project_id === (this.input.project_id || null)); },
    get allTasks() { return [...(this.todoStore?.snapshot.tasks || []), ...this.archive]; },
    get availableDependencies() { return availableTodoPrerequisites(this.allTasks, this.editingId, this.input.project_id || null); },
    get graphRows() { return connectedTodoRows(this.allTasks, this.todoStore?.snapshot.dependencies || [], this.editingId); },
    get scheduleSummary() {
        const due = this.input.due_date || this.t('addons.todoScheduleEmpty');
        return this.input.repeat_kind === 'none' ? due : `${due} · ${this.t(`addons.todoRepeat${this.input.repeat_kind}`)}`;
    },
    get organizeSummary() {
        const priority = this.t('addons.todoPrioritySummary', { priority: this.t(`addons.todoPriority${this.input.priority}`) });
        const parts = [priority];
        if (this.input.tags.length) parts.push(this.t('addons.todoTagCount', { count: this.input.tags.length }));
        parts.push(this.t(this.input.description.trim() ? 'addons.todoDescriptionField' : 'addons.todoDescriptionEmpty'));
        return parts.join(' · ');
    },
    get workflowSummary() {
        return this.input.prerequisites.length
            ? this.t('addons.todoDependencyCount', { count: this.input.prerequisites.length })
            : this.t('addons.todoWorkflowEmpty');
    },
    toggleSection(section) { this.editorSections[section] = !this.editorSections[section]; },
    t(key, vars) { return translate(this.language, key, vars); },
    async init() {
        this.todoStore = createTodoStore({ reactive: Alpine.reactive, onChange: () => this.refreshArchive() });
        await this.todoStore.start();
        await this.refreshArchive();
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
    destroy() { this.unlisten?.(); this.unlistenSettings?.(); this.todoStore?.dispose(); },
    async refreshArchive() { try { this.archive = await this.todoStore?.archive() || []; } catch (error) { console.error(error); } },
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
            due_time: task.due_time || '', repeat_days: [...task.repeat_days], repeat_end_date: task.repeat_end_date || '',
            project_id: task.project_id || '', priority: task.priority || 'medium', status: task.status || 'no',
            tags: [...(task.tags || [])], prerequisites: (this.todoStore?.snapshot.dependencies || [])
                .filter((edge) => edge.dependent_id === task.id).map((edge) => edge.prerequisite_id),
            notify_overdue: task.notify_overdue || false } : emptyInput(request.project_id || null);
        this.editScope = task && request.edit_future ? 'future' : 'one';
        this.editorSections = { schedule: false, organize: false, workflow: false };
        this.error = '';
        this.$nextTick(() => this.$refs.name?.focus());
    },
    toggleDay(index) {
        this.input.repeat_days = this.input.repeat_days.includes(index)
            ? this.input.repeat_days.filter((day) => day !== index)
            : [...this.input.repeat_days, index].sort();
    },
    toggleTag(name) { this.input.tags = this.input.tags.includes(name) ? this.input.tags.filter((tag) => tag !== name) : [...this.input.tags, name]; },
    togglePrerequisite(id) { this.input.prerequisites = this.input.prerequisites.includes(id)
        ? this.input.prerequisites.filter((parent) => parent !== id) : [...this.input.prerequisites, id]; },
    async insertBetween(prerequisiteId, dependentId) {
        const name = window.prompt(this.t('addons.todoName'));
        if (!name) return;
        try { await this.todoStore.insertBetween(prerequisiteId, dependentId, name); }
        catch (error) { this.error = String(error); }
    },
    async close() { await invoke('hide_todo_editor'); },
    async save() {
        if (this.busy) return;
        this.busy = true; this.error = '';
        try {
            const input = { ...this.input, due_date: this.input.due_date || null,
                due_time: this.input.due_date ? this.input.due_time || null : null,
                notify_overdue: Boolean(this.input.due_date && this.input.notify_overdue),
                repeat_end_date: this.input.repeat_kind === 'none' ? null : this.input.repeat_end_date || null,
                project_id: this.input.project_id || null };
            if (this.editingId) await invoke('update_todo', { id: this.editingId, input, scope: this.editScope });
            else await invoke('create_todo', { input });
            await this.close();
        } catch (error) { this.error = String(error); }
        finally { this.busy = false; }
    },
}));
Alpine.start();
