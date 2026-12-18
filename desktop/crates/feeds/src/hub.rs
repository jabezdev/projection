use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use network_server::pages::OutputPages;
use protocol::{FeedDef, OutputDef, OutputsConfig, TextFileDef};
use render_engine::{FeedFrame, FrameSink};

use crate::ndi::{NdiApi, NdiOutput};
use crate::pages::Pages;
use crate::record::{file_path, Recorder, Request};
use crate::status::{FeedStatus, NdiStatus};
use crate::store::FrameStore;
use crate::text::TextFiles;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub message: String,
}

struct NdiSlot {
    wanted: (String, bool, u32),
    output: Result<NdiOutput, String>,
}

struct RecordSlot {
    wanted: Request,
    recorder: Recorder,
}

#[derive(Default)]
struct State {
    ids: Vec<String>,
    ndi: HashMap<String, NdiSlot>,
    records: HashMap<String, RecordSlot>,
    texts: TextFiles,
    text_defs: HashMap<String, TextFileDef>,
    last_text: HashMap<String, String>,
    window_shared: Vec<String>,
}

pub struct FeedHub {
    store: Arc<FrameStore>,
    pages: Arc<Pages>,
    api: OnceLock<Result<Arc<NdiApi>, String>>,
    state: Mutex<State>,
}

fn ndi_name(def: &OutputDef, feed: &FeedDef) -> String {
    let given = feed.ndi.as_ref().map(|n| n.name.trim()).unwrap_or_default();
    if given.is_empty() {
        format!("PALTO {}", def.name)
    } else {
        given.to_string()
    }
}

fn request_for(feed: &FeedDef) -> Request {
    Request { width: feed.width, height: feed.height, fps: feed.fps, alpha: feed.record.alpha && feed.is_transparent() }
}

impl Default for FeedHub {
    fn default() -> Self {
        Self::new()
    }
}

impl FeedHub {
    pub fn new() -> Self {
        let store = Arc::new(FrameStore::default());
        Self { pages: Arc::new(Pages::new(store.clone())), store, api: OnceLock::new(), state: Mutex::default() }
    }

    pub fn sink(self: &Arc<Self>) -> FrameSink {
        let hub = self.clone();
        Arc::new(move |frame| hub.on_frame(&frame))
    }

    pub fn pages(&self) -> Arc<dyn OutputPages> {
        self.pages.clone()
    }

    pub fn store(&self) -> &Arc<FrameStore> {
        &self.store
    }

    fn on_frame(&self, frame: &FeedFrame) {
        self.store.publish(frame);
        let state = self.state.lock().expect("feeds poisoned");
        if let Some(Ok(output)) = state.ndi.get(&*frame.id).map(|slot| &slot.output) {
            output.push(frame);
        }
        if let Some(slot) = state.records.get(&*frame.id) {
            slot.recorder.push(frame);
        }
    }

    fn ndi_api(&self) -> Result<Arc<NdiApi>, String> {
        self.api.get_or_init(NdiApi::load).clone()
    }

    pub fn apply(&self, config: &OutputsConfig) -> Vec<Notice> {
        let mut notices = Vec::new();
        let mut state = self.state.lock().expect("feeds poisoned");
        let keys = config.outputs.iter().filter_map(|o| o.share.as_ref().map(|s| (o.id.clone(), s.key.clone()))).collect();
        self.pages.set_keys(keys);
        let ids: Vec<String> = config.outputs.iter().map(|o| o.id.clone()).collect();
        for gone in state.ids.iter().filter(|id| !ids.contains(id)) {
            self.store.remove(gone);
        }
        state.ids = ids;

        let wanted_ndi: HashMap<&str, (String, bool, u32, &OutputDef)> = config
            .feeds()
            .filter_map(|def| {
                let feed = def.feed.as_ref()?;
                let ndi = feed.ndi.as_ref()?;
                Some((def.id.as_str(), (ndi_name(def, feed), ndi.key_source, feed.fps, def)))
            })
            .collect();
        let stale: Vec<String> = state.ndi.iter().filter(|(id, slot)| wanted_ndi.get(id.as_str()).is_none_or(|(n, k, f, _)| slot.wanted != (n.clone(), *k, *f))).map(|(id, _)| id.clone()).collect();
        for id in stale {
            if let Some(NdiSlot { output: Ok(output), .. }) = state.ndi.remove(&id) {
                output.stop();
            }
        }
        for (id, (name, key_source, fps, def)) in wanted_ndi {
            if state.ndi.contains_key(id) {
                continue;
            }
            let output = self.ndi_api().and_then(|api| NdiOutput::start(&api, &name, key_source, fps));
            if let Err(message) = &output {
                notices.push(Notice { title: format!("NDI is off for {}", def.name), message: message.clone() });
            }
            state.ndi.insert(id.to_string(), NdiSlot { wanted: (name, key_source, fps), output });
        }

        state.window_shared = config.outputs.iter().filter(|o| o.share.is_some() && !o.is_windowless()).map(|o| o.id.clone()).collect();
        state.text_defs = config.outputs.iter().filter_map(|o| o.text_file.clone().filter(|t| !t.path.trim().is_empty()).map(|t| (o.id.clone(), t))).collect();
        let State { texts, text_defs, last_text, .. } = &mut *state;
        texts.retain(|id| text_defs.contains_key(id));
        for (id, def) in text_defs.iter() {
            let text = last_text.get(id).map(String::as_str).unwrap_or_default();
            if let Err(message) = texts.update(id, def, text) {
                notices.push(Notice { title: "Text file not written".into(), message: format!("{message}. Choose a folder PALTO can write to in Settings, Outputs.") });
            }
        }

        let changed: Vec<String> = state
            .records
            .iter()
            .filter(|(id, slot)| config.get(id).and_then(|d| d.feed.as_ref()).is_none_or(|feed| slot.wanted.width != feed.width || slot.wanted.height != feed.height || slot.wanted.fps != feed.fps))
            .map(|(id, _)| id.clone())
            .collect();
        for id in changed {
            if let Some(slot) = state.records.remove(&id) {
                let message = match slot.recorder.stop() {
                    Ok(path) => format!("The recording was stopped because the feed changed. It was saved to {}.", path.display()),
                    Err(e) => format!("The recording was stopped because the feed changed. {e}"),
                };
                notices.push(Notice { title: "Recording stopped".into(), message });
            }
        }
        notices
    }

    pub fn wants_still(&self, id: &str) -> bool {
        self.state.lock().expect("feeds poisoned").window_shared.iter().any(|shared| shared == id)
    }

    pub fn start_recording(&self, def: &OutputDef, default_folder: &Path) -> Result<PathBuf, String> {
        let feed = def.feed.as_ref().ok_or("Recording needs a feed output. Add a feed in Settings, Outputs.")?;
        let mut state = self.state.lock().expect("feeds poisoned");
        if state.records.contains_key(&def.id) {
            return Err(format!("{} is already recording.", def.name));
        }
        let request = request_for(feed);
        let folder = if feed.record.folder.trim().is_empty() { default_folder.to_path_buf() } else { PathBuf::from(feed.record.folder.trim()) };
        let stamp = chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string();
        let path = file_path(&folder, &def.name, &stamp, request.alpha);
        let recorder = Recorder::start(request.clone(), &path)?;
        if let Some(frame) = self.store.latest(&def.id) {
            recorder.push(&frame);
        }
        state.records.insert(def.id.clone(), RecordSlot { wanted: request, recorder });
        Ok(path)
    }

    pub fn stop_recording(&self, id: &str) -> Result<PathBuf, String> {
        let slot = self.state.lock().expect("feeds poisoned").records.remove(id).ok_or("Nothing is recording on this output.")?;
        slot.recorder.stop()
    }

    pub fn write_text(&self, id: &str, text: &str) -> Option<Notice> {
        let mut state = self.state.lock().expect("feeds poisoned");
        state.last_text.insert(id.to_string(), text.to_string());
        let def = state.text_defs.get(id)?.clone();
        match state.texts.update(id, &def, text) {
            Ok(_) => None,
            Err(message) => Some(Notice { title: "Text file not written".into(), message: format!("{message}. Choose a folder PALTO can write to in Settings, Outputs.") }),
        }
    }

    pub fn statuses(&self) -> Vec<FeedStatus> {
        let state = self.state.lock().expect("feeds poisoned");
        state
            .ids
            .iter()
            .map(|id| FeedStatus {
                id: id.clone(),
                ndi: state.ndi.get(id).map(|slot| match &slot.output {
                    Ok(output) => output.status(),
                    Err(error) => NdiStatus { receivers: 0, error: Some(error.clone()) },
                }),
                recording: state.records.get(id).map(|slot| slot.recorder.status()),
                viewers: self.store.viewers(id),
            })
            .collect()
    }

    pub fn shutdown(&self) -> Vec<Result<PathBuf, String>> {
        let mut state = self.state.lock().expect("feeds poisoned");
        for (_, slot) in state.ndi.drain() {
            if let Ok(output) = slot.output {
                output.stop();
            }
        }
        state.records.drain().map(|(_, slot)| slot.recorder.stop()).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use protocol::{NdiDef, OutputKind, ShareDef, TextFormat};

    use super::*;
    use crate::store::test_frame;

    fn config() -> OutputsConfig {
        let mut config = OutputsConfig::default();
        let id = config.add_feed(OutputKind::LowerThird).unwrap().id.clone();
        let mut def = config.get(&id).unwrap().clone();
        let feed = def.feed.as_mut().unwrap();
        (feed.width, feed.height, feed.fps) = (16, 8, 10);
        def.share = Some(ShareDef { key: "abcdefghijklmnop".into() });
        config.replace(def).unwrap();
        config
    }

    #[test]
    fn a_feed_is_shared_recorded_and_written_as_text() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = config();
        let mut def = config.get("output-3").unwrap().clone();
        def.text_file = Some(TextFileDef { path: dir.path().join("now.srt").display().to_string(), format: TextFormat::Subtitles });
        config.replace(def).unwrap();
        let hub = Arc::new(FeedHub::new());
        assert!(hub.apply(&config).is_empty());

        hub.sink()(test_frame("output-3", 1, false));
        assert!(hub.store().picture("output-3", true).is_some());
        assert!(hub.write_text("output-3", "Amazing grace").is_none());
        assert!(std::fs::read_to_string(dir.path().join("now.srt")).unwrap().contains("Amazing grace"));
        assert!(hub.write_text("projection", "ignored").is_none());

        let def = config.get("output-3").unwrap();
        assert!(hub.start_recording(&config.outputs[0], dir.path()).is_err());
        let path = hub.start_recording(def, dir.path()).expect("recording starts");
        assert!(hub.start_recording(def, dir.path()).is_err(), "only one recording per output");
        for seq in 2..8 {
            hub.sink()(test_frame("output-3", seq, false));
            std::thread::sleep(Duration::from_millis(100));
        }
        let status = hub.statuses().into_iter().find(|s| s.id == "output-3").unwrap();
        assert!(status.recording.is_some_and(|r| r.frames > 0) && status.ndi.is_none());
        assert_eq!(hub.stop_recording("output-3").unwrap(), path);
        assert!(path.metadata().unwrap().len() > 0);
        assert!(hub.stop_recording("output-3").is_err());
    }

    #[test]
    fn a_missing_ndi_runtime_becomes_a_notice_and_a_status_not_a_crash() {
        std::env::set_var("NDILIB_REDIST_FOLDER", "/nonexistent-palto-test");
        let mut config = config();
        let mut def = config.get("output-3").unwrap().clone();
        def.feed.as_mut().unwrap().ndi = Some(NdiDef::default());
        config.replace(def).unwrap();
        let hub = FeedHub::new();
        let notices = hub.apply(&config);
        let ndi_present = hub.statuses().iter().find(|s| s.id == "output-3").and_then(|s| s.ndi.clone()).is_some();
        assert!(ndi_present, "the output reports an NDI state");
        if let Some(first) = notices.first() {
            assert!(first.title.contains("Lower third feed") && first.message.contains("NDI"));
        }
    }

    #[test]
    fn changing_a_feed_while_recording_stops_the_recording_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = config();
        let hub = FeedHub::new();
        hub.apply(&config);
        let path = hub.start_recording(config.get("output-3").unwrap(), dir.path()).unwrap();
        let mut def = config.get("output-3").unwrap().clone();
        def.feed.as_mut().unwrap().width = 32;
        config.replace(def).unwrap();
        let notices = hub.apply(&config);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].message.contains(&path.display().to_string()));
        assert!(hub.stop_recording("output-3").is_err());
    }
}
