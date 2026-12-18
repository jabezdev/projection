import type { CSSProperties } from 'react';
import { withOpacity } from '../output/preview';
import type { OutputConfig } from '../output/outputState';

type Band = { paragraph?: CSSProperties; span?: CSSProperties };

export function bandStyle(c: OutputConfig): Band {
  if (c.bandMode === 'off') return {};
  const background = withOpacity(c.bandColor, c.bandOpacity);
  const pad = `${c.bandPadding / 100}em`;
  if (c.bandMode === 'line') return { span: { background, padding: `0 ${pad}`, WebkitBoxDecorationBreak: 'clone', boxDecorationBreak: 'clone' } };
  if (c.bandMode === 'full') return { paragraph: { background } };
  return { paragraph: { background, padding: `0 ${pad}`, width: 'fit-content', marginLeft: c.align === 'left' ? 0 : 'auto', marginRight: c.align === 'right' ? 0 : 'auto' } };
}
