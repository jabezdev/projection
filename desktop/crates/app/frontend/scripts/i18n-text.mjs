const ENTITIES = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ', hellip: '…', mdash: '—', ndash: '–', rarr: '→', larr: '←' };

export const hasLetter = text => /\p{L}/u.test(text);

export function decode(text) {
  let bad = false;
  const out = text.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (whole, name) => {
    if (name[0] === '#') return String.fromCodePoint(name[1].toLowerCase() === 'x' ? parseInt(name.slice(2), 16) : Number(name.slice(1)));
    if (name in ENTITIES) return ENTITIES[name];
    bad = true;
    return whole;
  });
  return bad ? null : out;
}

export function cleanJsxText(raw) {
  const lines = raw.split(/\r\n|\n|\r/);
  const last = lines.length - 1;
  const kept = [];
  lines.forEach((line, index) => {
    let value = line.replace(/\t/g, ' ');
    if (index !== 0) value = value.replace(/^ +/, '');
    if (index !== last) value = value.replace(/ +$/, '');
    if (value) kept.push(value);
  });
  return kept.join(' ');
}

export const literal = text => JSON.stringify(text);
