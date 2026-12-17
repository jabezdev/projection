export type Vec2 = [number, number];
export type Color = [number, number, number, number];
export type Ease = { type: 'linear' } | { type: 'hold' } | { type: 'bezier'; outX: number; outY: number; inX: number; inY: number };
export type Keyframe<T> = { t: number; value: T; ease?: Ease };
export type Prop<T> = T | Keyframe<T>[];
export type Region = 'in' | 'hold' | 'out' | 'update';

export type PathPoint = { pos: Vec2; inTangent?: Vec2; outTangent?: Vec2 };
export type ShapePath =
  | { type: 'rect'; w: number; h: number; radius?: number }
  | { type: 'ellipse'; w: number; h: number }
  | { type: 'path'; points: PathPoint[]; closed?: boolean };

export type TextAlign = 'left' | 'center' | 'right';
export type BlendMode = 'normal' | 'add' | 'screen' | 'multiply' | 'overlay';
export type MatteMode = 'alpha' | 'alphaInverted' | 'luma' | 'lumaInverted';
export type Matte = { layer: string; mode: MatteMode };

export type Transform = { anchor: Prop<Vec2>; position: Prop<Vec2>; scale: Prop<Vec2>; rotation: Prop<number>; opacity: Prop<number>; skew: Prop<number> };

export type LayerKind =
  | { kind: 'text'; field: string; font: string; size: number; weight: number; italic?: boolean; color: Prop<Color>; align?: TextAlign; vertical?: 'top' | 'middle' | 'bottom'; lineHeight?: number; tracking?: Prop<number>; boxWidth?: number }
  | { kind: 'shape'; path: ShapePath; fill: Prop<Color> }
  | { kind: 'solid'; color: Prop<Color>; w: number; h: number }
  | { kind: 'image'; src: string; w?: number; h?: number; fit?: 'contain' | 'cover' | 'stretch' };

export type RangeBasis = 'chars' | 'charsNoSpaces' | 'words' | 'lines';
export type SelectorShape = 'square' | 'rampUp' | 'rampDown' | 'triangle' | 'round' | 'smooth';
export type RangeSelector = {
  basis: RangeBasis; start: Prop<number>; end: Prop<number>; offset: Prop<number>; shape: SelectorShape;
  easeHigh: number; easeLow: number; amount: Prop<number>; randomize: boolean; seed: number;
};
export type AnimatorProps = {
  position?: Prop<Vec2>; scale?: Prop<Vec2>; rotation?: Prop<number>; opacity?: Prop<number>;
  fill?: Prop<Color>; strokeWidth?: Prop<number>; tracking?: Prop<number>; blur?: Prop<number>;
};
export type TextAnimator = { name: string; selector: RangeSelector; props: AnimatorProps };

export type Effect =
  | { type: 'glow'; radius: Prop<number>; intensity: Prop<number>; color: Prop<Color> }
  | { type: 'blur'; radius: Prop<number> }
  | { type: 'dropShadow'; offset: Prop<Vec2>; radius: Prop<number>; color: Prop<Color>; opacity: Prop<number> }
  | { type: 'stroke'; width: Prop<number>; color: Prop<Color> }
  | { type: 'gradientFill'; from: Prop<Color>; to: Prop<Color>; angle: Prop<number> }
  | { type: 'tint'; color: Prop<Color>; amount: Prop<number> };
export type Mask = { path: ShapePath; feather?: Prop<number>; inverted?: boolean; opacity?: Prop<number> };

export type Layer = {
  id: string; name: string; kind: LayerKind; parent?: string; inPoint: number; outPoint: number; hidden?: boolean;
  transform?: Transform; animators?: TextAnimator[]; effects?: Effect[]; masks?: Mask[];
  matte?: Matte; blend?: BlendMode; motionBlur?: boolean;
};
export type FieldDef = { key: string; label: string; default?: string; fixed?: boolean };
export type MotionTemplate = {
  id: string; name: string; width: number; height: number; fps: number;
  durationIn: number; durationOut: number; durationUpdate?: number; fields?: FieldDef[]; layers?: Layer[];
};
export type Theme = { id: string; name: string; motion?: MotionTemplate; layout?: import('./layout').Layout };
export type MotionState = { theme_id: string | null; cue_id?: string; item_id?: string; region: Region; region_started_ms: number; out_at_ms?: number; fields: Record<string, string>; effects?: import('./models').CueEffects };
export type MotionCommand = { type: 'save_theme'; payload: { theme: Theme } } | { type: 'delete_theme'; payload: { theme_id: string } } | { type: 'show_emphasis'; payload: { item_id: string; cue_id: string } } | { type: 'hide_emphasis' };
