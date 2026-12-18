import { readFileSync } from 'node:fs';
import ts from 'typescript';
import { hasLetter } from './i18n-text.mjs';

const CALLS = new Set(['t', 'tp', 'N_', 'invoke', 'invokeBytes', 'listen', 'emit', 'require', 'querySelector', 'querySelectorAll', 'getElementById', 'matchMedia', 'addEventListener', 'removeEventListener', 'getItem', 'setItem', 'removeItem', 'createElement', 'getAttribute', 'setAttribute']);

const looksLikeText = text => hasLetter(text) && (/\s/.test(text.trim()) || /^[A-Z][a-z]/.test(text)) && !/^[\w.-]+\.(png|jpg|svg|json|ts|tsx|css|mp4)$/.test(text) && !/^(https?:|\/|#|\.|data:)/.test(text) && !/^[a-z]+(-[a-z]+)+$/.test(text);

export function literalsIn(path) {
  const file = ts.createSourceFile(path, readFileSync(path, 'utf8'), ts.ScriptTarget.Latest, true, path.endsWith('x') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const found = [];
  const skip = node => {
    const parent = node.parent;
    if (!parent) return false;
    if (ts.isImportDeclaration(parent) || ts.isExportDeclaration(parent) || ts.isLiteralTypeNode(parent) || ts.isCaseClause(parent) || ts.isImportTypeNode(parent)) return true;
    if (ts.isPropertyAssignment(parent) && parent.name === node) return true;
    if (ts.isElementAccessExpression(parent) && parent.argumentExpression === node) return true;
    if (ts.isJsxAttribute(parent)) return true;
    if (ts.isBinaryExpression(parent) && [ts.SyntaxKind.EqualsEqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsEqualsToken, ts.SyntaxKind.EqualsEqualsToken].includes(parent.operatorToken.kind)) return true;
    if (ts.isCallExpression(parent) && ts.isIdentifier(parent.expression) && CALLS.has(parent.expression.text)) return true;
    if (ts.isCallExpression(parent) && ts.isPropertyAccessExpression(parent.expression) && /^(includes|startsWith|endsWith|test|match|split|replace|replaceAll|add|has|get|set|delete|join|indexOf|dispatchEvent|toLocaleString|toLocaleDateString|toLocaleTimeString|getAttribute|setAttribute|querySelector|closest|contains|toggle|remove|setProperty|getPropertyValue|padStart|padEnd|repeat|log|warn|error|debug)$/.test(parent.expression.name.text)) return true;
    return false;
  };
  const visit = node => {
    if ((ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) && !skip(node) && looksLikeText(node.text)) {
      found.push({ line: file.getLineAndCharacterOfPosition(node.getStart()).line + 1, text: node.text.slice(0, 120) });
    } else if (ts.isTemplateExpression(node) && !skip(node) && looksLikeText(node.head.text + node.templateSpans.map(span => span.literal.text).join(' '))) {
      found.push({ line: file.getLineAndCharacterOfPosition(node.getStart()).line + 1, text: node.getText().slice(0, 120) });
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
  return found;
}
