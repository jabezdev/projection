use std::path::PathBuf;
use std::time::{Duration, Instant};

use render_engine::{
    css_color, Capture, ConfidenceGroup, ConfidenceScene, Display, LyricStyle, MainScene, MediaLayer, MediaSource, OutputRole, FramePixels, PixelFrame, Scene,
    Shadow, ShaderSpec, StageClock, StageOverlay, Stroke, TextAlign, VideoKey, Vertical,
};

fn gradient(width: u32, height: u32) -> Vec<u8> {
    (0..height).flat_map(|y| (0..width).flat_map(move |x| [(x * 255 / width) as u8, (y * 255 / height) as u8, 160, 255])).collect()
}

fn gradient_png() -> String {
    let path: PathBuf = std::env::temp_dir().join("magi-parity-gradient.png");
    image::save_buffer(&path, &gradient(320, 180), 320, 180, image::ColorType::Rgba8).expect("write gradient");
    path.to_string_lossy().into_owned()
}

struct StillFrame(Vec<u8>);

impl PixelFrame for StillFrame {
    fn id(&self) -> u64 {
        1
    }
    fn size(&self) -> (u32, u32) {
        (640, 360)
    }
    fn pixels(&self) -> FramePixels<'_> {
        FramePixels::Rgba { data: &self.0, stride: 640 * 4 }
    }
}

const VIDEO: VideoKey = VideoKey::Session(1);

fn group(key: &str, code: &str, title: &str, color: &str, lines: &[&str]) -> ConfidenceGroup {
    let item = key.split('-').next().unwrap_or(key);
    ConfidenceGroup {
        key: key.into(),
        item: item.into(),
        code: code.into(),
        title: title.into(),
        color: css_color(color, [1.0; 4]),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        media: !key.contains('-'),
    }
}

fn scene(name: &str) -> Scene {
    let text = "Amazing grace how sweet the sound\nThat saved a wretch like me".to_string();
    match name {
        "proj-default" => Scene::Main(MainScene { text, transition_ms: 250.0, ..Default::default() }),
        "proj-credit" => Scene::Main(MainScene {
            text,
            credit: "John Newton, Edwin Excell. Public Domain. CCLI Song #22025. CCLI License #123456.".into(),
            background: Some(MediaLayer { source: MediaSource::Image(gradient_png()), fit: render_engine::Fit::Cover }),
            transition_ms: 250.0,
            ..Default::default()
        }),
        "proj-styled" => Scene::Main(MainScene {
            text,
            transition_ms: 250.0,
            style: LyricStyle {
                font: "Liberation Serif".into(),
                size: 5.0,
                weight: 400,
                italic: true,
                caps: true,
                color: css_color("#ffe08a", [1.0; 4]),
                align: TextAlign::Left,
                vertical: Vertical::Center,
                margin_x: 8.0,
                margin_y: 6.0,
                line_height: 1.5,
                letter_spacing: 8.0,
                border: 6.0,
                border_color: css_color("#47c6bd", [1.0; 4]),
                box_color: [0x20 as f32 / 255.0, 0x30 as f32 / 255.0, 0x40 as f32 / 255.0, 0.6],
                ..LyricStyle::default()
            },
            ..Default::default()
        }),
        "proj-effects" => Scene::Main(MainScene {
            text,
            background: Some(MediaLayer { source: MediaSource::Image(gradient_png()), fit: render_engine::Fit::Cover }),
            transition_ms: 250.0,
            style: LyricStyle {
                shadow: Some(Shadow { color: [0.0, 0.0, 0.0, 0.8], x: 0.0, y: 6.0, blur: 10.0 }),
                outline: Some(Stroke { color: css_color("#14213d", [1.0; 4]), size: 3.0 }),
                glow: Some(Stroke { color: [1.0, 0.9, 0.5, 0.6], size: 14.0 }),
                ..LyricStyle::default()
            },
            ..Default::default()
        }),
        shader if shader.starts_with("proj-shader-") => Scene::Main(MainScene {
            text,
            background: Some(MediaLayer { source: MediaSource::Video(VideoKey::Shader(ShaderSpec::encode(&shader["proj-shader-".len()..], "#14213d", "#47c6bd", 1.0, false))), fit: render_engine::Fit::Cover }),
            transition_ms: 250.0,
            ..Default::default()
        }),
        "proj-black" => Scene::Main(MainScene { text, display: Display::Black, background: Some(MediaLayer { source: MediaSource::Image(gradient_png()), fit: render_engine::Fit::Cover }), transition_ms: 250.0, ..Default::default() }),
        "proj-logo" => Scene::Main(MainScene { text, display: Display::Logo, logo: Some(MediaSource::Image(gradient_png())), transition_ms: 250.0, ..Default::default() }),
        "proj-logo-fallback" => Scene::Main(MainScene { text, display: Display::Logo, transition_ms: 250.0, ..Default::default() }),
        "proj-video" => Scene::Main(MainScene { text, background: Some(MediaLayer { source: MediaSource::Video(VIDEO), fit: render_engine::Fit::Cover }), transition_ms: 250.0, ..Default::default() }),
        "conf-video" => Scene::Confidence(ConfidenceScene { size: 4.0, media: Some(MediaLayer { source: MediaSource::Video(VIDEO), fit: render_engine::Fit::Contain }), transition_ms: 250.0, ..Default::default() }),
        "conf-default" => Scene::Confidence(ConfidenceScene {
            groups: vec![
                group("1-0", "V1", "Amazing Grace", "#4f91e8", &["Amazing grace how sweet the sound\nThat saved a wretch like me", "I once was lost but now am found\nWas blind but now I see"]),
                group("1-1", "C1", "Amazing Grace", "#e76774", &["My chains are gone\nI have been set free", "My God my Savior has ransomed me"]),
                group("1-2", "BR1", "Amazing Grace", "#aa84df", &["The Lord has promised good to me"]),
                group("1-3", "C1", "Amazing Grace", "#e76774", &["My chains are gone\nI have been set free", "My God my Savior has ransomed me"]),
                group("2", "Video", "Announcements", "#7d9baf", &["Announcements"]),
                group("3-0", "V1", "Cornerstone", "#4f91e8", &["My hope is built on nothing less\nThan Jesus' blood and righteousness"]),
                group("3-1", "C1", "Cornerstone", "#e76774", &["Christ alone, cornerstone\nWeak made strong in the Saviour's love"]),
                group("4", "Slides", "Sermon notes", "#7d9baf", &["Sermon notes"]),
            ],
            active: Some((1, 1)),
            size: 4.0,
            media: None,
            transition_ms: 250.0,
            style: Default::default(),
            stage: Default::default(),
        }),
        "conf-stage" => match scene("conf-default") {
            Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { stage: StageOverlay { message: "Two minutes left, please wrap up".into(), timer: Some(StageClock { remaining_ms: 95_000, ends_at_ms: None }) }, ..c }),
            other => other,
        },
        "conf-long" => match scene("conf-default") {
            Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { stage: StageOverlay { message: "Please welcome the visiting choir after this song, then hand over to Pastor Mark for the announcements and the offering".into(), timer: Some(StageClock { remaining_ms: 3_600_000, ends_at_ms: None }) }, ..c }),
            other => other,
        },
        "conf-overtime" => match scene("conf-default") {
            Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { stage: StageOverlay { message: String::new(), timer: Some(StageClock { remaining_ms: -75_000, ends_at_ms: None }) }, ..c }),
            other => other,
        },
        "proj-scripture" => Scene::Main(MainScene {
            text: "For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.".into(),
            caption: "John 3:16 (KJV)".into(),
            transition_ms: 0.0,
            style: LyricStyle { vertical: Vertical::Center, ..LyricStyle::default() },
            ..Default::default()
        }),
        "proj-parallel" => Scene::Main(MainScene {
            text: "For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.".into(),
            parallel: "Sapagka't gayon na lamang ang pagsinta ng Dios sa sanglibutan, na ibinigay niya ang kaniyang bugtong na Anak, upang ang sinomang sa kaniya'y sumampalataya ay huwag mapahamak, kundi magkaroon ng buhay na walang hanggan.".into(),
            caption: "John 3:16 (KJV, ADB1905)".into(),
            transition_ms: 0.0,
            style: LyricStyle { vertical: Vertical::Center, ..LyricStyle::default() },
            ..Default::default()
        }),
        "proj-long" => Scene::Main(MainScene {
            text: "Line one of a long chorus\nLine two keeps on going\nLine three is here too\nLine four still sings\nLine five comes after\nLine six ends it".into(),
            transition_ms: 0.0,
            ..Default::default()
        }),
        "conf-first" => match scene("conf-default") {
            Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { active: Some((5, 0)), stage: StageOverlay { message: String::new(), timer: Some(StageClock { remaining_ms: 12 * 60_000, ends_at_ms: Some(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64) + 12 * 60_000 + 500) }) }, ..c }),
            other => other,
        },
        "conf-bare" => match scene("conf-default") {
            Scene::Confidence(c) => Scene::Confidence(ConfidenceScene { style: render_engine::ConfidenceStyle { clock: false, tape: false, titles: false, caps: true, ..Default::default() }, ..c }),
            other => other,
        },
        "conf-waiting" => Scene::Confidence(ConfidenceScene { size: 4.0, transition_ms: 250.0, ..Default::default() }),
        other => panic!("unknown scene {other}"),
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let [_, name, width, height, out] = args.as_slice() else {
        anyhow::bail!("usage: capture <scene> <width> <height> <out.png>");
    };
    let size = (width.parse()?, height.parse()?);
    let scene = scene(name);
    let mut capture = Capture::new(OutputRole::for_scene(&scene))?;
    if name.ends_with("-video") {
        capture.media().video(&VIDEO).upload(capture.gpu(), &StillFrame(gradient(640, 360)));
        capture.gpu().queue.submit(None);
    }
    let start = Instant::now();
    capture.set_scene(scene, start);
    capture.render_shaders();
    let (pixels, _) = capture.settle(size, start, Duration::from_secs(5));
    image::save_buffer(out, &pixels, size.0, size.1, image::ColorType::Rgba8)?;
    Ok(())
}
