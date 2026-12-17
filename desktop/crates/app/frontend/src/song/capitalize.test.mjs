import assert from 'node:assert/strict';
import { test } from 'node:test';
import { capitalize, defaultTidy, parseNames } from './capitalize.ts';

test('line starts, the pronoun I and divine names are capitalised, headings are left alone', () => {
  const input = '[verse 1]\namazing grace, how sweet the sound\nthat i once was lost\ni\'m found, i\'ll sing to the lord\nmy god and my saviour jesus christ';
  assert.equal(capitalize(input), '[verse 1]\nAmazing grace, how sweet the sound\nThat I once was lost\nI\'m found, I\'ll sing to the Lord\nMy God and my Saviour Jesus Christ');
});

test('only whole words change', () => {
  assert.equal(capitalize('godly landlord christmas lordship, idol in it', defaultTidy), 'Godly landlord christmas lordship, idol in it');
  assert.equal(capitalize('the holy spirit moves', defaultTidy), 'The Holy Spirit moves');
});

test('each option can be switched off and the name list is the operator’s own', () => {
  const none = { names: [], lineStarts: false, pronounI: false };
  assert.equal(capitalize('i love the lord', none), 'i love the lord');
  assert.equal(capitalize('he is the king of kings', { ...none, names: ['King of Kings'] }), 'he is the King of Kings');
  assert.deepEqual(parseNames('Lord, Holy Spirit\n, Lamb'), ['Lord', 'Holy Spirit', 'Lamb']);
});

test('accented letters at the start of a line are capitalised too', () => {
  assert.equal(capitalize('éternel est son nom', { names: [], lineStarts: true, pronounI: false }), 'Éternel est son nom');
});
