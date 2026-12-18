import assert from 'node:assert/strict';
import { test } from 'node:test';
import { formatLevels, parseLevels } from './levels.ts';

test('levels round trip and sort by channel', () => {
  const levels = parseLevels('3=10, 1=255 2 = 5');
  assert.equal(typeof levels, 'string', 'a space around the equals sign is not accepted');
  const ok = parseLevels('3=10, 1=255; 2=5');
  assert.deepEqual(ok, [{ channel: 1, value: 255 }, { channel: 2, value: 5 }, { channel: 3, value: 10 }]);
  assert.equal(formatLevels(ok), '1=255 2=5 3=10');
});

test('the last value for a channel wins and an empty text is no levels', () => {
  assert.deepEqual(parseLevels('1=5 1=9'), [{ channel: 1, value: 9 }]);
  assert.deepEqual(parseLevels('  '), []);
});

test('mistakes are explained', () => {
  assert.match(parseLevels('0=1'), /1 to 512/);
  assert.match(parseLevels('513=1'), /1 to 512/);
  assert.match(parseLevels('1=300'), /0 to 255/);
  assert.match(parseLevels('red'), /not a level/);
});
