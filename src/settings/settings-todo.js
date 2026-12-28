import { DEFAULT_TODO_SORT, queryTodos } from '../addons/todo-query.js';
import { invoke } from '@tauri-apps/api/core';

const sortKey = (id) => id == null ? 'none' : id;
const readSorts = () => { try { return JSON.parse(localStorage.getItem('topclock-todo-sorts') || '{}'); } catch { return {}; } };
const tagTerm = (name) => /\s/.test(name) ? `#"${name.replaceAll('"', '\\"')}"` : `#${name}`;
let transferTrigger = null;
let projectCreateTrigger = null;
let projectEditTrigger = null;
let tagManageTrigger = null;
let todoDeleteTrigger = null;

export const todoMethods = {
    async refreshTodoSeries() {
        const request = ++this.todoSeriesRequest;
        try {
            const rows = await invoke('get_todo_series');
            if (request === this.todoSeriesRequest) this.todoSeries = rows;
        } catch (error) { this.error = String(error); }
    },
    openTodoRecurring() {
        this.addonPageSection = 'recurring';
        this.refreshTodoSeries();
    },
    async manageTodoSeries(series, action) {
        if (action === 'remove' && !window.confirm(this.t('addons.todoSeriesRemoveConfirm', { name: series.name }))) return;
        this.todoSeriesBusy = series.id;
        try {
            const rows = await invoke('manage_todo_series', { id: series.id, action });
            this.todoSeriesRequest++;
            this.todoSeries = rows;
        } catch (error) { this.error = String(error); }
        finally { this.todoSeriesBusy = null; }
    },
    async editTodoSeries(series) {
        if (!series.edit_task_id) return;
        try { await this.todoStore.openEditor(series.edit_task_id, null, true); }
        catch (error) { this.error = String(error); }
    },
    async proposeTodoRetention(value) {
        this.todoRetentionChoice = value;
        try {
            const count = await invoke('preview_todo_retention', { retention: value });
            if (count > 0 && value !== this.todoRetention) {
                this.todoRetentionPending = { value, count };
                this.$nextTick(() => this.$refs.todoRetentionCancel?.focus());
            } else await this.saveTodoRetention(value, false);
        } catch (error) { this.error = String(error); this.todoRetentionChoice = this.todoRetention; }
    },
    cancelTodoRetention() {
        this.todoRetentionPending = null;
        this.todoRetentionChoice = this.todoRetention;
    },
    async saveTodoRetention(value, confirmed) {
        try {
            this.todoRetention = await invoke('set_todo_retention', { retention: value, confirmed });
            this.todoRetentionChoice = this.todoRetention;
            this.todoRetentionPending = null;
            if (this.todoArchiveOpen) await this.refreshTodoArchive();
        } catch (error) { this.error = String(error); this.todoRetentionChoice = this.todoRetention; }
    },
    get todoProjects() { return this.todoStore?.snapshot.projects || []; },
    get todoTags() { return this.todoStore?.snapshot.tags || []; },
    get todoDependencies() { return this.todoStore?.snapshot.dependencies || []; },
    get todoSearchActive() { return Boolean(this.todoSearch.trim()); },
    get todoTagSuggestions() {
        const match = /(?:^|\s)#(?:"([^"]*)|([^\s#]*))$/.exec(this.todoSearch);
        if (!match) return [];
        const needle = (match[1] ?? match[2] ?? '').toLocaleLowerCase();
        const seen = new Set();
        return this.todoTags.filter((tag) => {
            const key = tag.name.toLocaleLowerCase();
            if (seen.has(key) || !key.includes(needle)) return false;
            seen.add(key);
            return true;
        }).slice(0, 6);
    },
    addTodoTagToSearch(name) {
        this.todoSearch = `${this.todoSearch.slice(0, this.todoSearch.lastIndexOf('#'))}${tagTerm(name)} `;
        this.onTodoSearchChange();
        this.$nextTick(() => this.$refs.todoSearchInput?.focus());
    },
    searchTodoTag(name) {
        this.todoSearch = tagTerm(name);
        this.onTodoSearchChange();
        this.$nextTick(() => this.$refs.todoSearchInput?.focus());
    },
    onTodoSearchChange() {
        if (!this.todoSearchActive || this.todoArchiveOpen) return;
        this.todoArchiveOpen = true;
        this.refreshTodoArchive();
    },
    get todoSort() { const sort = this.todoSorts[sortKey(this.selectedTodoProject)]; return ['created', 'due', 'priority', 'project'].includes(sort) ? sort : DEFAULT_TODO_SORT; },
    setTodoSort(sort) {
        this.todoSorts = { ...this.todoSorts, [sortKey(this.selectedTodoProject)]: sort };
        try { localStorage.setItem('topclock-todo-sorts', JSON.stringify(this.todoSorts)); } catch { /* Current session still works. */ }
    },
    get todoTasks() {
        const tasks = (this.todoStore?.snapshot.tasks || []).filter((task) =>
            task.completed_at_ms == null || this.todoNowMs - task.completed_at_ms < 180_000);
        return queryTodos(tasks, this.todoProjects, { projectId: this.todoSearchActive ? 'all' : this.selectedTodoProject, search: this.todoSearch,
            sort: this.todoSort, now: new Date(this.todoNowMs) });
    },
    get todoArchiveRows() {
        const olderCompletions = this.todoArchive.filter((task) => task.completed_at_ms != null && this.todoNowMs - task.completed_at_ms >= 180_000);
        return queryTodos(olderCompletions, this.todoProjects, { projectId: this.todoSearchActive ? 'all' : this.selectedTodoProject,
            search: this.todoSearch, sort: this.todoSort, now: new Date(this.todoNowMs) });
    },
    todoProjectName(id) { return this.todoProjects.find((project) => project.id === id)?.name || this.t('addons.todoNoProject'); },
    todoProjectColor(id) { return this.todoProjects.find((project) => project.id === id)?.color || '#96999e'; },
    todoHasDependencies(id) { return this.todoDependencies.some((edge) => edge.prerequisite_id === id || edge.dependent_id === id); },
    todoDateTime(task) { return task.due_date ? `${task.due_date}${task.due_time ? ` ${task.due_time}` : ''}` : this.t('addons.todoNoDue'); },
    todoTimestamp(value) { return value == null ? '' : new Intl.DateTimeFormat(this.language, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value)); },
    async openTodoEditor(id = null) {
        try { await this.todoStore.openEditor(id, id ? null : this.selectedTodoProject === 'all' ? null : this.selectedTodoProject); }
        catch (error) { this.error = String(error); }
    },
    async toggleTodo(task) {
        try {
            if (task.completed_at_ms != null) await this.todoStore.uncomplete(task.id);
            else await this.todoStore.complete(task.id);
            this.todoNowMs = Date.now();
            if (this.todoArchiveOpen) await this.refreshTodoArchive();
        } catch (error) { this.error = String(error); }
    },
    beginTodoDelete(task, event) {
        todoDeleteTrigger = event?.currentTarget || null;
        this.pendingTodoDelete = task;
        this.todoDeleteScope = 'one';
        this.$nextTick(() => this.$refs.todoDeleteCancel?.focus());
    },
    cancelTodoDelete() {
        this.pendingTodoDelete = null;
        this.$nextTick(() => (todoDeleteTrigger?.isConnected ? todoDeleteTrigger : this.$refs.todoSearchInput)?.focus());
    },
    async deleteTodo() {
        const task = this.pendingTodoDelete;
        if (!task) return;
        const row = todoDeleteTrigger?.closest('.todo-settings-task');
        const nextFocus = row?.nextElementSibling?.querySelector('.todo-delete')
            || row?.previousElementSibling?.querySelector('.todo-delete');
        try {
            await this.todoStore.delete(task.id, this.todoDeleteScope);
            this.pendingTodoDelete = null;
            if (this.todoArchiveOpen) await this.refreshTodoArchive();
            this.$nextTick(() => (nextFocus?.isConnected ? nextFocus : this.$refs.todoSearchInput)?.focus());
        } catch (error) { this.error = String(error); }
    },
    async refreshTodoArchive() {
        const request = ++this.todoArchiveRequest;
        try {
            const tasks = await this.todoStore.archive();
            if (request === this.todoArchiveRequest) this.todoArchive = tasks;
        } catch (error) { this.error = String(error); }
    },
    async toggleTodoArchive() {
        this.todoArchiveOpen = !this.todoArchiveOpen;
        if (!this.todoArchiveOpen) return;
        this.todoArchiveMinute = Math.floor(Date.now() / 60_000);
        await this.refreshTodoArchive();
    },
    async createTodoProject() {
        try {
            const next = await this.todoStore.createProject(this.newTodoProjectName, this.newTodoProjectColor);
            const created = next.projects.at(-1);
            this.selectedTodoProject = created?.id || 'all';
            this.newTodoProjectName = '';
            this.closeTodoProjectCreate();
        } catch (error) { this.error = String(error); }
    },
    openTodoProjectCreate(event) {
        projectCreateTrigger = event?.currentTarget || null;
        this.todoProjectCreateOpen = true;
        this.$nextTick(() => this.$refs.todoProjectCreateName?.focus());
    },
    closeTodoProjectCreate() {
        this.todoProjectCreateOpen = false;
        this.newTodoProjectName = '';
        this.$nextTick(() => projectCreateTrigger?.isConnected && projectCreateTrigger.focus());
    },
    selectTodoProject(project, event) {
        if (this.selectedTodoProject === project.id) this.beginTodoProjectEdit(project, event);
        else this.selectedTodoProject = project.id;
    },
    beginTodoProjectEdit(project, event) {
        if (!project) return;
        projectEditTrigger = event?.currentTarget || null;
        this.editingTodoProjectId = project.id;
        this.todoProjectNameDraft = project.name;
        this.todoProjectColorDraft = project.color;
        this.$nextTick(() => this.$refs.todoProjectEditName?.focus());
    },
    closeTodoProjectEdit(restoreFocus = true) {
        this.editingTodoProjectId = null;
        if (restoreFocus) this.$nextTick(() => (projectEditTrigger?.isConnected ? projectEditTrigger : this.$refs.todoAllTab)?.focus());
    },
    async saveTodoProject() {
        try { await this.todoStore.updateProject(this.editingTodoProjectId, this.todoProjectNameDraft, this.todoProjectColorDraft); this.closeTodoProjectEdit(); }
        catch (error) { this.error = String(error); }
    },
    beginTodoProjectDelete() {
        this.pendingTodoProjectDelete = this.editingTodoProjectId;
        this.deleteTodoCompleted = false;
        this.closeTodoProjectEdit(false);
        this.$nextTick(() => this.$refs.todoProjectDeleteCancel?.focus());
    },
    cancelTodoProjectDelete() {
        this.pendingTodoProjectDelete = null;
        this.$nextTick(() => (projectEditTrigger?.isConnected ? projectEditTrigger : this.$refs.todoAllTab)?.focus());
    },
    async deleteTodoProject() {
        try {
            const id = this.pendingTodoProjectDelete;
            await this.todoStore.deleteProject(id, this.deleteTodoCompleted);
            if (this.selectedTodoProject === id) this.selectedTodoProject = 'all';
            this.pendingTodoProjectDelete = null;
            await this.refreshTodoArchive();
            this.$nextTick(() => this.$refs.todoAllTab?.focus());
        } catch (error) { this.error = String(error); }
    },
    beginTodoTransfer(task, event) {
        transferTrigger = event?.currentTarget || null;
        this.todoTransferId = task.id;
        this.todoTransferName = task.name;
        this.todoTransferProjectId = task.project_id || '__none__';
        this.todoMoveConnected = true;
        this.$nextTick(() => this.$refs.todoTransferTarget?.dropdownTrigger?.focus());
    },
    closeTodoTransfer() {
        this.todoTransferId = null;
        this.$nextTick(() => (transferTrigger?.isConnected ? transferTrigger : this.$refs.todoSearchInput)?.focus());
    },
    trapTodoDialogFocus(event) {
        const controls = [...event.currentTarget.querySelectorAll('button, input, select')]
            .filter((element) => !element.disabled && !element.classList.contains('dropdown-native') && element.getClientRects().length);
        if (!controls.length) return;
        const first = controls[0], last = controls[controls.length - 1];
        if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
        else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    },
    async transferTodo() {
        try {
            await this.todoStore.move(this.todoTransferId, this.todoTransferProjectId === '__none__' ? null : this.todoTransferProjectId, this.todoMoveConnected);
            this.closeTodoTransfer();
            await this.refreshTodoArchive();
        } catch (error) { this.error = String(error); }
    },
    get managedTodoTags() {
        const needle = this.todoTagManageQuery.trim().toLocaleLowerCase();
        return this.todoTags.filter((tag) => (this.selectedTodoProject === 'all' || tag.project_id === this.selectedTodoProject)
            && (!needle || tag.name.toLocaleLowerCase().includes(needle) || this.todoProjectName(tag.project_id).toLocaleLowerCase().includes(needle)));
    },
    openTodoTagManage(event) {
        tagManageTrigger = event?.currentTarget || null;
        this.todoTagManageQuery = '';
        this.todoTagCreateProjectId = this.selectedTodoProject === 'all' ? '__none__' : this.selectedTodoProject;
        this.todoTagManageOpen = true;
        this.$nextTick(() => this.$refs.todoTagManageSearch?.focus());
    },
    closeTodoTagManage(restoreFocus = true) {
        this.todoTagManageOpen = false;
        this.editingTodoTagId = null;
        this.newTodoTagName = '';
        this.todoTagNameDraft = '';
        if (restoreFocus) this.$nextTick(() => tagManageTrigger?.isConnected && tagManageTrigger.focus());
    },
    searchManagedTodoTag(name) {
        this.closeTodoTagManage(false);
        this.searchTodoTag(name);
    },
    async createTodoTag() {
        try {
            await this.todoStore.createTag(this.todoTagCreateProjectId === '__none__' ? null : this.todoTagCreateProjectId, this.newTodoTagName);
            this.newTodoTagName = '';
            this.$nextTick(() => this.$refs.todoTagCreateName?.focus());
        } catch (error) { this.error = String(error); }
    },
    beginTodoTagRename(tag) {
        this.editingTodoTagId = tag.id;
        this.todoTagNameDraft = tag.name;
        this.$nextTick(() => [...(this.$refs.todoTagDialog?.querySelectorAll('[data-todo-tag-edit]') || [])]
            .find((input) => input.dataset.todoTagEdit === tag.id)?.focus());
    },
    async saveTodoTagRename() {
        try { await this.todoStore.renameTag(this.editingTodoTagId, this.todoTagNameDraft); this.editingTodoTagId = null; }
        catch (error) { this.error = String(error); }
    },
    async deleteTodoTag(tag) {
        if (!window.confirm(this.t('addons.todoTagDeleteConfirm', { name: tag.name }))) return;
        try { await this.todoStore.deleteTag(tag.id); }
        catch (error) { this.error = String(error); }
    },
};

export { readSorts };
