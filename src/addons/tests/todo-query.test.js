import assert from 'node:assert/strict';
import test from 'node:test';
import { queryTodos } from '../todo-query.js';

const tasks = [
    { id: 'a', name: 'Write report', description: 'Quarterly', project_id: 'work', tags: ['Review'], due_date: '2026-12-13', priority: 'high', manual_order: 2, created_at_ms: 1 },
    { id: 'b', name: 'Pay rent', description: '', project_id: null, tags: [], due_date: null, priority: 'low', manual_order: 1, created_at_ms: 2 },
    { id: 'c', name: 'Old report', description: '', project_id: 'work', tags: [], due_date: '2026-12-12', priority: 'medium', manual_order: 1, created_at_ms: 3 },
];
const projects = [{ id: 'work', name: 'TopClock' }];
const now = new Date(2026, 11, 13, 12);

test('Todo search covers project, description and tags without changing saved manual order', () => {
    assert.deepEqual(queryTodos(tasks, projects, { search: 'topclock', sort: 'manual', now }).map((row) => row.id), ['c', 'a']);
    assert.deepEqual(queryTodos(tasks, projects, { search: 'quarterly', now }).map((row) => row.id), ['a']);
    assert.deepEqual(queryTodos(tasks, projects, { search: '#review', now }).map((row) => row.id), ['a']);
    assert.deepEqual(queryTodos(tasks, projects, { search: 'report #review', now }).map((row) => row.id), ['a']);
    assert.deepEqual(queryTodos(tasks, projects, { search: 'review', now }).map((row) => row.id), []);
    assert.equal(tasks[0].manual_order, 2);
});
test('Todo search supports quoted tag names across projects', () => {
    const withTags = [...tasks, { ...tasks[1], id: 'd', tags: ['Deep work'], name: 'Focus' }];
    assert.deepEqual(queryTodos(withTags, projects, { search: '#"Deep work"', projectId: 'all', now }).map((row) => row.id), ['d']);
});
test('Todo defaults to newest created while manual sort groups projects', () => {
    assert.deepEqual(queryTodos(tasks, projects, { now }).map((row) => row.id), ['c', 'b', 'a']);
    assert.deepEqual(queryTodos(tasks, projects, { sort: 'manual', now }).map((row) => row.id), ['b', 'c', 'a']);
    assert.deepEqual(queryTodos(tasks, projects, { filter: 'today', now }).map((row) => row.id), ['a']);
    assert.deepEqual(queryTodos(tasks, projects, { filter: 'overdue', now }).map((row) => row.id), ['c']);
    assert.deepEqual(queryTodos(tasks, projects, { filter: 'undated', now }).map((row) => row.id), ['b']);
    assert.deepEqual(queryTodos(tasks, projects, { sort: 'priority', now }).map((row) => row.id), ['a', 'c', 'b']);
});
