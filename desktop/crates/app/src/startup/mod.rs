mod automatic_backups;
mod crash_recovery;
pub(crate) mod demo;
mod event_bridge;
mod notices;
mod operator_window;
mod outputs;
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
use persistence::Repository;
use tauri::Manager;
use tokio::sync::{broadcast, watch};

use crate::commands::{ChosenPdf, DataDir, StartupWarnings};
use crate::engine_host::{EngineHandle, EngineLoop};
use crate::output::media::{NativeMedia, NativeMediaBackend};
use crate::settings::{data_dir, DB_FILENAME};
use crate::{AppState, Db, Storage};
use crate::system::awake;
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
    let mut repo = Repository::new(dir.join(DB_FILENAME))?;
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
    warnings.extend(crash_recovery::restore_last_service(app, &dir, &db, &channels)?);

    app.manage(StartupWarnings(warnings));
    app.manage(ChosenPdf::default());
    app.manage(updates::Updates::new(&dir));
    updates::start_background_checks(app.handle());
    app.manage(DataDir(dir.clone()));
    automatic_backups::start(app.handle().clone(), db.clone(), dir.clone())?;
    app.manage(awake::KeepAwake::start()?);
    let (macros, macros_aside) = crate::actions::Macros::load(&dir, crate::now_ms());
    if let Some(aside) = macros_aside {
        log::error!("macros.json was unreadable and was kept as {}", aside.display());
    }
    let actions = crate::actions::Dispatcher::new(channels.engine.clone(), channels.snapshot.clone(), macros);
    app.manage(actions.clone());
    crate::input::start_devices(app.handle())?;

    app.manage(AppState { engine: channels.engine.clone(), snapshot: channels.snapshot.clone(), db: db.clone(), actions: actions.clone() });
    let fitter = db.fitter.clone();
    let store = Storage::start(db, channels.events.clone())?;
    app.manage(store.clone());

    operator_window::exit_app_on_close(app, &channels, config.clone(), config_path);
    remote_server::start(app, &channels, &config, &dir, actions.clone());
    event_bridge::forward_engine_events(app.handle().clone(), &channels);
    let media = outputs::start(app, &channels, &config, &dir, fitter.clone())?;
    start_fitting(app, &fitter, &channels);
    start_engine_thread(channels, media, store)?;
    crate::sync::start(app.handle(), dir.clone())?;
    crate::system::check::start_if_due(app.handle(), &dir);
    actions.start_macros();
    Ok(())
}

fn start_fitting(app: &tauri::App, fitter: &crate::library::fit::Fitter, channels: &Channels) {
    if let Some(fonts) = app.state::<crate::output::NativeOutputs>().fonts() {
        fitter.set_fonts(fonts);
    }
    if let Ok(config) = app.state::<crate::settings::OutputState>().config.lock() {
        fitter.set_config(&config);
    }
    if let Some(outputs) = app.try_state::<crate::output::outputs_store::OutputsStore>() {
        fitter.set_outputs(&outputs.snapshot());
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
