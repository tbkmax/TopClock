import assert from 'node:assert/strict';
import test from 'node:test';
import { connectedTodoRows } from '../todo-graph.js';

test('Todo graph includes upstream and downstream tasks with shared prerequisites once', () => {
    const tasks = ['a', 'b', 'c', 'd', 'other'].map((id) => ({ id, name: id }));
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
