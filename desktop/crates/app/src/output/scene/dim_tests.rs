use protocol::model::Service;
use render_engine::MediaSource;
use protocol::{Background, BackgroundKind, LiveService, OutputConfig, ProgramState, SessionItem, SessionItemKind, VideoOptions};

use super::*;

fn service(kind: SessionItemKind) -> LiveService {
    let item = SessionItem { id: "1".into(), title: None, kind, song: None, background: None };
    LiveService { service: Service { id: "s".into(), scheduled_at_ms: 0, title: "Service".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }, items: vec![item] }
}

fn program() -> ProgramState {
    ProgramState { active_item_id: Some("1".into()), background: Some(Background { kind: BackgroundKind::Image, path: "/bg/hills.png".into() }), ..Default::default() }
}

#[test]
fn words_dim_the_background_by_the_configured_amount() {
    let live = service(SessionItemKind::text(vec!["Amazing grace".into()]));
    let config = OutputConfig { background_dim: 40.0, ..Default::default() };
    let scene = main_scene(&config, &program(), Some(&live), None, &[]);
    assert!((scene.background_dim - 0.4).abs() < 1e-6);
}

#[test]
fn dim_never_goes_past_eighty_percent() {
    let live = service(SessionItemKind::text(vec!["Amazing grace".into()]));
    let config = OutputConfig { background_dim: 100.0, ..Default::default() };
    assert!((main_scene(&config, &program(), Some(&live), None, &[]).background_dim - 0.8).abs() < 1e-6);
}

#[test]
fn images_shown_as_items_are_never_dimmed() {
    let live = service(SessionItemKind::Image { path: "/bg/hills.png".into(), options: VideoOptions::default() });
    let config = OutputConfig { background_dim: 40.0, ..Default::default() };
    assert_eq!(main_scene(&config, &program(), Some(&live), None, &[]).background_dim, 0.0);
}

#[test]
fn words_blur_picture_backgrounds_but_never_pictures_shown_on_their_own() {
    let words = service(SessionItemKind::text(vec!["Amazing grace".into()]));
    let config = OutputConfig { background_blur: 40.0, ..Default::default() };
    let source = main_scene(&config, &program(), Some(&words), None, &[]).background.unwrap().source;
    assert_eq!(source, MediaSource::Image(render_engine::blurred_image("/bg/hills.png", 40)));
    let picture = service(SessionItemKind::Image { path: "/bg/hills.png".into(), options: VideoOptions::default() });
    let source = main_scene(&config, &program(), Some(&picture), None, &[]).background.unwrap().source;
    assert_eq!(source, MediaSource::Image("/bg/hills.png".into()));
}

#[test]
fn no_blur_leaves_the_path_alone() {
    let words = service(SessionItemKind::text(vec!["Amazing grace".into()]));
    let source = main_scene(&OutputConfig::default(), &program(), Some(&words), None, &[]).background.unwrap().source;
    assert_eq!(source, MediaSource::Image("/bg/hills.png".into()));
}

#[test]
fn blur_fill_mode_passes_through_from_settings_and_per_item_options() {
    let picture = service(SessionItemKind::Image { path: "/bg/flyer.png".into(), options: VideoOptions::default() });
    let config = OutputConfig { background_fit: protocol::BackgroundFit::BlurFill, ..Default::default() };
    assert_eq!(main_scene(&config, &program(), Some(&picture), None, &[]).background.unwrap().fit, render_engine::Fit::BlurFill);

    let per_item = service(SessionItemKind::Image {
        path: "/bg/flyer.png".into(),
        options: VideoOptions { fit: Some(protocol::MediaFit::BlurFill), ..Default::default() },
    });
    assert_eq!(main_scene(&OutputConfig::default(), &program(), Some(&per_item), None, &[]).background.unwrap().fit, render_engine::Fit::BlurFill);
}
