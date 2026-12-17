import type { SheetSong } from './chordSheet.ts';

export type SheetSize = 'small' | 'medium' | 'large';
const SIZES: Record<SheetSize, number> = { small: 11, medium: 13, large: 16 };

const escape = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

const css = (size: number) => `@page { margin: 14mm; }
* { box-sizing: border-box; }
body { margin: 0; padding: 16px 20px; color: #111; background: #fff; font: ${size}px/1.35 system-ui, sans-serif; }
.song { break-inside: avoid; margin: 0 0 22px; }
h1 { margin: 0; font-size: ${size * 1.7}px; }
.meta { margin: 2px 0 8px; color: #555; font-size: ${size * 0.95}px; }
.part { break-inside: avoid; margin: 0 0 10px; }
.label { margin: 0 0 2px; font-size: ${size * 0.85}px; font-weight: 700; letter-spacing: .08em; text-transform: uppercase; color: #444; }
.label small { font-weight: 400; text-transform: none; letter-spacing: 0; }
pre { margin: 0; font: ${size}px/1.3 ui-monospace, Consolas, "DejaVu Sans Mono", monospace; white-space: pre-wrap; }
.chords { font-weight: 700; color: #1a3d8f; }
.empty { color: #666; }`;

export function sheetHtml(songs: SheetSong[], size: SheetSize): string {
  const body = songs.map(song => `<section class="song"><h1>${escape(song.title)}</h1>${song.meta ? `<p class="meta">${escape(song.meta)}</p>` : ''}${song.parts.map(part => `<div class="part"><p class="label">${escape(part.label)}${part.repeat ? ' <small>(repeat)</small>' : ''}</p>${part.lines.map(line => `${line.chords ? `<pre class="chords">${escape(line.chords)}</pre>` : ''}<pre>${escape(line.lyric) || ' '}</pre>`).join('')}</div>`).join('')}</section>`).join('');
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Chord sheet</title><style>${css(SIZES[size])}</style></head><body>${body || '<p class="empty">No songs in this service.</p>'}</body></html>`;
}
