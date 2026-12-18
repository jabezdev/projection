import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import ts from 'typescript';

const SKIP = [/\/demo\//, /\/i18n\/[^/]*\.tsx?$/, /\.test\./, /fixtures/, /\/i18n\/catalogs\//];

export function sourceFiles(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) out.push(...sourceFiles(path));
    else if (/\.tsx?$/.test(name) && !SKIP.some(pattern => pattern.test(path))) out.push(path);
  }
  return out;
}

const textOf = node => ts.isStringLiteralLike(node) ? node.text : null;

export function keysIn(path) {
  const file = ts.createSourceFile(path, readFileSync(path, 'utf8'), ts.ScriptTarget.Latest, true, path.endsWith('x') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const keys = [];
  const visit = node => {
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression)) {
      const name = node.expression.text;
      const args = node.arguments;
      const line = file.getLineAndCharacterOfPosition(node.getStart()).line + 1;
      if ((name === 't' || name === 'N_') && args[0]) {
        const text = textOf(args[0]);
        if (text !== null) keys.push({ key: text, line, plural: false });
      }
      if (name === 'tp' && args[2]) {
        const one = textOf(args[1]);
        const other = textOf(args[2]);
        if (other !== null) keys.push({ key: other, one, line, plural: true });
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
  return keys;
}

export function collect(dir) {
  const found = new Map();
  for (const path of sourceFiles(dir)) for (const entry of keysIn(path)) if (entry.key !== null) found.set(entry.key, { ...entry, path });
  return found;
}

export const placeholders = text => [...text.matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort().join(',');
