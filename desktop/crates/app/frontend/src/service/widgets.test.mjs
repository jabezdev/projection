import assert from 'node:assert/strict';
import test from 'node:test';
import { newWidget, widgetIssue, widgetSteps, widgetTitle, WAITING } from './widgets.ts';

test('a quiz asks and then reveals each answer', () => {
  const steps = widgetSteps({ type: 'quiz', questions: [{ prompt: 'Who built the ark?', choices: ['Moses', 'Noah'], answer: 1 }, { prompt: 'Name a fruit of the Spirit', choices: [] }] });
  assert.deepEqual(steps, ['Question 1 of 2\n\nWho built the ark?\n\nA. Moses\nB. Noah', 'Answer\n\nB. Noah', 'Question 2 of 2\n\nName a fruit of the Spirit']);
});

test('giving shows the link without its scheme', () => {
  assert.deepEqual(widgetSteps({ type: 'giving', label: 'Give online', url: 'https://example.org/give/', note: 'Thank you' }), ['Give online\n\nexample.org/give\n\nThank you']);
});

test('online widgets wait for the desktop app to fetch them', () => {
  assert.deepEqual(widgetSteps({ type: 'weather', place: 'Cebu' }), [WAITING]);
  assert.equal(widgetTitle({ type: 'feed', url: 'https://www.news.example/a' }), 'News: news.example');
});

test('a widget is only valid once its main field is filled in', () => {
  for (const type of ['quiz', 'feed', 'weather', 'giving']) assert.notEqual(widgetIssue(newWidget(type)), '');
  assert.equal(widgetIssue({ type: 'feed', url: 'https://news.example/rss' }), '');
  assert.match(widgetIssue({ type: 'feed', url: 'news.example' }), /https/);
  assert.match(widgetIssue({ type: 'quiz', questions: [{ prompt: 'Q', choices: ['a', ''], answer: 1 }] }), /empty choice/);
});
