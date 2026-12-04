use super::shared::Shared;
use super::targets::Target;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeBlend {
    Normal,
    Add,
    Screen,
    Multiply,
    Overlay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatteMode {
    Alpha,
    AlphaInverted,
    Luma,
    LumaInverted,
}

pub struct CompositeParams<'a> {
    pub transform: [f32; 6],
    pub opacity: f32,
    pub blend: CompositeBlend,
    pub matte: Option<(&'a wgpu::TextureView, MatteMode)>,
    pub mask: Option<&'a wgpu::TextureView>,
}

impl CompositeParams<'_> {
    pub const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

    pub fn new() -> Self {
        Self { transform: Self::IDENTITY, opacity: 1.0, blend: CompositeBlend::Normal, matte: None, mask: None }
    }
}

impl Default for CompositeParams<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn factor(src: wgpu::BlendFactor, dst: wgpu::BlendFactor) -> wgpu::BlendComponent {
    wgpu::BlendComponent { src_factor: src, dst_factor: dst, operation: wgpu::BlendOperation::Add }
}

fn state(color: wgpu::BlendComponent) -> Option<wgpu::BlendState> {
    Some(wgpu::BlendState { color, alpha: factor(wgpu::BlendFactor::One, wgpu::BlendFactor::OneMinusSrcAlpha) })
}

pub struct Blend {
    pipelines: [wgpu::RenderPipeline; 5],
}

impl Blend {
    pub fn new(shared: &Shared) -> Self {
        use wgpu::BlendFactor as F;
        let module = shared.module(&[include_str!("common.wgsl"), include_str!("blend.wgsl")]);
        let make = |blend| shared.pipeline(&module, "vs_quad", "fs_blend", blend);
        Self {
            pipelines: [
                make(state(factor(F::One, F::OneMinusSrcAlpha))),
                make(state(factor(F::One, F::One))),
                make(state(factor(F::One, F::OneMinusSrc))),
                make(state(factor(F::Dst, F::OneMinusSrcAlpha))),
                make(None),
            ],
        }
    }

    pub fn draw(&self, shared: &mut Shared, encoder: &mut wgpu::CommandEncoder, src: &Target, dst: &wgpu::TextureView, dst_size: (u32, u32), area: Option<[u32; 4]>, dst_copy: Option<&wgpu::TextureView>, params: &CompositeParams) {
        let mode = params.blend as u32;
        let t = params.transform;
        let (matte_mode, has_matte) = match params.matte {
            Some((_, m)) => (m as u32 as f32, 1.0),
            None => (0.0, 0.0),
        };
        let at = shared.push(&[
            [t[0], t[1], t[2], t[3]],
            [t[4], t[5], src.size.0 as f32, src.size.1 as f32],
            [dst_size.0 as f32, dst_size.1 as f32, params.opacity, mode as f32],
            [matte_mode, has_matte, if params.mask.is_some() { 1.0 } else { 0.0 }, 0.0],
        ]);
        let tex = [Some(&src.view), dst_copy, params.matte.map(|m| m.0), params.mask];
        shared.run_in(encoder, &self.pipelines[mode as usize], dst, area, false, at, tex, 6);
    }
}
