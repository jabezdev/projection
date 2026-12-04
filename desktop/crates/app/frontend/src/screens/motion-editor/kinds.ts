import type { LayerKind } from '../../api/motion';
import type { GlyphName } from './glyphs';

export const KIND_GLYPH: Record<LayerKind['kind'], GlyphName> = { text: 'text', shape: 'shape', solid: 'solid', image: 'image' };
