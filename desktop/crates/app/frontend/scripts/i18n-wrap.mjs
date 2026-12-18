import ts from 'typescript';
import { cleanJsxText, decode, hasLetter, literal } from './i18n-text.mjs';

const ATTRIBUTES = new Set(['title', 'aria-label', 'placeholder', 'alt', 'aria-description', 'aria-roledescription', 'aria-valuetext', 'label', 'description', 'hint', 'tooltip', 'empty', 'caption', 'heading', 'message']);

export function wrapSource(path, source, extraAttributes = []) {
  const attributes = new Set([...ATTRIBUTES, ...extraAttributes]);
  const file = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, path.endsWith('x') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const edits = [];
  const manual = [];
  const where = node => `${path}:${file.getLineAndCharacterOfPosition(node.getStart()).line + 1}`;
  const skipManual = (node, why) => manual.push(`${where(node)} ${why}: ${node.getText().slice(0, 100).replace(/\s+/g, ' ')}`);

  const containsJsx = node => { let found = false; const walk = n => { if (ts.isJsxElement(n) || ts.isJsxSelfClosingElement(n) || ts.isJsxFragment(n)) found = true; else ts.forEachChild(n, walk); }; walk(node); return found; };
  const containsText = node => { let found = false; const walk = n => { if (ts.isStringLiteralLike(n) || ts.isConditionalExpression(n) || ts.isTemplateExpression(n)) found = true; else ts.forEachChild(n, walk); }; walk(node); return found; };

  function placeholders(expressions, used = new Set()) {
    return expressions.map(expression => {
      let name = ts.isIdentifier(expression) ? expression.text : ts.isPropertyAccessExpression(expression) ? expression.name.text : 'v';
      let candidate = name;
      for (let i = 2; used.has(candidate); i += 1) candidate = `${name}${i}`;
      used.add(candidate);
      return [candidate, expression.getText()];
    });
  }

  const call = (template, pairs) => {
    const vars = pairs.map(([name, code]) => name === code ? name : `${name}: ${code}`).join(', ');
    return `t(${literal(template)}${vars ? `, { ${vars} }` : ''})`;
  };

  function wrapTemplate(node) {
    if (ts.isNoSubstitutionTemplateLiteral(node)) return hasLetter(node.text) ? `t(${literal(node.text)})` : null;
    const spans = node.templateSpans;
    if (spans.some(span => containsText(span.expression) || containsJsx(span.expression))) { skipManual(node, 'template with text inside'); return null; }
    const pairs = placeholders(spans.map(span => span.expression));
    let template = node.head.text;
    spans.forEach((span, index) => { template += `{${pairs[index][0]}}${span.literal.text}`; });
    if (!hasLetter(template.replace(/\{\w+\}/g, ''))) return null;
    return call(template, pairs);
  }

  function wrapLeaves(node) {
    if (ts.isParenthesizedExpression(node)) return wrapLeaves(node.expression);
    if (ts.isStringLiteral(node)) { if (hasLetter(node.text)) edits.push({ start: node.getStart(), end: node.end, text: `t(${literal(node.text)})` }); return; }
    if (ts.isNoSubstitutionTemplateLiteral(node) || ts.isTemplateExpression(node)) { const text = wrapTemplate(node); if (text) edits.push({ start: node.getStart(), end: node.end, text }); return; }
    if (ts.isConditionalExpression(node)) { wrapLeaves(node.whenTrue); wrapLeaves(node.whenFalse); return; }
    if (ts.isBinaryExpression(node)) {
      const kind = node.operatorToken.kind;
      if (kind === ts.SyntaxKind.AmpersandAmpersandToken) wrapLeaves(node.right);
      else if (kind === ts.SyntaxKind.BarBarToken || kind === ts.SyntaxKind.QuestionQuestionToken) { wrapLeaves(node.left); wrapLeaves(node.right); }
    }
  }

  function runs(children) {
    const out = [];
    let run = [];
    const flush = () => { if (run.some(child => ts.isJsxText(child) && hasLetter(child.text))) out.push(run); run = []; };
    for (const child of children) {
      const simple = ts.isJsxExpression(child) && child.expression && !ts.isStringLiteralLike(child.expression) && !ts.isTemplateExpression(child.expression) && !containsJsx(child.expression) && !containsText(child.expression);
      if (ts.isJsxText(child) || simple) run.push(child); else flush();
    }
    flush();
    return out;
  }

  function wrapRun(run) {
    const first = run[0];
    const last = run[run.length - 1];
    const expressions = run.filter(child => ts.isJsxExpression(child)).map(child => child.expression);
    const pairs = placeholders(expressions);
    let index = 0;
    let template = '';
    for (const child of run) {
      if (ts.isJsxText(child)) {
        const decoded = decode(cleanJsxText(child.text));
        if (decoded === null) { skipManual(child, 'unknown entity'); return; }
        template += decoded;
      } else template += `{${pairs[index++][0]}}`;
    }
    const lead = ts.isJsxText(first) ? first.text.match(/^\s*/)[0] : '';
    const trail = ts.isJsxText(last) ? last.text.match(/\s*$/)[0] : '';
    const core = template.trim();
    if (!hasLetter(core.replace(/\{\w+\}/g, ''))) return;
    edits.push({ start: first.pos, end: last.end, text: `${lead}{${call(core, pairs)}}${trail}` });
  }

  function visit(node) {
    if (ts.isJsxElement(node) || ts.isJsxFragment(node)) for (const run of runs(node.children)) wrapRun(run);
    if (ts.isJsxExpression(node) && node.expression && (ts.isJsxElement(node.parent) || ts.isJsxFragment(node.parent))) {
      const inRun = runs(node.parent.children).some(run => run.includes(node));
      if (!inRun) wrapLeaves(node.expression);
    }
    if (ts.isJsxAttribute(node) && attributes.has(node.name.getText()) && node.initializer) {
      const value = node.initializer;
      if (ts.isStringLiteral(value)) { if (hasLetter(value.text)) edits.push({ start: value.getStart(), end: value.end, text: `{t(${literal(value.text)})}` }); }
      else if (ts.isJsxExpression(value) && value.expression) wrapLeaves(value.expression);
    }
    ts.forEachChild(node, visit);
  }
  visit(file);

  const unique = [...new Map(edits.map(edit => [`${edit.start}:${edit.end}`, edit])).values()].sort((a, b) => b.start - a.start);
  let out = source;
  for (const edit of unique) out = out.slice(0, edit.start) + edit.text + out.slice(edit.end);
  if (unique.length) out = addImport(file, out, path);
  return { text: out, count: unique.length, manual };
}

function addImport(file, text, path) {
  if (/import\s*\{[^}]*\bt\b[^}]*\}\s*from\s*'[^']*i18n'/.test(text)) return text;
  const depth = path.split('/src/')[1].split('/').length - 1;
  const from = `${depth ? '../'.repeat(depth) : './'}i18n`;
  const imports = file.statements.filter(statement => ts.isImportDeclaration(statement));
  const line = `import { t } from '${from}';`;
  if (!imports.length) return `${line}\n${text}`;
  const at = imports[imports.length - 1].end;
  return text.slice(0, at) + `\n${line}` + text.slice(at);
}
