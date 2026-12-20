import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { composeSettingsMethods } from './settings-composition.js';
import { todoMethods } from './settings-todo.js';

test('Settings composes Todo getters after its own state exists', () => {
    const component = composeSettingsMethods({ todoSorts: { none: 'priority' }, selectedTodoProject: null }, todoMethods);
    assert.equal(component.todoSort, 'priority');
    component.todoSorts.none = 'due';
    assert.equal(component.todoSort, 'due');
    component.selectedTodoProject = 'all';
    assert.equal(component.todoSort, 'created');
    component.selectedTodoProject = 'new-project';
    assert.equal(component.todoSort, 'created');
    assert.equal(typeof component.createTodoProject, 'function');
});

test('Settings entry composes the Todo helper without spreading its getters', () => {
    const source = readFileSync(new URL('./settings.js', import.meta.url), 'utf8');
    assert.match(source, /composeSettingsMethods\(\{/);
    assert.match(source, /\}, todoMethods\)\)/);
    assert.doesNotMatch(source, /\.\.\.todoMethods/);
});
