use std::collections::HashMap;

use chrono::{Datelike, Local};
use motion::Region;
use protocol::model::{compile_layout, expand, program_vars, timer_vars, tokens_in, ElementContent, Layout, LayoutKind, Theme, TimerTone, Vars};
use protocol::{DisplayMode, LiveService, MotionState, OutputConfig, ProgramState, SessionItem, SessionItemKind};
use render_engine::{MotionSceneInput, PhaseEffect, PhaseEffects};

pub struct Context<'a> {
    pub config: &'a OutputConfig,
    pub program: &'a ProgramState,
    pub service: Option<&'a LiveService>,
    pub themes: &'a [Theme],
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn warn_ms(config: &OutputConfig) -> i64 {
    (config.confidence_timer_warn.max(0.0) * 60_000.0) as i64
}

pub fn clock_vars() -> Vars {
    let now = Local::now();
    let mut vars = Vars::new();
    vars.insert("date".into(), now.format("%B %-d, %Y").to_string());
    vars.insert("service.date".into(), now.format("%A, %B %-d").to_string());
    vars.insert("time".into(), now.format("%-I:%M %p").to_string());
    vars.insert("time.24".into(), now.format("%H:%M").to_string());
    vars.insert("time.seconds".into(), now.format("%-I:%M:%S %p").to_string());
    vars.insert("weekday".into(), now.format("%A").to_string());
    vars.insert("year".into(), now.year().to_string());
    vars
}

pub fn vars_for(ctx: &Context, layout: Option<&Layout>) -> Vars {
    let mut vars = clock_vars();
    if let Some(layout) = layout {
        vars.extend(layout.variables.clone());
    }
    vars.extend(program_vars(ctx.program, ctx.service));
    timer_vars(&mut vars, ctx.program.stage.timer.as_ref(), now_ms(), warn_ms(ctx.config));
    vars
}

fn timer_tone(ctx: &Context) -> Option<TimerTone> {
    ctx.program.stage.timer.as_ref().map(|t| protocol::model::timer_view(t, now_ms(), warn_ms(ctx.config)).tone)
}

fn uses(layout: &Layout, wanted: &[&str]) -> bool {
    layout.elements.iter().filter(|e| !e.hidden).any(|e| match &e.content {
        ElementContent::Text { text, .. } => tokens_in(text).iter().any(|t| wanted.contains(&t.as_str())),
        _ => false,
    })
}

pub(super) fn tinted(layout: &Layout, tone: Option<TimerTone>) -> Layout {
    let color = match tone {
        Some(TimerTone::Warn) => "#ff8a1f",
        Some(TimerTone::Over) => "#d7263d",
        _ => return layout.clone(),
    };
    let mut layout = layout.clone();
    for element in &mut layout.elements {
        if matches!(&element.content, ElementContent::Text { text, .. } if uses_timer(text)) {
            element.style.insert("color".into(), color.into());
        }
    }
    layout
}

fn uses_timer(text: &str) -> bool {
    tokens_in(text).iter().any(|t| t == "timer" || t == "timer.label")
}

fn with_images(layout: &Layout, vars: &Vars) -> Layout {
    let mut layout = layout.clone();
    for element in &mut layout.elements {
        if let ElementContent::Image { path, .. } = &mut element.content {
            if path.contains('{') {
                *path = expand(path, vars);
                element.hidden |= path.is_empty();
            }
        }
    }
    layout
}

fn stage_layout<'a>(ctx: &'a Context) -> Option<(&'a Theme, &'a Layout)> {
    let id = ctx.config.stage_layout.trim();
    let theme = ctx.themes.iter().find(|t| t.id == id && t.layout.as_ref().is_some_and(|l| l.kind == LayoutKind::Stage))?;
    Some((theme, theme.layout.as_ref()?))
}

pub fn stage_refresh(ctx: &Context) -> Option<std::time::Duration> {
    let (_, layout) = stage_layout(ctx)?;
    let timer_runs = ctx.program.stage.timer.is_some_and(|t| t.running_since_ms.is_some());
    let seconds = uses(layout, &["time.seconds"]) || (timer_runs && uses(layout, &["timer", "timer.label"]));
    Some(std::time::Duration::from_secs(if seconds { 1 } else { 15 }))
}

pub fn expand_fields(fields: &mut HashMap<String, String>, vars: &Vars) {
    for value in fields.values_mut() {
        if value.contains('{') {
            *value = expand(value, vars);
        }
    }
}

fn motion_effects(state: &MotionState) -> PhaseEffects {
    let Some(e) = state.effects.as_ref() else { return PhaseEffects::default() };
    let phase = |effect: Option<&protocol::model::CueEffect>| effect.map(|e| PhaseEffect { kind: e.kind.clone(), secs: e.ms as f32 / 1000.0 });
    PhaseEffects { enter: phase(e.enter.as_ref()), hold: phase(e.hold.as_ref()), out: phase(e.out.as_ref()) }
}

fn defaults(template: &motion::MotionTemplate) -> HashMap<String, String> {
    template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect()
}

pub fn graphic_input(ctx: &Context, state: &MotionState) -> Option<MotionSceneInput> {
    if ctx.program.cleared.graphics || matches!(ctx.program.display, DisplayMode::Black | DisplayMode::Logo) {
        return None;
    }
    let theme = ctx.themes.iter().find(|t| Some(t.id.as_str()) == state.theme_id.as_deref())?;
    let layout = theme.layout.as_ref();
    let template = match layout {
        Some(layout) => compile_layout(ctx.config, layout, &theme.id, &theme.name),
        None => theme.motion.clone()?,
    };
    let mut fields = defaults(&template);
    fields.extend(state.fields.iter().map(|(k, v)| (k.clone(), v.clone())));
    expand_fields(&mut fields, &vars_for(ctx, layout));
    Some(MotionSceneInput { template, region: state.region, region_started_ms: state.region_started_ms, preview_time: None, fields, out_at_ms: state.out_at_ms, effects: motion_effects(state) })
}

pub fn stage_input(ctx: &Context) -> Option<MotionSceneInput> {
    let (theme, layout) = stage_layout(ctx)?;
    let vars = vars_for(ctx, Some(layout));
    let layout = with_images(&tinted(layout, timer_tone(ctx)), &vars);
    let template = compile_layout(ctx.config, &layout, &theme.id, &theme.name);
    let mut fields = defaults(&template);
    expand_fields(&mut fields, &vars);
    Some(MotionSceneInput { template, region: Region::Hold, region_started_ms: 0, preview_time: None, fields, out_at_ms: None, effects: PhaseEffects::default() })
}

pub fn has_slide_layout(item: Option<&SessionItem>) -> bool {
    item.is_some_and(|i| i.layout.is_some() && matches!(i.kind, SessionItemKind::Text { .. }))
}

pub fn slide_input(ctx: &Context, item: &SessionItem) -> Option<MotionSceneInput> {
    let layout = item.layout.as_ref()?.for_step(ctx.program.active_step_index);
    let template = compile_layout(ctx.config, &layout, &format!("slide:{}", item.id), item.title.as_deref().unwrap_or("Slide"));
    let mut fields = defaults(&template);
    if let Some(key) = layout.primary_field() {
        fields.insert(key.to_string(), ctx.program.active_text.clone());
    }
    expand_fields(&mut fields, &vars_for(ctx, Some(&layout)));
    Some(MotionSceneInput { template, region: Region::In, region_started_ms: ctx.program.slide_started_ms, preview_time: None, fields, out_at_ms: None, effects: PhaseEffects::default() })
}
