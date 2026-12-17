use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use motion::LayerKind;
use protocol::model::{new_id, Theme};

use crate::archive::{add_file, add_json, read_json, store_entry};
use crate::export::safe_name;

pub const FORMAT: &str = "palto-theme";
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    app: String,
}

pub struct Imported {
    pub theme: Theme,
    pub fonts: Vec<String>,
}

pub fn fonts_of(theme: &Theme) -> Vec<String> {
    let mut fonts: Vec<String> = theme.motion.iter().flat_map(|m| m.layers.iter()).filter_map(|l| if let LayerKind::Text { font, .. } = &l.kind { Some(font.clone()) } else { None }).filter(|f| !f.trim().is_empty()).collect();
    fonts.sort();
    fonts.dedup();
    fonts
}

pub fn write<W: Write + Seek>(theme: &Theme, app: &str, out: W) -> anyhow::Result<usize> {
    let mut theme = theme.clone();
    let mut zip = zip::ZipWriter::new(out);
    let mut packed = 0;
    if let Some(motion) = theme.motion.as_mut() {
        for (n, layer) in motion.layers.iter_mut().enumerate() {
            let LayerKind::Image { src } = &mut layer.kind else { continue };
            let path = PathBuf::from(src.as_str());
            if path.is_file() {
                let name = format!("media/{n}-{}", safe_name(&path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()));
                add_file(&mut zip, &name, &path)?;
                *src = name;
                packed += 1;
            }
        }
    }
    add_json(&mut zip, "manifest.json", &Manifest { format: FORMAT.into(), version: VERSION, app: app.into() })?;
    add_json(&mut zip, "theme.json", &theme)?;
    zip.finish()?;
    Ok(packed)
}

pub fn read<R: Read + Seek>(reader: R, media_folder: &Path) -> anyhow::Result<Imported> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|_| anyhow::anyhow!("this is not a PALTO theme file"))?;
    let manifest: Manifest = read_json(&mut archive, "manifest.json").map_err(|_| anyhow::anyhow!("this is not a PALTO theme file"))?;
    anyhow::ensure!(manifest.format == FORMAT, "this is not a PALTO theme file");
    anyhow::ensure!(manifest.version <= VERSION, "this theme was made by a newer PALTO. Update PALTO to open it.");
    let mut theme: Theme = read_json(&mut archive, "theme.json")?;
    theme.id = new_id();
    if let Some(motion) = theme.motion.as_mut() {
        motion.id = new_id();
        for layer in &mut motion.layers {
            let LayerKind::Image { src } = &mut layer.kind else { continue };
            if src.starts_with("media/") {
                let (path, _) = store_entry(&mut archive, src, media_folder, src.rsplit('/').next().unwrap_or("image"))?;
                *src = path.to_string_lossy().into_owned();
            }
        }
    }
    let fonts = fonts_of(&theme);
    Ok(Imported { theme, fonts })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::temp_folder;
    use motion::{Layer, MotionTemplate, Prop};

    fn theme(image: &str) -> Theme {
        let layer = |id: &str, kind| Layer { id: id.into(), name: id.into(), kind, parent: None, in_point: 0.0, out_point: 1.0, transform: Default::default(), animators: Vec::new(), effects: Vec::new(), masks: Vec::new(), matte: None, blend: Default::default(), motion_blur: false, hidden: false };
        let text = LayerKind::Text { field: "text".into(), font: "Montserrat".into(), size: 80.0, weight: 700, italic: false, color: Prop::Static([1.0, 1.0, 1.0, 1.0]), align: Default::default(), line_height: 1.2, tracking: Default::default(), box_width: None };
        Theme { id: "t1".into(), name: "Bold".into(), motion: Some(MotionTemplate { id: "mt1".into(), name: "Bold".into(), layers: vec![layer("a", text), layer("b", LayerKind::Image { src: image.into() })], ..MotionTemplate::default() }) }
    }

    #[test]
    fn a_theme_travels_with_its_images_and_gets_new_ids() {
        let folder = temp_folder();
        let image = folder.join("logo.png");
        std::fs::write(&image, b"png").unwrap();
        let mut out = std::io::Cursor::new(Vec::new());
        assert_eq!(write(&theme(&image.to_string_lossy()), "0.5.0", &mut out).unwrap(), 1);
        let target = temp_folder();
        let imported = read(std::io::Cursor::new(out.into_inner()), &target).unwrap();
        assert_ne!(imported.theme.id, "t1");
        assert_eq!(imported.fonts, ["Montserrat"]);
        let layer = &imported.theme.motion.as_ref().unwrap().layers[1];
        let LayerKind::Image { src } = &layer.kind else { panic!("image") };
        assert_eq!(std::fs::read(src).unwrap(), b"png");
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::remove_dir_all(target).unwrap();
    }

    #[test]
    fn other_files_are_not_themes() {
        assert!(read(std::io::Cursor::new(b"nope".to_vec()), Path::new("/tmp")).is_err());
    }
}
