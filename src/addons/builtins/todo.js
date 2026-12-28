export const TODO_RECENT_MS = 180_000;
import { queryTodos, DEFAULT_TODO_SORT } from '../todo-query.js';

function localDate(date) {
    return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}

export function visibleTodos(tasks = [], now = new Date(), projectId = 'all', sort = DEFAULT_TODO_SORT, projects = []) {
    const today = localDate(now);
    const visible = tasks.filter((task) => task.completed_at_ms == null
        || now.getTime() - task.completed_at_ms < TODO_RECENT_MS)
        .map((task) => ({ ...task, dueColor: !task.due_date ? 'gray' : task.due_date < today ? 'red'
            : task.due_date === today ? 'yellow' : 'blue' }));
    return queryTodos(visible, projects, { projectId, sort, now });
}

export const todoAddon = {
    kind: 'todo', label: 'Todo List', labelKey: 'addons.todo',
    iconPath: 'M10 6h11M10 12h11M10 18h11M3 6l2 2 3-4M3 12l2 2 3-4M3 18l2 2 3-4',
    description: 'Keep local tasks near your clock.', maxInstances: 1,
    viewKey: 'todo', settingsViewKey: 'todo', inspectorTitleKey: 'addons.todoOnTopDisplay', managementViewKey: 'todo-management',
    preferencesViewKey: 'todo-retention', preferencesTitleKey: 'addons.todoRetentionTitle',
    managementTitleKey: 'addons.todoTasks',
    createOptions: () => ({ horizon_weeks: 2, project_id: 'all', sort: DEFAULT_TODO_SORT, background_transparency_percent: 16 }),
    describe: (_addon, { t }) => ({ name: t('addons.todo'), subtitle: t('addons.todoDescription') }),
    display(addon, { now, todos, projects = [] }) {
        const projectId = projects.some((project) => project.id === addon.options.project_id) ? addon.options.project_id : 'all';
        const sort = ['created', 'due', 'priority', 'project'].includes(addon.options.sort) ? addon.options.sort : DEFAULT_TODO_SORT;
        return { todos: visibleTodos(todos, now, projectId, sort, projects) };
    },
    actions(addon) {
        return [{ id: 'add', labelKey: 'addons.todoAdd', roles: ['clock-menu'], enabled: addon.enabled }];
    },
    editor: {
        setOption(addon, field, value) {
            if (field === 'horizon_weeks') {
                if (!Number.isInteger(value) || value < 0 || value > 65535) return false;
            } else if (field === 'project_id') {
                if (typeof value !== 'string' || value.length > 128) return false;
            } else if (field === 'sort') {
                if (!['created', 'due', 'priority', 'project'].includes(value)) return false;
            } else if (field === 'background_transparency_percent') {
                if (!Number.isInteger(value) || value < 0 || value > 100) return false;
            } else return false;
            addon.options[field] = value;
            return true;
        },
    },
};
