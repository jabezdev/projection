import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { wrapSource } from './i18n-wrap.mjs';
import { fixFile } from './i18n-imports.mjs';
import { collect, placeholders, sourceFiles } from './i18n-keys.mjs';

const fits = (key, entry) => {
  const want = placeholders(key);
  const forms = [entry].flat();
  const last = forms[forms.length - 1];
  return placeholders(last) === want && forms.every(form => placeholders(form).split(',').filter(Boolean).every(name => want.split(',').includes(name)));
};

const [command, ...rest] = process.argv.slice(2);
const root = resolve('src');
const flags = rest.filter(arg => arg.startsWith('--'));
const targets = rest.filter(arg => !arg.startsWith('--'));
const pick = () => (targets.length ? targets.map(name => resolve(name)) : sourceFiles(root)).filter(path => /\.tsx$/.test(path));

function wrap() {
  const write = flags.includes('--write');
  let total = 0;
  for (const path of pick()) {
    const result = wrapSource(path, readFileSync(path, 'utf8'));
    total += result.count;
    for (const line of result.manual) console.log(`manual ${line.replace(`${resolve('.')}/`, '')}`);
    if (result.count) console.log(`${write ? 'wrapped' : 'would wrap'} ${result.count} in ${path.replace(`${resolve('.')}/`, '')}`);
    if (result.count && write) writeFileSync(path, result.text);
  }
  console.log(`${total} strings`);
}

async function report() {
  const codes = flags.filter(flag => flag.startsWith('--language=')).map(flag => flag.slice(11));
  const found = collect(root);
  let failed = false;
  for (const code of codes.length ? codes : ['tl']) {
    const file = resolve(`src/i18n/catalogs/${code}.ts`);
    if (!existsSync(file)) { console.log(`no catalog for ${code}`); failed = true; continue; }
    const catalog = (await import(`${pathToFileURL(file).href}?${Date.now()}`)).default;
    const missing = [...found.keys()].filter(key => !(key in catalog));
    const unused = Object.keys(catalog).filter(key => !found.has(key));
    const broken = Object.keys(catalog).filter(key => found.has(key) && !fits(key, catalog[key]));
    console.log(`${code}: ${found.size - missing.length} of ${found.size} translated, ${missing.length} missing, ${unused.length} unused, ${broken.length} with wrong placeholders`);
    if (flags.includes('--missing')) missing.forEach(key => console.log(`  missing ${JSON.stringify(key)} (${found.get(key).path.replace(`${resolve('.')}/`, '')}:${found.get(key).line})`));
    if (flags.includes('--unused')) unused.forEach(key => console.log(`  unused ${JSON.stringify(key)}`));
    broken.forEach(key => console.log(`  placeholders ${JSON.stringify(key)}`));
    if (broken.length) failed = true;
  }
  if (flags.includes('--strict') && failed) process.exit(1);
}

if (command === 'wrap') wrap();
else if (command === 'imports') sourceFiles(root).forEach(fixFile);
else if (command === 'report') await report();
else console.log('usage: node scripts/i18n.mjs wrap [--write] [files] | imports | report [--missing] [--unused] [--strict] [--language=tl]');
