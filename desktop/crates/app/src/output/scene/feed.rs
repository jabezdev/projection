use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crossbeam::channel::{unbounded, Receiver, Sender};
use protocol::{EngineSnapshot, OutputConfig, OutputKind, OutputsConfig, OverlaysConfig, ProgramState};
use render_engine::{ConfidenceScene, MainScene, Scene};

use crate::library::fit::Fitter;

use super::*;

#[derive(Clone)]
pub struct SceneFeed {
    pub(super) refresh: Sender<()>,
}

impl SceneFeed {
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        snapshot: Arc<RwLock<EngineSnapshot>>,
        config: impl Fn() -> OutputConfig + Send + 'static,
        outputs: impl Fn() -> OutputsConfig + Send + 'static,
        overlays: impl Fn() -> OverlaysConfig + Send + 'static,
        sizes: impl Fn(&str) -> (u32, u32) + Send + 'static,
        fitter: Arc<Fitter>,
        apply: impl Fn(Vec<(String, Scene)>, &MediaPlan, u32) + Send + 'static,
    ) -> anyhow::Result<Self> {
        let (refresh, requests) = unbounded();
        std::thread::Builder::new()
            .name("scene-feed".into())
            .spawn(move || run(&requests, &snapshot, config, outputs, overlays, sizes, &fitter, apply))?;
        let feed = Self { refresh };
        feed.refresh();
        Ok(feed)
    }

    pub fn refresh(&self) {
        let _ = self.refresh.send(());
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    requests: &Receiver<()>,
    snapshot: &RwLock<EngineSnapshot>,
    config: impl Fn() -> OutputConfig,
    outputs: impl Fn() -> OutputsConfig,
    overlays: impl Fn() -> OverlaysConfig,
    sizes: impl Fn(&str) -> (u32, u32),
    fitter: &Fitter,
    apply: impl Fn(Vec<(String, Scene)>, &MediaPlan, u32),
) {
    let mut last_scenes: HashMap<String, Scene> = HashMap::new();
    let mut last_plan: Option<MediaPlan> = None;
    let mut last_sub_steps: u32 = 1;
    let mut held: Option<HashMap<String, Scene>> = None;
    while requests.recv().is_ok() {
        while requests.try_recv().is_ok() {}
        let config = config();
        let outputs_cfg = outputs();
        let overlays_cfg = overlays();
        let (built, plan, max_sub_steps) = {
            let state = snapshot.read().expect("snapshot poisoned");
            let (program, project, playback) = (&state.program_state, state.service.as_ref(), state.playback.as_ref());
            let mut next_scenes = HashMap::with_capacity(outputs_cfg.outputs.len());
            let mut max_sub_steps = 1u32;
            for output in &outputs_cfg.outputs {
                let scene = match output.kind {
                    OutputKind::Stage => Scene::Confidence(output_confidence_scene(&config, output, program, project, playback)),
                    OutputKind::Audience | OutputKind::LowerThird => {
                        let size = sizes(&output.id);
                        let (main, sub_steps) = output_main_scene_with_overlays(&config, &overlays_cfg, output, size, Some(fitter), program, project, playback, &state.themes);
                        max_sub_steps = max_sub_steps.max(sub_steps);
                        Scene::Main(main)
                    }
                };
                next_scenes.insert(output.id.clone(), scene);
            }
            let effective = hold_all(&mut held, program, next_scenes);
            let mains: Vec<MainScene> = effective
                .values()
                .filter_map(|s| match s {
                    Scene::Main(m) => Some(m.clone()),
                    Scene::Confidence(_) => None,
                })
                .collect();
            let mut plan = media_plan_for_scenes(&config, &mains, program, project, playback);
            extend_media_plan_for_overlays(&mut plan, &overlays_cfg, program);
            (effective, plan, max_sub_steps)
        };
        let mut changed = Vec::new();
        for (id, scene) in &built {
            if last_scenes.get(id) != Some(scene) {
                changed.push((id.clone(), scene.clone()));
            }
        }
        if changed.is_empty() && last_plan.as_ref() == Some(&plan) && last_sub_steps == max_sub_steps {
            continue;
        }
        apply(changed, &plan, max_sub_steps);
        last_scenes = built;
        last_plan = Some(plan);
        last_sub_steps = max_sub_steps;
    }
}

pub(super) fn hold_all(held: &mut Option<HashMap<String, Scene>>, program: &ProgramState, current: HashMap<String, Scene>) -> HashMap<String, Scene> {
    if !program.frozen {
        *held = None;
        return current;
    }
    let frozen = held.get_or_insert(current);
    frozen
        .iter()
        .map(|(id, scene)| {
            let updated = match scene {
                Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { stage: stage_overlay(program), ..c.clone() }),
                Scene::Main(m) => Scene::Main(m.clone()),
            };
            (id.clone(), updated)
        })
        .collect()
}

#[cfg(test)]
pub(super) fn hold(held: &mut Option<(MainScene, ConfidenceScene)>, program: &ProgramState, main: MainScene, confidence: ConfidenceScene) -> (MainScene, ConfidenceScene) {
    if !program.frozen {
        *held = None;
        return (main, confidence);
    }
    let (main, confidence) = held.get_or_insert((main, confidence)).clone();
    (main, ConfidenceScene { stage: stage_overlay(program), ..confidence })
}
