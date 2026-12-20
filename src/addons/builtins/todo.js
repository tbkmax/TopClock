export const TODO_RECENT_MS = 180_000;

function localDate(date) {
    return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}

export function visibleTodos(tasks = [], now = new Date(), horizonWeeks = 2) {
    const today = localDate(now);
    const limit = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 7 * horizonWeeks);
    const through = localDate(limit);
    return tasks.filter((task) => task.completed_at_ms == null
        ? !task.due_date || task.due_date <= through
        : now.getTime() - task.completed_at_ms < TODO_RECENT_MS)
        .map((task) => ({
            ...task,
            dueColor: !task.due_date ? 'gray' : task.due_date < today ? 'red'
                : task.due_date === today ? 'yellow' : 'blue',
            rank: task.completed_at_ms != null ? 4 : !task.due_date ? 1
                : task.due_date < today ? 0 : task.due_date === today ? 2 : 3,
        }))
        .sort((a, b) => a.rank - b.rank || (a.due_date || '').localeCompare(b.due_date || '')
            || a.created_at_ms - b.created_at_ms);
}

export const todoAddon = {
    kind: 'todo', label: 'Todo List', labelKey: 'addons.todo',
    iconPath: 'M10 6h11M10 12h11M10 18h11M3 6l2 2 3-4M3 12l2 2 3-4M3 18l2 2 3-4',
    description: 'Keep local tasks near your clock.', maxInstances: 1,
    viewKey: 'todo', settingsViewKey: 'todo', inspectorTitleKey: 'addons.todoOnTopDisplay', managementViewKey: 'todo-management',
    managementTitleKey: 'addons.todoTasks',
    createOptions: () => ({ horizon_weeks: 2 }),
    describe: (_addon, { t }) => ({ name: t('addons.todo'), subtitle: t('addons.todoDescription') }),
    display(addon, { now, todos }) {
        return { todos: visibleTodos(todos, now, addon.options.horizon_weeks ?? 2) };
    },
    actions(addon) {
        return [{ id: 'add', labelKey: 'addons.todoAdd', roles: ['clock-menu'], enabled: addon.enabled }];
    },
    editor: {
        setOption(addon, field, value) {
            if (field !== 'horizon_weeks' || !Number.isInteger(value) || value < 0 || value > 65535) return false;
            addon.options.horizon_weeks = value;
            return true;
        },
    },
};
