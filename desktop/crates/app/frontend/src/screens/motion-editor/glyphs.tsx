import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Diamond, Ellipsis, Eye, EyeOff, Image, Pause, Play, Plus, Redo2, Repeat, Shapes, Square, Trash2, Type, Undo2, X, type LucideIcon } from 'lucide-react';

const glyphs = {
  down: ChevronDown, left: ChevronLeft, right: ChevronRight, up: ChevronUp, key: Diamond, more: Ellipsis,
  eye: Eye, eyeOff: EyeOff, image: Image, pause: Pause, play: Play, plus: Plus, redo: Redo2, loop: Repeat,
  shape: Shapes, solid: Square, trash: Trash2, text: Type, undo: Undo2, close: X,
} satisfies Record<string, LucideIcon>;

export type GlyphName = keyof typeof glyphs;

export function Glyph({ name, filled = false, size = 14 }: { name: GlyphName; filled?: boolean; size?: number }) {
  const G = glyphs[name];
  return <G width={size} height={size} strokeWidth={1.75} fill={filled ? 'currentColor' : 'none'} aria-hidden="true"/>;
}
