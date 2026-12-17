mod automatic_backups;
mod crash_recovery;
mod database;
pub(crate) mod demo;
mod event_bridge;
mod notices;
mod operator_window;
mod outputs;
pub(crate) mod quit_guard;
mod remote_server;
mod settings_files;
mod theme_store;

pub(crate) use notices::{NoticeAction, StartupNotice};

use std::error::Error;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};
use std::thread;

use core_engine::{EngineEvent, EngineInput, EngineSnapshot, Files};
use crossbeam::channel::Receiver;
use tauri::Manager;
use tokio::sync::{broadcast, watch};

use crate::commands::{ChosenPdf, DataDir, StartupWarnings};
use crate::engine_host::{EngineHandle, EngineLoop};
use crate::output::media::{NativeMedia, NativeMediaBackend};
use crate::settings::data_dir;
use crate::{AppState, Db, Storage};
use crate::input::midi;
use crate::input::streamdeck;
use crate::system::awake;
use crate::system::gpu_ladder::Ladder;
use crate::system::updates;

const EVENT_BACKLOG: usize = 1024;

pub(crate) struct Channels {
    engine: EngineHandle,
    engine_inputs: Receiver<EngineInput>,
    events: broadcast::Sender<EngineEvent>,
    snapshot: Arc<RwLock<EngineSnapshot>>,
    shutting_down: Arc<AtomicBool>,
    shutdown_tx: watch::Sender<bool>,
    shutdown_rx: watch::Receiver<bool>,
}

impl Channels {
    pub(crate) fn new() -> Self {
        let (engine, engine_inputs) = EngineHandle::channel();
        let (events, _) = broadcast::channel(EVENT_BACKLOG);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        Self {
            engine,
            engine_inputs,
            events,
            snapshot: Arc::default(),
            shutting_down: Arc::default(),
            shutdown_tx,
            shutdown_rx,
        }
    }
}

pub(crate) fn run(app: &mut tauri::App, channels: Channels) -> Result<(), Box<dyn Error>> {
    let dir = data_dir(app.path().app_data_dir()?);
    std::fs::create_dir_all(&dir)?;

    let mut warnings = settings_files::load_output_and_input_settings(app, &dir);
    let (config, config_path) = settings_files::load_app_config(app, &dir, &channels.engine);
    let (mut repo, database_notice) = database::open(&dir, crate::now_ms())?;
    warnings.extend(database_notice);
    let bundled_demo = match demo::install(&repo, &dir, crate::now_ms()) {
        Ok(id) => id,
        Err(error) => {
            log::warn!("Installing the bundled demo: {error:#}");
            warnings.push(StartupNotice::new(
                "The demo service is missing",
                format!("PALTO could not add the example service it ships with ({error})."),
                "Your own services are not affected. PALTO will try again the next time it starts.",
            ));
            None
        }
    };
    repo.seed_default_template(crate::now_ms())?;
    let presets = motion::presets::all().into_iter().map(|m| protocol::model::Theme { id: m.id.clone(), name: m.name.clone(), motion: Some(m) }).collect();
    repo.seed_themes(presets, crate::now_ms())?;
    let bibles = Arc::new(bible::Bibles::new(Some(dir.join(crate::library::bibles::BIBLE_FOLDER))));
    repo.set_bibles(bibles.clone());
    app.manage(crate::library::bibles::BibleStore(bibles));
    let db = Db::new(repo);
    if let Some(service_id) = bundled_demo {
        channels.engine.command(core_engine::EngineCommand::LoadService { service_id })?;
    }
    theme_store::load(&db, &channels)?;
    theme_store::persist(db.clone(), &channels);
    warnings.extend(crash_recovery::restore_last_service(app, &dir, &db, &channels, &config.read().expect("config lock poisoned").crash_reports)?);
    let (ladder, plan) = Ladder::begin(&dir, &config.read().expect("config lock poisoned").graphics, !cfg!(debug_assertions));
    warnings.extend(plan.notice);

    app.manage(StartupWarnings::new(warnings));
    app.manage(ChosenPdf::default());
    app.manage(updates::Updates::new(&dir));
    updates::start_background_checks(app.handle());
    app.manage(DataDir(dir.clone()));
    automatic_backups::start(app.handle().clone(), db.clone(), dir.clone())?;
    app.manage(awake::KeepAwake::start()?);
    midi::start(app.handle().clone())?;
    streamdeck::start(app.handle().clone())?;

    app.manage(AppState { engine: channels.engine.clone(), snapshot: channels.snapshot.clone(), db: db.clone() });
    let fitter = db.fitter.clone();
    let store = Storage::start_keeping_copies(db, channels.events.clone(), Some(dir.join("not-saved")))?;
    app.manage(store.clone());

    operator_window::exit_app_on_close(app, &channels, config.clone(), config_path);
    remote_server::start(app, &channels, &config, &dir);
    event_bridge::forward_engine_events(app.handle().clone(), &channels);
    let (media, used) = outputs::start(app, &channels, &config, &dir, plan.first)?;
    let ladder = Arc::new(ladder);
    if let Some(notice) = ladder.started_with(plan.first, used) {
        app.state::<StartupWarnings>().push(notice);
    }
    crate::system::crash::note_graphics(&format!("{} ({})", used.name(), app.state::<crate::output::NativeOutputs>().adapter().unwrap_or_default()));
    app.manage(ladder.clone());
    announce_slow_screens(app.handle().clone());
    settle_graphics(ladder);
    start_fitting(app, &fitter, &channels);
    start_engine_thread(channels, media, store)?;
    crate::sync::start(app.handle(), dir.clone())?;
    crate::system::check::start_if_due(app.handle(), &dir);
    Ok(())
}

fn announce_slow_screens(app: tauri::AppHandle) {
    crate::system::budget::on_change(move |status| {
        let _ = tauri::Emitter::emit_to(&app, "main", "system:performance", status);
    });
}

fn settle_graphics(ladder: Arc<Ladder>) {
    let spawned = thread::Builder::new().name("graphics-settle".into()).spawn(move || {
        thread::sleep(crate::system::gpu_ladder::STABLE_AFTER);
        ladder.stable();
    });
    if let Err(e) = spawned {
        log::warn!("Starting the graphics settle timer: {e}");
    }
}

fn start_fitting(app: &tauri::App, fitter: &crate::library::fit::Fitter, channels: &Channels) {
    if let Some(fonts) = app.state::<crate::output::NativeOutputs>().fonts() {
        fitter.set_fonts(fonts);
    }
    if let Ok(config) = app.state::<crate::settings::OutputState>().config.lock() {
        fitter.set_config(&config);
    }
    let _ = channels.engine.command(core_engine::EngineCommand::RefreshService);
}

fn start_engine_thread(channels: Channels, media: Arc<NativeMedia>, store: Storage) -> std::io::Result<()> {
    let Channels { engine_inputs, events, snapshot, shutting_down, .. } = channels;
    thread::Builder::new().name("engine".into()).spawn(move || {
        let media = NativeMediaBackend { media };
        EngineLoop { inputs: engine_inputs, assets: Files, media, store, snapshot, events, shutdown: shutting_down }.run()
    })?;
    Ok(())
}
