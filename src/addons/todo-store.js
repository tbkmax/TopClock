import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// One event-backed snapshot per webview; SQLite remains the sole writer.
export function createTodoStore({ reactive, onChange = () => {} }) {
    const snapshot = reactive({ tasks: [] });
    let unlisten = null;
    let revision = 0;
    const apply = (tasks) => { snapshot.tasks = tasks; onChange(); };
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
            await readOrWrite(() => invoke('get_todos'));
        },
        dispose() { unlisten?.(); },
        refresh: () => readOrWrite(() => invoke('get_todos')),
        create: (input) => readOrWrite(() => invoke('create_todo', { input })),
        update: (id, input) => readOrWrite(() => invoke('update_todo', { id, input })),
        complete: (id) => readOrWrite(() => invoke('complete_todo', { id })),
        uncomplete: (id) => readOrWrite(() => invoke('uncomplete_todo', { id })),
        delete: (id) => readOrWrite(() => invoke('delete_todo', { id })),
        archive: () => invoke('get_todo_archive'),
        openEditor: (id = null) => invoke('open_todo_editor', { id }),
    };
}
