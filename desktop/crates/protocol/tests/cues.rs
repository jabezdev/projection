use protocol::model::{EmphasisCue, Entry, Section, SectionKind, SectionPatch, SongItem, SongVersion};
use protocol::LiveCue;

fn section(id: &str, lyrics: &str) -> Section {
    Section { id: id.into(), kind: SectionKind::Verse, number: None, name: None, color: None, lyrics: lyrics.into() }
}

fn cue(id: &str, section_id: Option<&str>, slide: u32) -> EmphasisCue {
    EmphasisCue { id: id.into(), theme_id: "t".into(), fields: Default::default(), auto_out_ms: None, section_id: section_id.map(Into::into), slide, timing: Default::default() }
}

fn version() -> SongVersion {
    SongVersion {
        id: "v1".into(),
        number: 1,
        sections: vec![section("v", "a\n\nb"), section("c", "chorus")],
        arrangement: vec!["v".into(), "c".into(), "c".into()],
        background: None,
        cues: vec![cue("second", Some("v"), 1), cue("chorus", Some("c"), 0), cue("loose", None, 0), cue("gone", Some("v"), 5)],
        look: None,
    }
}

fn steps(item: &SongItem, version: &SongVersion) -> Vec<(String, Vec<u32>)> {
    LiveCue::place(item.cues(version), &item.resolve_with_sources(version)).into_iter().map(|c| (c.cue.id, c.steps)).collect()
}

#[test]
fn cues_land_on_every_repeat_of_their_slide() {
    let item = SongItem { song_id: "s".into(), version_id: None, key: None, arrangement: None, cues: None };
    let placed = steps(&item, &version());
    assert_eq!(placed, vec![("second".into(), vec![1]), ("chorus".into(), vec![2, 3]), ("loose".into(), vec![]), ("gone".into(), vec![])]);
}

#[test]
fn a_custom_arrangement_keeps_cues_on_their_source_section() {
    let entry = |id: &str, section_id: &str| Entry { id: id.into(), section_id: Some(section_id.into()), variation: SectionPatch::default() };
    let item = SongItem { song_id: "s".into(), version_id: None, key: None, arrangement: Some(vec![entry("e1", "c"), entry("e2", "v")]), cues: None };
    assert_eq!(steps(&item, &version())[..2], [("second".into(), vec![2]), ("chorus".into(), vec![0])]);
}

#[test]
fn a_service_override_replaces_the_song_cues() {
    let item = SongItem { song_id: "s".into(), version_id: None, key: None, arrangement: None, cues: Some(vec![cue("mine", Some("v"), 0)]) };
    assert_eq!(steps(&item, &version()), vec![("mine".into(), vec![0])]);
}
