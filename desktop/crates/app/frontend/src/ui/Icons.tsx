import { Palette, Eraser, ImageOff, LayoutGrid, MessageSquareOff, Rows3, Snowflake, TypeOutline, Undo, VolumeOff, BookOpen, MessageSquare, Timer, Type, ChevronRight, Cloud, CloudOff, LayoutList, Ellipsis, Undo2, Redo2, Copy, Search, Upload, Trash2, ScreenShare, ChevronDown, Monitor, MonitorOff, RemoveFormatting, ChevronUp, Film, GripVertical, Image, Library, MonitorPlay, Music, Pause, Pencil, Play, Plus, Settings, Square, Volume2, VolumeX, X, type LucideIcon } from 'lucide-react';

const icons = {
  settings: Settings,
  play: Play,
  pause: Pause,
  volume: Volume2,
  mute: VolumeX,
  edit: Pencil,
  chevron: ChevronDown,
  grip: GripVertical,
  logo: Image,
  black: Square,
  clear: RemoveFormatting,
  live: MonitorPlay,
  video: Film,
  library: Library,
  plus: Plus,
  audio: Music,
  up: ChevronUp,
  down: ChevronDown,
  close: X,
  capture: ScreenShare,
  screen: Monitor,
  copy: Copy,
  more: Ellipsis,
  search: Search,
  import: Upload,
  trash: Trash2,
  'screen-off': MonitorOff,
  undo: Undo2,
  redo: Redo2,
  right: ChevronRight,
  cloud: Cloud,
  'cloud-off': CloudOff,
  template: LayoutList,
  bible: BookOpen,
  timer: Timer,
  stop: Square,
  message: MessageSquare,
  text: Type,
  freeze: Snowflake,
  'clear-all': Eraser,
  'clear-slide': TypeOutline,
  'clear-background': ImageOff,
  'clear-audio': VolumeOff,
  'clear-messages': MessageSquareOff,
  restore: Undo,
  grid: LayoutGrid,
  stream: Rows3,
  theme: Palette,
} satisfies Record<string, LucideIcon>;

export type IconName = keyof typeof icons;

export function Icon({ name, className = '' }: { name: IconName; className?: string }) {
  const Glyph = icons[name];
  return <Glyph className={`ui-icon ${className}`} strokeWidth={1.6} fill={name === 'black' ? 'currentColor' : 'none'} aria-hidden="true"/>;
}
