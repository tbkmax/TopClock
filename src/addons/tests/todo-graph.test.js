import assert from 'node:assert/strict';
import test from 'node:test';
import { availableTodoPrerequisites, connectedTodoRows } from '../todo-graph.js';

test('Todo prerequisite choices exclude completed and other-project tasks', () => {
    const tasks = [
        { id: 'current', project_id: null, completed_at_ms: null },
        { id: 'active', project_id: null, completed_at_ms: null },
        { id: 'recently-done', project_id: null, completed_at_ms: 1 },
        { id: 'archived-done', project_id: null, completed_at_ms: 2 },
        { id: 'other-project', project_id: 'project', completed_at_ms: null },
    ];
    assert.deepEqual(availableTodoPrerequisites(tasks, 'current', null).map((task) => task.id), ['active']);
});

test('Todo graph includes upstream and downstream tasks with shared prerequisites once', () => {
    const tasks = ['a', 'b', 'c', 'd', 'other'].map((id) => ({ id, name: id, completed_at_ms: id === 'a' ? 1 : null }));
    const edges = [
        { prerequisite_id: 'a', dependent_id: 'b' },
        { prerequisite_id: 'a', dependent_id: 'c' },
        { prerequisite_id: 'b', dependent_id: 'd' },
        { prerequisite_id: 'c', dependent_id: 'd' },
    ];
    const rows = connectedTodoRows(tasks, edges, 'b');
    assert.deepEqual(rows.map((row) => row.id), ['a', 'b', 'c', 'd']);
    assert.deepEqual(rows.map((row) => row.depth), [0, 1, 1, 2]);
    assert.deepEqual(rows[3].parentIds, ['b', 'c']);
});
