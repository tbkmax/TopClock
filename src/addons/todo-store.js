import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// One event-backed snapshot per webview; SQLite remains the sole writer.
export function createTodoStore({ reactive, onChange = () => {} }) {
    const snapshot = reactive({ tasks: [], projects: [], tags: [], dependencies: [] });
    let unlisten = null;
    let revision = 0;
    const apply = (next) => {
        Object.assign(snapshot, next);
        onChange();
    };
    const readOrWrite = async (request) => {
        const before = revision;
        const tasks = await request();
        if (revision === before) apply(tasks);
        return tasks;
    };
    return {
        snapshot,
        async start() {
            unlisten = await listen('todos-changed', ({ payload }) => { revision++; apply(payload); });
            await readOrWrite(() => invoke('get_todo_snapshot'));
        },
        dispose() { unlisten?.(); },
        refresh: () => readOrWrite(() => invoke('get_todo_snapshot')),
        create: (input) => readOrWrite(() => invoke('create_todo', { input })),
        update: (id, input, scope = 'one') => readOrWrite(() => invoke('update_todo', { id, input, scope })),
        complete: (id) => readOrWrite(() => invoke('complete_todo', { id })),
        uncomplete: (id) => readOrWrite(() => invoke('uncomplete_todo', { id })),
        delete: (id, scope = 'one') => readOrWrite(() => invoke('delete_todo', { id, scope })),
        createProject: (name, color) => readOrWrite(() => invoke('create_todo_project', { name, color })),
        updateProject: (id, name, color) => readOrWrite(() => invoke('update_todo_project', { id, name, color })),
        deleteProject: (id, deleteCompleted) => readOrWrite(() => invoke('delete_todo_project', { id, deleteCompleted })),
        createTag: (projectId, name) => readOrWrite(() => invoke('create_todo_tag', { projectId, name })),
        renameTag: (id, name) => readOrWrite(() => invoke('rename_todo_tag', { id, name })),
        deleteTag: (id) => readOrWrite(() => invoke('delete_todo_tag', { id })),
        setDependencies: (id, prerequisites) => readOrWrite(() => invoke('set_todo_dependencies', { id, prerequisites })),
        insertBetween: (prerequisiteId, dependentId, name) => readOrWrite(() => invoke('insert_todo_between', { prerequisiteId, dependentId, name })),
        move: (id, projectId, connected = true) => readOrWrite(() => invoke('move_todo_to_project', { id, projectId, connected })),
        reorder: (projectId, ids) => readOrWrite(() => invoke('reorder_todos', { projectId, ids })),
        archive: () => invoke('get_todo_archive'),
        openEditor: (id = null, projectId = null, editFuture = false) => invoke('open_todo_editor', { id, projectId, editFuture }),
    };
}
