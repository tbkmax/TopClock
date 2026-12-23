import assert from 'node:assert/strict';
import test from 'node:test';
import { visibleTodos, todoAddon } from '../builtins/todo.js';
import { addonVisible } from '../visibility.js';

const at = new Date(2026, 10, 25, 12);
const row = (id, due_date, completed_at_ms = null) => ({ id, name: id, due_date, completed_at_ms, created_at_ms: 1 });

test('On-top Todo shows every due date and expires recent completions', () => {
    const tasks = [row('future', '2026-12-10'), row('today', '2026-11-25'),
        row('undated', null), row('overdue', '2026-11-20'),
        row('done', null, at.getTime() - 60_000)];
    assert.deepEqual(visibleTodos(tasks, at).map((task) => task.id),
        ['done', 'future', 'overdue', 'today', 'undated']);
    assert.deepEqual(visibleTodos(tasks, at).map((task) => task.dueColor),
        ['gray', 'blue', 'red', 'yellow', 'gray']);
    assert.equal(visibleTodos(tasks, new Date(at.getTime() + 181_000)).some((task) => task.id === 'done'), false);
});

test('modifier-only visibility is independent for each add-on', () => {
    assert.equal(addonVisible({ enabled: true, modifier_only: true }, false), false);
    assert.equal(addonVisible({ enabled: true, modifier_only: true }, true), true);
    assert.equal(addonVisible({ enabled: true }, false), true);
    assert.equal(addonVisible({ enabled: false }, true), false);
});

test('on-top Todo filters projects and sorts by newest created by default', () => {
    const tasks = [
        { ...row('older', null), project_id: 'work', created_at_ms: 1 },
        { ...row('newer', null), project_id: 'home', created_at_ms: 2 },
    ];
    const projects = [{ id: 'work', name: 'Work' }, { id: 'home', name: 'Home' }];
    assert.deepEqual(visibleTodos(tasks, at, 'all', 'created', projects).map((task) => task.id), ['newer', 'older']);
    assert.deepEqual(visibleTodos(tasks, at, 'work', 'created', projects).map((task) => task.id), ['older']);
});

test('Todo background transparency has a legacy-safe default and bounded editor', () => {
    const addon = { options: { horizon_weeks: 2 } };
    assert.equal(todoAddon.createOptions().background_transparency_percent, 16);
    assert.equal(todoAddon.editor.setOption(addon, 'background_transparency_percent', 72), true);
    assert.equal(addon.options.background_transparency_percent, 72);
    assert.equal(todoAddon.editor.setOption(addon, 'background_transparency_percent', 101), false);
    assert.equal(addon.options.background_transparency_percent, 72);
});
