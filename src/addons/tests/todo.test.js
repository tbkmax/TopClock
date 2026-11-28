import assert from 'node:assert/strict';
import test from 'node:test';
import { visibleTodos } from '../builtins/todo.js';
import { addonVisible } from '../visibility.js';

const at = new Date(2026, 10, 25, 12);
const row = (id, due_date, completed_at_ms = null) => ({ id, name: id, due_date, completed_at_ms, created_at_ms: 1 });

test('Todo horizon, priority, and recent completion use local dates', () => {
    const tasks = [row('future', '2026-12-10'), row('today', '2026-11-25'),
        row('undated', null), row('overdue', '2026-11-20'),
        row('done', null, at.getTime() - 60_000)];
    assert.deepEqual(visibleTodos(tasks, at, 2).map((task) => task.id),
        ['overdue', 'undated', 'today', 'done']);
    assert.equal(visibleTodos(tasks, at, 3).some((task) => task.id === 'future'), true);
    assert.deepEqual(visibleTodos(tasks, at, 0).map((task) => task.dueColor),
        ['red', 'gray', 'yellow', 'gray']);
    assert.equal(visibleTodos(tasks, new Date(at.getTime() + 181_000), 2).some((task) => task.id === 'done'), false);
});

test('modifier-only visibility is independent for each add-on', () => {
    assert.equal(addonVisible({ enabled: true, modifier_only: true }, false), false);
    assert.equal(addonVisible({ enabled: true, modifier_only: true }, true), true);
    assert.equal(addonVisible({ enabled: true }, false), true);
    assert.equal(addonVisible({ enabled: false }, true), false);
});
