import test from 'node:test';
import assert from 'node:assert/strict';
import { wrapText } from '../src/tui.js';

test('wrapText respects the requested width', () => {
  const lines = wrapText('alpha beta gamma delta', 10);

  assert.deepEqual(lines, ['alpha beta', 'gamma', 'delta']);
});

test('wrapText preserves explicit paragraph breaks', () => {
  const lines = wrapText('alpha\n\nbeta', 12);

  assert.deepEqual(lines, ['alpha', '', 'beta']);
});
