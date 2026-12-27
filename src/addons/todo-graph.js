// A dependency graph is a DAG. The editor shows every task connected to the
// selected task, including both prerequisites and downstream work.
export function availableTodoPrerequisites(tasks, selectedId, projectId) {
    return tasks.filter((task) => task.id !== selectedId
        && task.project_id === projectId && task.completed_at_ms == null);
}

export function connectedTodoRows(tasks, edges, selectedId) {
    if (!selectedId) return [];
    const byId = new Map(tasks.map((task) => [task.id, task]));
    const connected = new Set([selectedId]);
    const queue = [selectedId];
    for (let index = 0; index < queue.length; index++) {
        const id = queue[index];
        for (const edge of edges) {
            const other = edge.prerequisite_id === id ? edge.dependent_id
                : edge.dependent_id === id ? edge.prerequisite_id : null;
            if (other && byId.has(other) && !connected.has(other)) { connected.add(other); queue.push(other); }
        }
    }
    const graphEdges = edges.filter((edge) => connected.has(edge.prerequisite_id) && connected.has(edge.dependent_id));
    const parents = new Map([...connected].map((id) => [id, graphEdges.filter((edge) => edge.dependent_id === id).map((edge) => edge.prerequisite_id)]));
    const visited = new Set(), rows = [];
    const visit = (id) => {
        if (visited.has(id)) return;
        for (const parent of parents.get(id) || []) visit(parent);
        visited.add(id);
        const depth = Math.max(0, ...(parents.get(id) || []).map((parent) => (rows.find((row) => row.id === parent)?.depth ?? -1) + 1));
        rows.push({ ...byId.get(id), depth, selected: id === selectedId, parentIds: parents.get(id) || [] });
    };
    for (const id of connected) visit(id);
    return rows;
}
