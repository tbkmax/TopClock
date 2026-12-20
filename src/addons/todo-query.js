const localDate = (date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
const priorityRank = { high: 0, medium: 1, low: 2 };
export const DEFAULT_TODO_SORT = 'created';

// A single search field accepts ordinary words and explicit #tag terms.
// Quoted terms keep spaces together, such as #"Deep work".
export function parseTodoSearch(search = '') {
    const tokens = search.match(/#?(?:"(?:\\.|[^"\\])*"|[^\s"]+)|"(?:\\.|[^"\\])*"/g) || [];
    return tokens.map((token) => {
        const tag = token.startsWith('#');
        const raw = tag ? token.slice(1) : token;
        const value = raw.startsWith('"') ? raw.slice(1, raw.endsWith('"') ? -1 : undefined).replace(/\\"/g, '"') : raw;
        return { tag, value: value.toLocaleLowerCase() };
    }).filter((term) => term.value);
}

// Pure Settings selector. Native SQLite remains the writer; sort changes never
// rewrite the persisted manual order.
export function queryTodos(tasks, projects, { projectId = 'all', search = '', filter = 'all', sort = DEFAULT_TODO_SORT, now = new Date() } = {}) {
    const today = localDate(now);
    const mondayOffset = (now.getDay() + 6) % 7;
    const sunday = localDate(new Date(now.getFullYear(), now.getMonth(), now.getDate() - mondayOffset + 6));
    const projectOrder = new Map(projects.map((project, index) => [project.id, index + 1]));
    const projectName = new Map(projects.map((project) => [project.id, project.name]));
    const terms = parseTodoSearch(search);
    const compare = (a, b) => {
        if (sort === 'manual') return (projectOrder.get(a.project_id) || 0) - (projectOrder.get(b.project_id) || 0)
            || a.manual_order - b.manual_order || a.created_at_ms - b.created_at_ms || a.id.localeCompare(b.id);
        if (sort === 'priority') return (priorityRank[a.priority] ?? 1) - (priorityRank[b.priority] ?? 1)
            || (a.due_date || '9999').localeCompare(b.due_date || '9999') || a.id.localeCompare(b.id);
        if (sort === 'created') return b.created_at_ms - a.created_at_ms || a.id.localeCompare(b.id);
        return (a.due_date || '9999').localeCompare(b.due_date || '9999')
            || (a.due_time || '').localeCompare(b.due_time || '') || a.id.localeCompare(b.id);
    };
    return tasks.filter((task) => {
        if (projectId !== 'all' && (task.project_id || null) !== projectId) return false;
        if (filter === 'today' && task.due_date !== today) return false;
        if (filter === 'overdue' && (!task.due_date || task.due_date >= today)) return false;
        if (filter === 'week' && (!task.due_date || task.due_date < today || task.due_date > sunday)) return false;
        if (filter === 'undated' && task.due_date) return false;
        if (!terms.every(({ tag, value }) => tag
            ? (task.tags || []).some((name) => name.toLocaleLowerCase().includes(value))
            : [task.name, task.description, projectName.get(task.project_id) || '']
                .some((field) => String(field).toLocaleLowerCase().includes(value)))) return false;
        return true;
    }).sort(compare);
}
