import test from 'node:test';
import assert from 'node:assert/strict';
import { reconcileDropdownSelection } from './dropdown.js';

test('a saved dropdown value becomes selected when its option loads later', () => {
    const select = { value: 'all', options: [{ value: 'all' }] };
    reconcileDropdownSelection(select, 'project-a');
    assert.equal(select.value, 'all');

    select.options.push({ value: 'project-a' });
    reconcileDropdownSelection(select, 'project-a');
    assert.equal(select.value, 'project-a');
});

test('dropdown reconciliation leaves unavailable and multiple selections alone', () => {
    const select = { value: 'all', options: [{ value: 'all' }, { value: 'project-a' }] };
    reconcileDropdownSelection(select, 'deleted-project');
    assert.equal(select.value, 'all');
    select.multiple = true;
    reconcileDropdownSelection(select, 'project-a');
    assert.equal(select.value, 'all');
});
