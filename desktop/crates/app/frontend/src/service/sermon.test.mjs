import { test } from 'node:test';
import assert from 'node:assert/strict';
import { outlineCandidates, outlineItems, parseOutline } from './sermon.ts';

const known = new Map([['John 3:16', 'John 3:16'], ['Romans 8:1', 'Romans 8:1'], ['Psalm 23', 'Psalm 23']]);
const references = line => known.get(line);

const notes = `# Hope in the dark

Hope is not a feeling.
It is a person.

John 3:16

# Three reasons

1. God loves
2. God gives

> Hope does not disappoint.

Romans 8:1
Psalm 23

# Closing
Go in peace`;

test('headings start a point, verses on their own become readings, other blocks become slides', () => {
  const parts = parseOutline(notes, references);
  assert.deepEqual(parts.map(p => p.kind === 'text' ? `text:${p.title}:${p.steps.length}` : `scripture:${p.reference}`), ['text:Hope in the dark:1', 'scripture:John 3:16', 'text:Three reasons:2', 'scripture:Romans 8:1', 'scripture:Psalm 23', 'text:Closing:1']);
  assert.equal(parts[0].steps[0], 'Hope is not a feeling.\nIt is a person.');
  assert.deepEqual(parts[2].steps, ['1. God loves\n2. God gives', 'Hope does not disappoint.']);
});

test('text before any heading is kept under a Sermon point', () => {
  assert.equal(parseOutline('Just a thought', references)[0].title, 'Sermon');
});

test('a line that only looks like a reference stays text when the book list rejects it', () => {
  const parts = parseOutline('Acts 99:99', () => undefined);
  assert.deepEqual(parts, [{ kind: 'text', title: 'Sermon', steps: ['Acts 99:99'] }]);
});

test('only reference-shaped lines are sent to be checked', () => {
  assert.deepEqual(outlineCandidates(notes).sort(), ['John 3:16', 'Psalm 23', 'Romans 8:1']);
});

test('parts become service items', () => {
  const items = outlineItems(parseOutline(notes, references), 'kjv');
  assert.deepEqual(items.map(i => i.content.kind), ['text', 'scripture', 'text', 'scripture', 'scripture', 'text']);
  assert.equal(items[1].content.translation, 'kjv');
  assert.equal(items[0].title, 'Hope in the dark');
});

test('a heading with nothing under it is dropped', () => {
  assert.deepEqual(parseOutline('# Empty\n\nJohn 3:16', references).map(p => p.kind), ['scripture']);
});
