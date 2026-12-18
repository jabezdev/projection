import assert from 'node:assert/strict';
import { test } from 'node:test';
import { searchTopics, shortcutsMatch } from './helpSearch.ts';
import { TOPICS } from './topics/index.ts';

test('every word must appear, and titles rank first', () => {
  assert.equal(searchTopics('projector', TOPICS)[0].id, 'screens');
  assert.equal(searchTopics('blank', TOPICS)[0].id, 'no-picture');
  assert.deepEqual(searchTopics('hdmi sound', TOPICS).map(topic => topic.id).slice(0, 1), ['no-sound']);
  assert.deepEqual(searchTopics('zzzzqq', TOPICS), []);
});

test('an empty search lists everything in order', () => {
  assert.equal(searchTopics('  ', TOPICS).length, TOPICS.length);
  assert.equal(searchTopics('', TOPICS)[0].id, 'first-service');
});

test('topic ids are unique', () => {
  assert.equal(new Set(TOPICS.map(topic => topic.id)).size, TOPICS.length);
});

test('help text never uses the middle dot', () => {
  assert.ok(!JSON.stringify(TOPICS).includes('·'));
});

test('the shortcuts page answers keyboard searches', () => {
  assert.equal(shortcutsMatch(''), true);
  assert.equal(shortcutsMatch('keyboard keys'), true);
  assert.equal(shortcutsMatch('projector'), false);
});
