mod animator;
mod effect;
mod layer;
mod prop;
mod shape;
mod template;

pub use animator::{AnimatorProps, RangeBasis, RangeSelector, SelectorShape, TextAnimator};
pub use effect::{Effect, Mask};
pub use layer::{BlendMode, ImageFit, Layer, LayerKind, Matte, MatteMode, TextAlign, TextVertical, Transform};
pub use prop::{Color, Ease, Keyframe, Prop, Vec2};
pub use shape::{PathPoint, ShapePath};
pub use template::{FieldDef, MotionTemplate, Region};
