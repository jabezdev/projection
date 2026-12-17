import assert from 'node:assert/strict';
import { test } from 'node:test';
import { landingLine } from './landing.ts';
import { parseSheet, toSheet } from './sheet.ts';

test('a search hit lands on its own line in the text editor', () => {
  const sections = [
    { id: 'a', kind: 'verse', number: 1, lyrics: 'Amazing grace\nHow sweet the sound\n\nThat saved a wretch\nLike me' },
    { id: 'b', kind: 'chorus', lyrics: 'How sweet the sound\nOh how sweet' },
  ];
  const sheet = toSheet(sections, ['a', 'b']);
  const parsed = parseSheet(sheet, sections);
  const lines = sheet.split('\n');
  assert.equal(lines[landingLine(sheet, parsed.found, { sectionId: 'a', slide: 1, text: 'Like me' })], 'Like me');
  const chorus = landingLine(sheet, parsed.found, { sectionId: 'b', slide: 0, text: 'How sweet the sound' });
  assert.ok(chorus > lines.indexOf('[Chorus]'));
  assert.equal(landingLine(sheet, parsed.found, { sectionId: 'b', slide: 0, text: 'not there' }), parsed.found.find(f => f.id === 'b').line);
});
