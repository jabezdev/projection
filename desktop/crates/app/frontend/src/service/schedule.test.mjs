import assert from 'node:assert/strict';
import { test } from 'node:test';
import { insertItems, moveItems, removeItems, replaceItem } from './schedule.ts';

const header = (id, title, extra = {}) => ({ id, title, content: { kind: 'header' }, ...extra });
const song = (id, title, songId = `song-${id}`, extra = {}) => ({ id, title, content: { kind: 'song', songId }, ...extra });
const text = (id, title, steps = ['Slide 1'], extra = {}) => ({ id, title, content: { kind: 'text', steps }, ...extra });
const ids = items => items.map(item => item.id);

const sampleSchedule = () => [
  header('h1', 'Worship'),
  song('s1', 'Song A'),
  song('s2', 'Song B'),
  header('h2', 'Message'),
  text('t1', 'Sermon Notes', ['Point 1']),
  header('h3', 'Closing'),
];

test('insertItems inserts at the beginning with null anchor and at the end or middle after a valid anchor', () => {
  const initial = sampleSchedule();
  const snapshot = structuredClone(initial);
  const addedTop = [text('new-top', 'Countdown')];
  const addedMid = [song('new-1', 'Response 1'), song('new-2', 'Response 2')];
  const addedEnd = [text('new-end', 'Benediction')];

  const atTop = insertItems(initial, addedTop, null);
  assert.deepEqual(ids(atTop), ['new-top', 'h1', 's1', 's2', 'h2', 't1', 'h3']);

  const atMid = insertItems(initial, addedMid, 's1');
  assert.deepEqual(ids(atMid), ['h1', 's1', 'new-1', 'new-2', 's2', 'h2', 't1', 'h3']);

  const atEnd = insertItems(initial, addedEnd, 'h3');
  assert.deepEqual(ids(atEnd), ['h1', 's1', 's2', 'h2', 't1', 'h3', 'new-end']);

  assert.deepEqual(ids(insertItems([], addedTop, null)), ['new-top']);
  assert.deepEqual(initial, snapshot, 'input schedule is never mutated');
});

test('insertItems throws on missing anchor IDs', () => {
  const initial = sampleSchedule();
  assert.throws(() => insertItems(initial, [text('x', 'New')], 'missing'), /not found/i);
  assert.throws(() => insertItems(initial, [], 'missing'), /not found/i);
  assert.throws(() => insertItems([], [text('x', 'New')], 'h1'), /not found/i);
});

test('moveItems always moves a header with its entire section block (expanded/collapsed invariant)', () => {
  const initial = sampleSchedule();
  const snapshot = structuredClone(initial);

  // Drop header h1 AFTER header h2 -> moves [h1, s1, s2] after h2's complete section [h2, t1]
  const afterH2 = moveItems(initial, 'h1', 'h2', false);
  assert.deepEqual(ids(afterH2), ['h2', 't1', 'h1', 's1', 's2', 'h3']);

  // Drop header h2 BEFORE header h1 -> moves [h2, t1] before h1
  const beforeH1 = moveItems(initial, 'h2', 'h1', true);
  assert.deepEqual(ids(beforeH1), ['h2', 't1', 'h1', 's1', 's2', 'h3']);

  // Drop header h1 AFTER empty trailing header h3 -> moves [h1, s1, s2] to the end
  const afterEmpty = moveItems(initial, 'h1', 'h3', false);
  assert.deepEqual(ids(afterEmpty), ['h2', 't1', 'h3', 'h1', 's1', 's2']);

  // Drop empty header h3 BEFORE h2 -> only moves h3
  const emptyBefore = moveItems(initial, 'h3', 'h2', true);
  assert.deepEqual(ids(emptyBefore), ['h1', 's1', 's2', 'h3', 'h2', 't1']);

  assert.deepEqual(initial, snapshot, 'input schedule is never mutated');
});

test('moveItems moves only a single non-header item across sections', () => {
  const initial = sampleSchedule();

  // Move s1 after h2 (becomes first item inside Message section)
  assert.deepEqual(ids(moveItems(initial, 's1', 'h2', false)), ['h1', 's2', 'h2', 's1', 't1', 'h3']);

  // Move s1 after t1 (becomes last item inside Message section)
  assert.deepEqual(ids(moveItems(initial, 's1', 't1', false)), ['h1', 's2', 'h2', 't1', 's1', 'h3']);

  // Move t1 before s2 (moves from Message into Worship)
  assert.deepEqual(ids(moveItems(initial, 't1', 's2', true)), ['h1', 's1', 't1', 's2', 'h2', 'h3']);

  // Move s2 after empty section header h3 (moves into Closing)
  assert.deepEqual(ids(moveItems(initial, 's2', 'h3', false)), ['h1', 's1', 'h2', 't1', 'h3', 's2']);

  // Move t1 before h1 (becomes loose item at top)
  assert.deepEqual(ids(moveItems(initial, 't1', 'h1', true)), ['t1', 'h1', 's1', 's2', 'h2', 'h3']);
});

test('moveItems treats drops within the dragged block as a no-op and throws on invalid IDs', () => {
  const initial = sampleSchedule();

  for (const before of [true, false]) {
    const ontoSelf = moveItems(initial, 'h1', 'h1', before);
    assert.deepEqual(ids(ontoSelf), ids(initial));
    assert.notEqual(ontoSelf, initial);

    const ontoChild = moveItems(initial, 'h1', 's2', before);
    assert.deepEqual(ids(ontoChild), ids(initial));

    const itemOntoSelf = moveItems(initial, 's1', 's1', before);
    assert.deepEqual(ids(itemOntoSelf), ids(initial));
  }

  assert.throws(() => moveItems(initial, 'missing', 'h2', true), /not found/i);
  assert.throws(() => moveItems(initial, 'h1', 'missing', false), /not found/i);
  assert.throws(() => moveItems(initial, 'missing', 'missing', true), /not found/i);
});

test('removeItems removes only a header by default, or the entire section block when flagged, and always removes one non-header', () => {
  const initial = sampleSchedule();
  const snapshot = structuredClone(initial);

  // Header alone (default)
  assert.deepEqual(ids(removeItems(initial, 'h1')), ['s1', 's2', 'h2', 't1', 'h3']);
  assert.deepEqual(ids(removeItems(initial, 'h1', false)), ['s1', 's2', 'h2', 't1', 'h3']);

  // Header with section items
  assert.deepEqual(ids(removeItems(initial, 'h1', true)), ['h2', 't1', 'h3']);
  assert.deepEqual(ids(removeItems(initial, 'h2', true)), ['h1', 's1', 's2', 'h3']);
  assert.deepEqual(ids(removeItems(initial, 'h3', true)), ['h1', 's1', 's2', 'h2', 't1']);

  // Non-header always removes only that single item even with withSectionItems = true
  assert.deepEqual(ids(removeItems(initial, 's1', false)), ['h1', 's2', 'h2', 't1', 'h3']);
  assert.deepEqual(ids(removeItems(initial, 's1', true)), ['h1', 's2', 'h2', 't1', 'h3']);

  // Unknown ID is a non-mutating no-op
  const unchanged = removeItems(initial, 'missing', true);
  assert.deepEqual(ids(unchanged), ids(initial));
  assert.notEqual(unchanged, initial);
  assert.deepEqual(initial, snapshot, 'input schedule is never mutated');
});

test('replaceItem merges only edited top-level fields after reorder and concurrent unrelated edits', () => {
  const original = text('t1', 'Sermon Notes', ['Point 1'], { notes: 'Pastor speaks', background: 'bg-1' });
  const saved = { ...original, title: 'Sunday Message', notes: undefined };

  // Concurrently, t1 moved to the top AND its content and background changed
  const latest = [
    text('t1', 'Sermon Notes', ['Point 1', 'Point 2'], { notes: 'Pastor speaks', background: 'bg-2' }),
    header('h1', 'Worship'),
    song('s1', 'Song A'),
  ];
  const latestSnapshot = structuredClone(latest);

  const merged = replaceItem(latest, saved, original);
  assert.deepEqual(ids(merged), ['t1', 'h1', 's1'], 'preserves reordered position');
  assert.equal(merged[0].title, 'Sunday Message', 'applies edited title');
  assert.equal('notes' in merged[0], false, 'applies cleared optional field');
  assert.equal(merged[0].background, 'bg-2', 'preserves concurrent unrelated background change');
  assert.deepEqual(merged[0].content, { kind: 'text', steps: ['Point 1', 'Point 2'] }, 'preserves concurrent unrelated content change');
  assert.deepEqual(latest, latestSnapshot, 'never mutates input items');
});

test('replaceItem allows compatible concurrent edits and ignores undefined-vs-omitted differences', () => {
  const original = { id: 's1', content: { kind: 'song', songId: 'song-1' } };
  const saved = { id: 's1', title: undefined, content: { kind: 'song', songId: 'song-1', key: 'G' } };
  const latest = [{ id: 's1', title: 'Concurrent Title', content: { kind: 'song', songId: 'song-1', key: undefined } }];

  // title was omitted in original and undefined in saved -> treated as unedited, so Concurrent Title survives
  const merged = replaceItem(latest, saved, original);
  assert.equal(merged[0].title, 'Concurrent Title');
  assert.deepEqual(merged[0].content, { kind: 'song', songId: 'song-1', key: 'G' });

  // Both user and concurrent update set the same title -> compatible, no conflict
  const orig2 = text('t1', 'Old', ['A']);
  const saved2 = text('t1', 'Same New', ['A']);
  const latest2 = [text('t1', 'Same New', ['B'])];
  const converged = replaceItem(latest2, saved2, orig2);
  assert.equal(converged[0].title, 'Same New');
  assert.deepEqual(converged[0].content, { kind: 'text', steps: ['B'] });
});

test('replaceItem throws a user-readable conflict when the same top-level field changed incompatibly', () => {
  const original = text('t1', 'Original', ['Slide 1'], { notes: 'Note A' });
  const savedTitle = text('t1', 'My Title', ['Slide 1'], { notes: 'Note A' });
  const latestTitle = [text('t1', 'Their Title', ['Slide 1'], { notes: 'Note A' })];

  assert.throws(
    () => replaceItem(latestTitle, savedTitle, original),
    err => err instanceof Error && /conflict/i.test(err.message) && /title/i.test(err.message),
  );

  const savedContent = text('t1', 'Original', ['My Slide'], { notes: 'My Note' });
  const latestContent = [text('t1', 'Original', ['Their Slide'], { notes: 'Their Note' })];

  assert.throws(
    () => replaceItem(latestContent, savedContent, original),
    err => err instanceof Error && /conflict/i.test(err.message) && /content/i.test(err.message) && /notes/i.test(err.message),
  );
});

test('replaceItem never resurrects deleted items and replaces matching ID directly when original is omitted', () => {
  const initial = sampleSchedule();
  const original = text('t1', 'Sermon Notes', ['Point 1']);
  const edited = text('t1', 'Updated Notes', ['Point 1', 'Point 2'], { notes: 'New note' });

  // Without original -> replaces matching ID directly
  const replaced = replaceItem(initial, edited);
  assert.deepEqual(ids(replaced), ids(initial));
  assert.deepEqual(replaced[4], edited);
  assert.notEqual(replaced[4], edited, 'clones saved item to prevent external mutation');

  // Deleted item -> throws and never resurrects (with or without original)
  const withoutT1 = removeItems(initial, 't1');
  assert.throws(() => replaceItem(withoutT1, edited, original), /removed/i);
  assert.throws(() => replaceItem(withoutT1, edited), /removed/i);
  assert.equal(withoutT1.some(item => item.id === 't1'), false);

  // Mismatched original ID -> throws
  assert.throws(() => replaceItem(initial, edited, song('s1', 'Song A')), /does not match/i);
});


test('dropping a section onto a child snaps around the whole target section', () => {
  const initial = [header('a', 'A'), song('a1', 'A1'), header('b', 'B'), song('b1', 'B1'), song('b2', 'B2')];
  assert.deepEqual(ids(moveItems(initial, 'a', 'b1', false)), ['b', 'b1', 'b2', 'a', 'a1']);
  assert.deepEqual(ids(moveItems(initial, 'a', 'b2', true)), ['a', 'a1', 'b', 'b1', 'b2']);
  assert.throws(() => moveItems([song('loose', 'Loose'), ...initial], 'a', 'loose', true), /heading/);
});
