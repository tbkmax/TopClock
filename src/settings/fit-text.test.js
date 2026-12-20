import test from 'node:test';
import assert from 'node:assert/strict';
import { fittingFontSize, fittingTextLayout } from './fit-text.js';

test('keeps the preferred font size when the full label fits', () => {
    assert.equal(fittingFontSize(120, 11, 14, (size) => size * 7), 14);
});

test('shrinks a long label to the available width without crossing the readable floor', () => {
    const size = fittingFontSize(100, 11, 14, (candidate) => candidate * 8);
    assert.ok(size >= 11 && size <= 12.5);
    assert.ok(size * 8 <= 100);
});

test('uses the readable floor for an exceptionally long translation', () => {
    assert.equal(fittingFontSize(60, 11, 14, (size) => size * 10), 11);
});

test('long Todo titles wrap after shrinking to a readable size', () => {
    assert.deepEqual(fittingTextLayout(60, 11, 14, (size) => size * 10), { fontSize: 11, wrap: true });
    assert.equal(fittingTextLayout(100, 11, 14, (size) => size * 7).wrap, false);
});
