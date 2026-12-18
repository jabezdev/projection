import { test } from 'node:test';
import assert from 'node:assert/strict';
import { installCatalog, t, tp } from './translate.ts';
import { detectLanguage, languageInfo } from './languages.ts';
import tl from './catalogs/tl.ts';
import { collect, placeholders } from '../../scripts/i18n-keys.mjs';
import { wrapSource } from '../../scripts/i18n-wrap.mjs';

test('English is the key and the fallback', () => {
  installCatalog({}, 'en');
  assert.equal(t('Save'), 'Save');
  assert.equal(t('Delete “{name}”?', { name: 'Grace' }), 'Delete “Grace”?');
  assert.equal(t('Missing {x}', {}), 'Missing {x}');
  assert.equal(tp(1, '{n} slide', '{n} slides'), '1 slide');
  assert.equal(tp(3, '{n} slide', '{n} slides'), '3 slides');
});

test('a catalog replaces text and plural forms', () => {
  installCatalog({ Save: 'I-save', '{n} slides': ['{n} slide', '{n} mga slide'] }, 'fil');
  assert.equal(t('Save'), 'I-save');
  assert.equal(tp(1, '{n} slide', '{n} slides'), '1 slide');
  assert.equal(tp(4, '{n} slide', '{n} slides'), '4 mga slide');
  installCatalog({}, 'en');
});

test('the language follows the system list and falls back to English', () => {
  assert.equal(detectLanguage(['fil-PH', 'en-US']), 'tl');
  assert.equal(detectLanguage(['tl']), 'tl');
  assert.equal(detectLanguage(['de-DE']), 'en');
  assert.equal(languageInfo('xx').code, 'en');
  assert.equal(languageInfo('tl').dir, 'ltr');
});

test('Tagalog keeps every placeholder and has no stale or empty entries', () => {
  const found = collect('src');
  for (const [key, entry] of Object.entries(tl)) {
    assert.ok(found.has(key), `unused translation: ${key}`);
    const forms = [entry].flat();
    assert.ok(forms.every(form => form.trim()), `empty translation: ${key}`);
    assert.equal(placeholders(forms[forms.length - 1]), placeholders(key), `placeholders differ: ${key}`);
  }
});

test('the wrapper turns literals into lookups and keeps spacing', () => {
  const source = "export const A = ({ n, title }: { n: number; title: string }) => <button title=\"Close it\"><Icon/> Save {n}\n  <b>Delete {title}?</b></button>;\n";
  const result = wrapSource('/x/src/ui/A.tsx', source);
  assert.match(result.text, /title=\{t\("Close it"\)\}/);
  assert.match(result.text, /<Icon\/> \{t\("Save \{n\}", \{ n \}\)\}/);
  assert.match(result.text, /<b>\{t\("Delete \{title\}\?", \{ title \}\)\}<\/b>/);
  assert.match(result.text, /import \{ t \} from '\.\.\/i18n';/);
});
