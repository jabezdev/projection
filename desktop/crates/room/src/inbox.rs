use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const MAX_PENDING: usize = 30;
pub const MAX_PENDING_BYTES: u64 = 600 * 1024 * 1024;
const MB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Image,
    Video,
    Audio,
    Pdf,
}

impl Kind {
    pub fn of(name: &str) -> Option<Kind> {
        let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
        match extension.as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => Some(Kind::Image),
            "mp4" | "m4v" | "mov" | "webm" | "mkv" => Some(Kind::Video),
            "mp3" | "wav" | "m4a" | "aac" | "ogg" | "flac" => Some(Kind::Audio),
            "pdf" => Some(Kind::Pdf),
            _ => None,
        }
    }

    pub fn limit(self) -> u64 {
        match self {
            Kind::Image => 25 * MB,
            Kind::Pdf => 60 * MB,
            Kind::Audio => 80 * MB,
            Kind::Video => 300 * MB,
        }
    }

    pub fn looks_right(self, head: &[u8]) -> bool {
        match self {
            Kind::Image => head.starts_with(b"\x89PNG") || head.starts_with(&[0xFF, 0xD8]) || head.starts_with(b"GIF8") || head.starts_with(b"BM") || (head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP")),
            Kind::Pdf => head.starts_with(b"%PDF"),
            Kind::Video | Kind::Audio => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Upload {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub from: String,
    pub guest: bool,
    pub at_ms: i64,
    #[serde(skip)]
    pub path: PathBuf,
}

pub struct Sender {
    pub from: String,
    pub guest: bool,
}

pub struct Incoming {
    pub id: u64,
    pub kind: Kind,
    pub part: PathBuf,
}

pub struct Inbox {
    dir: PathBuf,
    items: Vec<Upload>,
    reserved: Vec<(u64, u64)>,
    next: u64,
}

pub fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base.chars().map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' }).collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    let kept: String = cleaned.chars().rev().take(80).collect::<Vec<_>>().into_iter().rev().collect();
    if kept.is_empty() { "upload".into() } else { kept }
}

impl Inbox {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        Self { dir, items: Vec::new(), reserved: Vec::new(), next: 0 }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn list(&self) -> Vec<Upload> {
        self.items.clone()
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }

    fn pending_bytes(&self) -> u64 {
        self.items.iter().map(|u| u.size).sum::<u64>() + self.reserved.iter().map(|(_, size)| size).sum::<u64>()
    }

    pub fn begin(&mut self, name: &str, declared: u64) -> Result<Incoming, String> {
        let Some(kind) = Kind::of(name) else {
            return Err("PALTO accepts pictures, videos, audio and PDF files".into());
        };
        if declared == 0 {
            return Err("That file is empty".into());
        }
        if declared > kind.limit() {
            return Err(format!("That file is too big. The limit is {} MB for this kind of file.", kind.limit() / MB));
        }
        if self.items.len() + self.reserved.len() >= MAX_PENDING {
            return Err("The operator has too many files waiting. Try again in a few minutes.".into());
        }
        if self.pending_bytes() + declared > MAX_PENDING_BYTES {
            return Err("The computer is not taking more files right now. Try again in a few minutes.".into());
        }
        self.next += 1;
        self.reserved.push((self.next, declared));
        Ok(Incoming { id: self.next, kind, part: self.dir.join(format!("{}.part", self.next)) })
    }

    pub fn finish(&mut self, incoming: &Incoming, name: &str, size: u64, head: &[u8], sender: &Sender, now_ms: i64) -> Result<Upload, String> {
        self.reserved.retain(|(id, _)| *id != incoming.id);
        if !incoming.kind.looks_right(head) {
            let _ = std::fs::remove_file(&incoming.part);
            return Err("That file is not what its name says".into());
        }
        let name = safe_name(name);
        let path = self.dir.join(format!("{}-{name}", incoming.id));
        std::fs::rename(&incoming.part, &path).map_err(|e| format!("Keeping the file: {e}"))?;
        let upload = Upload { id: incoming.id, name, kind: incoming.kind, size, from: sender.from.clone(), guest: sender.guest, at_ms: now_ms, path };
        self.items.push(upload.clone());
        Ok(upload)
    }

    pub fn abandon(&mut self, incoming: &Incoming) {
        self.reserved.retain(|(id, _)| *id != incoming.id);
        let _ = std::fs::remove_file(&incoming.part);
    }

    pub fn take(&mut self, id: u64) -> Option<Upload> {
        let at = self.items.iter().position(|u| u.id == id)?;
        Some(self.items.remove(at))
    }

    pub fn find(&self, id: u64) -> Option<&Upload> {
        self.items.iter().find(|u| u.id == id)
    }

    pub fn decline(&mut self, id: u64) -> bool {
        match self.take(id) {
            Some(upload) => {
                let _ = std::fs::remove_file(&upload.path);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> (tempfile::TempDir, Inbox) {
        let dir = tempfile::tempdir().unwrap();
        let inbox = Inbox::new(dir.path().join("inbox"));
        (dir, inbox)
    }

    fn upload(inbox: &mut Inbox, name: &str, body: &[u8]) -> Result<Upload, String> {
        let incoming = inbox.begin(name, body.len() as u64)?;
        std::fs::write(&incoming.part, body).unwrap();
        inbox.finish(&incoming, name, body.len() as u64, body, &Sender { from: "Choir phone".into(), guest: false }, 5)
    }

    #[test]
    fn kinds_come_from_the_extension_and_unknown_files_are_refused() {
        assert_eq!(Kind::of("Slide 1.JPG"), Some(Kind::Image));
        assert_eq!(Kind::of("talk.pdf"), Some(Kind::Pdf));
        assert_eq!(Kind::of("song.mp3"), Some(Kind::Audio));
        assert_eq!(Kind::of("clip.mov"), Some(Kind::Video));
        assert_eq!(Kind::of("virus.exe"), None);
        assert_eq!(Kind::of("noextension"), None);
        let (_dir, mut inbox) = fresh();
        assert!(inbox.begin("run.exe", 10).is_err());
        assert!(inbox.begin("a.png", 0).is_err());
        assert!(inbox.begin("a.png", Kind::Image.limit() + 1).is_err());
    }

    #[test]
    fn a_file_waits_for_approval_and_leaves_the_folder_when_declined() {
        let (_dir, mut inbox) = fresh();
        let sent = upload(&mut inbox, "../../etc/photo.png", b"\x89PNG....").unwrap();
        assert_eq!(sent.name, "photo.png");
        assert!(sent.path.starts_with(inbox.dir()) && sent.path.exists());
        assert_eq!(inbox.count(), 1);
        assert!(inbox.decline(sent.id));
        assert!(!sent.path.exists());
        assert!(!inbox.decline(sent.id));
    }

    #[test]
    fn a_file_that_is_not_what_it_says_is_thrown_away() {
        let (_dir, mut inbox) = fresh();
        assert!(upload(&mut inbox, "talk.pdf", b"MZ this is a program").is_err());
        assert_eq!(inbox.count(), 0);
        assert_eq!(std::fs::read_dir(inbox.dir()).unwrap().count(), 0);
    }

    #[test]
    fn the_inbox_is_bounded() {
        let (_dir, mut inbox) = fresh();
        for _ in 0..MAX_PENDING {
            inbox.begin("a.png", 10).unwrap();
        }
        assert!(inbox.begin("a.png", 10).is_err());
        let (_dir, mut inbox) = fresh();
        for _ in 0..6 {
            inbox.begin("clip.mp4", 90 * MB).unwrap();
        }
        assert!(inbox.begin("clip.mp4", 90 * MB).is_err());
    }

    #[test]
    fn names_are_made_safe() {
        assert_eq!(safe_name("a/b\\c.png"), "c.png");
        assert_eq!(safe_name("..hidden"), "hidden");
        assert_eq!(safe_name(""), "upload");
        assert_eq!(safe_name("my<>file?.png"), "my__file_.png");
    }
}
