import assert from 'node:assert/strict';
import test from 'node:test';
import {
    isInspectorSectionOpen, readInspectorFolds, retainInspectorFolds,
    setInspectorSectionsOpen, toggleInspectorSection, writeInspectorFolds,
} from './settings-inspector.js';

function memoryStorage() {
    const values = new Map();
    return {
        getItem: (key) => values.get(key) ?? null,
        setItem: (key, value) => values.set(key, value),
    };
}

test('inspector sections fold independently for each instance and restore after reload', () => {
    const storage = memoryStorage();
    let folds = readInspectorFolds(storage);
    assert.equal(isInspectorSectionOpen(folds, 'counter-1', 'chart'), true);
    folds = toggleInspectorSection(folds, 'counter-1', 'chart');
    folds = toggleInspectorSection(folds, 'counter-1', 'appearance');
    writeInspectorFolds(folds, storage);

    const restored = readInspectorFolds(storage);
    assert.equal(isInspectorSectionOpen(restored, 'counter-1', 'chart'), false);
    assert.equal(isInspectorSectionOpen(restored, 'counter-1', 'appearance'), false);
    assert.equal(isInspectorSectionOpen(restored, 'counter-1', 'options'), true);
    assert.equal(isInspectorSectionOpen(restored, 'counter-2', 'chart'), true);
    assert.equal(isInspectorSectionOpen(toggleInspectorSection(restored, 'counter-1', 'chart'), 'counter-1', 'chart'), true);
});

test('stale instances and unsupported sections do not remain in stored fold state', () => {
    const storage = memoryStorage();
    storage.setItem('topclock.addonInspectorFolded.v1', JSON.stringify({
        kept: ['chart', 'unknown'], removed: ['appearance'], broken: 'options',
    }));
    const folds = retainInspectorFolds(readInspectorFolds(storage), [{ id: 'kept' }]);
    assert.deepEqual(folds, { kept: ['chart'] });
    assert.deepEqual(toggleInspectorSection(folds, 'kept', 'unknown'), folds);
});

test('bulk controls change available sections in one instance without affecting others', () => {
    const storage = memoryStorage();
    const initial = { counter: ['chart'], other: ['appearance'] };
    const folded = setInspectorSectionsOpen(initial, 'counter',
        ['chart', 'management', 'options', 'behavior', 'appearance'], false);
    assert.deepEqual(folded.counter, ['chart', 'management', 'options', 'behavior', 'appearance']);
    assert.deepEqual(folded.other, ['appearance']);
    assert.deepEqual(initial.counter, ['chart']);

    const expanded = setInspectorSectionsOpen(folded, 'counter',
        ['chart', 'management', 'options', 'behavior', 'appearance'], true);
    writeInspectorFolds(expanded, storage);
    assert.equal(isInspectorSectionOpen(readInspectorFolds(storage), 'counter', 'chart'), true);
    assert.equal(isInspectorSectionOpen(readInspectorFolds(storage), 'other', 'appearance'), false);
});

test('Timer preferences card fold state survives a Settings reopen', () => {
    const storage = memoryStorage();
    const folded = toggleInspectorSection({}, 'timer-1', 'preferences');
    writeInspectorFolds(folded, storage);
    assert.equal(isInspectorSectionOpen(readInspectorFolds(storage), 'timer-1', 'preferences'), false);
});
