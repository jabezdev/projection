use crate::reference::END;
use crate::*;

fn span(book: u8, from: (u16, u16), to: (u16, u16)) -> Span {
    Span { book, from, to }
}

#[test]
fn references_read_the_usual_ways_of_writing_them() {
    let john = 42;
    assert_eq!(parse_reference("John 3:16").unwrap(), [span(john, (3, 16), (3, 16))]);
    assert_eq!(parse_reference("jn 3:16-18, 20").unwrap(), [span(john, (3, 16), (3, 18)), span(john, (3, 20), (3, 20))]);
    assert_eq!(parse_reference("Juan 3.16–4:2").unwrap(), [span(john, (3, 16), (4, 2))]);
    assert_eq!(parse_reference("Ps 23").unwrap(), [span(18, (23, 1), (23, END))]);
    assert_eq!(parse_reference("Mga Awit 23-24").unwrap(), [span(18, (23, 1), (24, END))]);
    assert_eq!(parse_reference("1 Cor 13:4-7; Rom 8:28").unwrap(), [span(45, (13, 4), (13, 7)), span(44, (8, 28), (8, 28))]);
    assert_eq!(parse_reference("1cor 13:4").unwrap(), [span(45, (13, 4), (13, 4))]);
    assert_eq!(parse_reference("I Corinthians 13:4").unwrap(), [span(45, (13, 4), (13, 4))]);
    assert_eq!(parse_reference("1 Mga Taga-Corinto 13:4").unwrap(), [span(45, (13, 4), (13, 4))]);
    assert_eq!(parse_reference("Jude 3").unwrap(), [span(64, (1, 3), (1, 3))]);
    assert_eq!(parse_reference("Phil 4:13").unwrap(), [span(49, (4, 13), (4, 13))]);
    assert_eq!(parse_reference("Pahayag 21:4").unwrap()[0].book, 65);
    assert_eq!(parse_reference("Kawikaan 3:5-6").unwrap()[0].book, 19);
}

#[test]
fn bad_references_say_what_is_wrong() {
    assert!(parse_reference("").is_err());
    assert!(parse_reference("Hezekiah 1:1").unwrap_err().to_string().contains("No book"));
    assert!(parse_reference("Ju 1:1").unwrap_err().to_string().contains("could be"));
    assert!(parse_reference("John 30:1").unwrap_err().to_string().contains("21 chapters"));
    assert!(parse_reference("John 3:18-16").is_err());
}

#[test]
fn references_are_written_back_in_the_bible_language() {
    let spans = parse_reference("jn 3:16-18, 20; 4:1").unwrap();
    assert_eq!(format_reference(&spans, "en"), "John 3:16–18, 20; 4:1");
    assert_eq!(format_reference(&spans, "tl"), "Juan 3:16–18, 20; 4:1");
    assert_eq!(format_reference(&parse_reference("ps 23").unwrap(), "en"), "Psalms 23");
    assert_eq!(format_reference(&parse_reference("jude 3-4").unwrap(), "en"), "Jude 3–4");
}

#[test]
fn bundled_bibles_give_one_slide_per_verse() {
    let bibles = Bibles::default();
    let ids: Vec<String> = bibles.list().into_iter().map(|b| b.id).collect();
    assert_eq!(ids, ["kjv", "adb1905"]);
    let p = passage(&bibles, "John 3:16-17", "kjv", Some("adb1905"));
    assert_eq!(p.warning, None);
    assert_eq!(p.slides.len(), 2);
    assert!(p.slides[0].text.starts_with("For God so loved the world"), "{}", p.slides[0].text);
    assert!(p.slides[0].parallel.contains("Dios"), "{}", p.slides[0].parallel);
    assert_eq!(p.slides[0].caption, "John 3:16 (KJV, ADB1905)");
    assert_eq!(p.title, "John 3:16–17 (KJV, ADB1905)");
    let psalm = passage(&bibles, "Awit 23", "adb1905", None);
    assert_eq!(psalm.slides.len(), 6);
    assert!(psalm.slides[0].caption.starts_with("Mga Awit 23:1"));
}

#[test]
fn a_missing_translation_falls_back_and_says_so() {
    let p = passage(&Bibles::default(), "John 11:35", "niv", None);
    assert_eq!(p.slides.len(), 1);
    assert!(p.warning.unwrap().contains("NIV is not on this computer"));
}

#[test]
fn whole_bibles_count_their_verses() {
    let bibles = Bibles::default();
    assert_eq!(bibles.get("kjv").unwrap().len(), 31102);
    assert_eq!(bibles.get("adb1905").unwrap().len(), 31102);
    let found = bibles.get("kjv").unwrap().search("jesus wept", 5).into_iter().map(|v| (v.book, v.chapter, v.verse)).collect::<Vec<_>>();
    assert_eq!(found[0], (42, 11, 35));
    assert_eq!(found.len(), 3);
}

#[test]
fn zefania_and_usfm_files_import() {
    let dir = std::env::temp_dir().join(format!("bible-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let verses: String = (1..=120).map(|v| format!("<VERS vnumber=\"{v}\">Verse <gr str=\"1\">{v}</gr> text<NOTE>skip</NOTE></VERS>")).collect();
    let zefania = format!("<?xml version=\"1.0\"?><XMLBIBLE biblename=\"Test Bible\"><INFORMATION><identifier>TST</identifier><language>ENG</language></INFORMATION><BIBLEBOOK bnumber=\"43\"><CHAPTER cnumber=\"1\">{verses}</CHAPTER></BIBLEBOOK></XMLBIBLE>");
    std::fs::write(dir.join("test.xml"), zefania).unwrap();
    let bible = import_file(&dir.join("test.xml")).unwrap();
    assert_eq!((bible.info.name.as_str(), bible.info.abbreviation.as_str(), bible.info.language.as_str()), ("Test Bible", "TST", "en"));
    assert_eq!(bible.chapter(42, 1)[0].text, "Verse 1 text");

    let usfm: String = (1..=120).map(|v| format!("\\v {v} In \\w the|strong=\"G1\"\\w* beginning\\f + \\ft note\\f*.\n")).collect();
    std::fs::write(dir.join("43JHN.usfm"), format!("\\id JHN\n\\h John\n\\c 1\n\\p\n{usfm}")).unwrap();
    let bible = import_file(&dir.join("43JHN.usfm")).unwrap();
    assert_eq!(bible.chapter(42, 1)[0].text, "In the beginning.");

    let store = Bibles::new(Some(dir.join("bibles")));
    let info = store.import(&dir.join("test.xml")).unwrap();
    assert_eq!(info.id, "tst");
    assert!(store.list().iter().any(|b| b.id == "tst" && !b.bundled));
    assert_eq!(passage(&store, "John 1:2", "tst", None).slides[0].text, "Verse 2 text");
    store.remove("tst").unwrap();
    assert!(!store.list().iter().any(|b| b.id == "tst"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn search_finds_verses_from_remembered_words_and_chapters_know_their_length() {
    let bibles = Bibles::default();
    let kjv = bibles.get("kjv").unwrap();
    let first = |q: &str| kjv.search(q, 20).first().map(|v| (v.book, v.chapter, v.verse));
    assert_eq!(first("renew strength eagles"), Some((22, 40, 31)));
    assert_eq!(first("mount wings eag"), Some((22, 40, 31)));
    assert!(kjv.search("renew strength eagles zebra", 200).iter().any(|v| (v.book, v.chapter, v.verse) == (22, 40, 31)));
    let john = kjv.verse_counts(42);
    assert_eq!((john.len(), john[2]), (21, 36));
    let slide = &passage(&bibles, "John 3:16, 18", "kjv", None).slides[1];
    assert_eq!((slide.book, slide.chapter, slide.verse), (42, 3, 18));
}

#[test]
fn versification_maps_synodal_vulgate_and_hebrew_numbering() {
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 23, 1), (18, 22, 1));
    assert_eq!(map_verse(Versification::Synodal, Versification::English, 18, 22, 1), (18, 23, 1));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 51, 1), (18, 50, 3));
    assert_eq!(map_verse(Versification::Synodal, Versification::English, 18, 50, 3), (18, 51, 1));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 10, 1), (18, 9, 22));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 115, 1), (18, 113, 9));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 116, 10), (18, 115, 1));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 18, 147, 12), (18, 147, 1));
    assert_eq!(map_verse(Versification::English, Versification::Vulgate, 18, 23, 1), (18, 22, 1));
    assert_eq!(map_verse(Versification::English, Versification::Hebrew, 28, 2, 28), (28, 3, 1));
    assert_eq!(map_verse(Versification::Hebrew, Versification::English, 28, 3, 1), (28, 2, 28));
    assert_eq!(map_verse(Versification::English, Versification::Hebrew, 38, 4, 1), (38, 3, 19));
    assert_eq!(map_verse(Versification::Hebrew, Versification::English, 38, 3, 19), (38, 4, 1));
    assert_eq!(map_verse(Versification::English, Versification::Synodal, 31, 1, 17), (31, 2, 1));
    assert_eq!(map_verse(Versification::English, Versification::English, 18, 23, 1), (18, 23, 1));
}

#[test]
fn versification_detects_synodal_and_aligns_parallel_passages() {
    let dir = std::env::temp_dir().join(format!("bible-versification-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut verses = Vec::new();
    for v in 1..=9 {
        verses.push(Verse { book: 18, chapter: 3, verse: v, text: format!("Syn Ps 3:{v}"), red_letter: Vec::new() });
    }
    for v in 1..=6 {
        verses.push(Verse { book: 18, chapter: 22, verse: v, text: format!("Господь — Пастырь мой ({v})"), red_letter: Vec::new() });
    }
    for v in 1..=10 {
        verses.push(Verse { book: 18, chapter: 23, verse: v, text: format!("Syn Ps 23:{v}"), red_letter: Vec::new() });
    }
    for v in 1..=21 {
        verses.push(Verse { book: 18, chapter: 50, verse: v, text: format!("Syn Ps 50:{v}"), red_letter: Vec::new() });
    }
    for v in 1..=100 {
        verses.push(Verse { book: 42, chapter: 1, verse: v, text: format!("Syn Jn 1:{v}"), red_letter: Vec::new() });
    }
    let syn_info = BibleInfo {
        id: "syn".into(),
        name: "Synodal".into(),
        abbreviation: "SYN".into(),
        language: "ru".into(),
        bundled: false,
        versification: Versification::English,
        license: None,
        copyright: None,
        publisher: None,
        licensed: false,
        online: false,
    };
    let mut syn = Bible::new(syn_info, verses);
    syn.info.versification = detect_versification(&syn);
    assert_eq!(syn.info.versification, Versification::Synodal);

    let bibles_dir = dir.join("bibles");
    std::fs::create_dir_all(&bibles_dir).unwrap();
    std::fs::write(bibles_dir.join("syn.tsv.gz"), syn.to_tsv_gz().unwrap()).unwrap();
    let store = Bibles::new(Some(bibles_dir));
    let listed = store.list();
    assert_eq!(listed.iter().find(|b| b.id == "syn").unwrap().versification, Versification::Synodal);
    let p = passage(&store, "Ps 23:1", "kjv", Some("syn"));
    assert_eq!(p.slides.len(), 1);
    assert!(p.slides[0].text.contains("shepherd"));
    assert_eq!(p.slides[0].parallel, "Господь — Пастырь мой (1)");
    assert_eq!(p.slides[0].caption, "Psalms 23:1 (KJV), 22:1 (SYN)");

    let updated = store.set_versification("syn", Versification::English).unwrap();
    assert_eq!(updated.versification, Versification::English);
    let p2 = passage(&store, "Ps 23:1", "kjv", Some("syn"));
    assert_eq!(p2.slides[0].parallel, "Syn Ps 23:1");
    assert_eq!(p2.slides[0].caption, "Psalms 23:1 (KJV, SYN)");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn forgiving_references_handle_spaces_v_open_ranges_and_plus() {
    let john = 42;
    assert_eq!(parse_reference("jn 3 16").unwrap(), [span(john, (3, 16), (3, 16))]);
    assert_eq!(parse_reference("jn 3 16-18").unwrap(), [span(john, (3, 16), (3, 18))]);
    assert_eq!(parse_reference("John 3v16").unwrap(), [span(john, (3, 16), (3, 16))]);
    assert_eq!(parse_reference("John 3:16-").unwrap(), [span(john, (3, 16), (3, END))]);
    assert_eq!(parse_reference("Gen 1:1-2+5").unwrap(), [span(0, (1, 1), (1, 2)), span(0, (1, 5), (1, 5))]);
}

#[test]
fn full_text_search_supports_phrases_negation_or_scopes_and_all_bibles() {
    let bibles = Bibles::default();
    let phrase = search_bibles(&bibles, "\"for god so loved\"", Some("kjv"), SearchScope::All, 20);
    assert_eq!(phrase.total, 1);
    assert_eq!((phrase.hits[0].book, phrase.hits[0].chapter, phrase.hits[0].verse), (42, 3, 16));

    let excluded = search_bibles(&bibles, "shepherd -want", Some("kjv"), SearchScope::Book { book: 18 }, 20);
    assert!(excluded.hits.iter().all(|h| !(h.book == 18 && h.chapter == 23 && h.verse == 1)));

    let either = search_bibles(&bibles, "\"jesus wept\" OR \"for god so loved\"", Some("kjv"), SearchScope::NewTestament, 20);
    assert_eq!(either.total, 2);

    let ot_only = search_bibles(&bibles, "\"jesus wept\"", Some("kjv"), SearchScope::OldTestament, 20);
    assert_eq!(ot_only.total, 0);

    let numeric = search_bibles(&bibles, "forty days", Some("kjv"), SearchScope::All, 50);
    assert!(numeric.total > 5);

    let all = search_bibles(&bibles, "pagsinta sanglibutan", None, SearchScope::All, 20);
    assert!(all.hits.iter().any(|h| h.translation == "adb1905" && h.book == 42 && h.chapter == 3 && h.verse == 16));
}

#[test]
fn verse_stepping_moves_across_verses_chapters_and_appends() {
    let bibles = Bibles::default();
    let next = step_reference(&bibles, "John 3:16", "kjv", VerseStep::NextVerse).unwrap();
    assert_eq!(next.reference, "John 3:17");
    assert_eq!(next.focus_label, "John 3:17");

    let cross = step_reference(&bibles, "John 3:36", "kjv", VerseStep::NextVerse).unwrap();
    assert_eq!(cross.reference, "John 4:1");

    let back = step_reference(&bibles, "John 4:1", "kjv", VerseStep::PrevVerse).unwrap();
    assert_eq!(back.reference, "John 3:36");

    let appended = step_reference(&bibles, "John 3:16", "kjv", VerseStep::AppendNext).unwrap();
    assert_eq!(appended.reference, "John 3:16–17");
    assert_eq!(appended.focus_index, 1);
    assert_eq!(appended.focus_label, "John 3:17");

    let appended2 = step_reference(&bibles, &appended.reference, "kjv", VerseStep::AppendNext).unwrap();
    assert_eq!(appended2.reference, "John 3:16–18");

    let shrunk = step_reference(&bibles, &appended2.reference, "kjv", VerseStep::ShrinkEnd).unwrap();
    assert_eq!(shrunk.reference, "John 3:16–17");

    let next_ch = step_reference(&bibles, "John 3:16", "kjv", VerseStep::NextChapter).unwrap();
    assert_eq!(next_ch.reference, "John 4:1");

    let prev_ch = step_reference(&bibles, "John 4:5", "kjv", VerseStep::PrevChapter).unwrap();
    assert_eq!(prev_ch.reference, "John 3:1");
}

#[test]
fn red_letter_imports_and_round_trips_through_tsv() {
    let dir = std::env::temp_dir().join(format!("bible-redletter-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut osis_verses = String::from("<verse osisID=\"John.11.25\">Jesus said, <q who=\"Jesus\">I am the resurrection</q>.</verse>");
    for v in 2..=120 {
        osis_verses.push_str(&format!("<verse osisID=\"John.1.{v}\">Plain verse {v}</verse>"));
    }
    let osis = format!("<osis><osisText osisIDWork=\"RED\" xml:lang=\"en\"><header><work><title>Red Letter</title></work></header>{osis_verses}</osisText></osis>");
    std::fs::write(dir.join("red.xml"), osis).unwrap();
    let mut b = import_file(&dir.join("red.xml")).unwrap();
    b.info.id = "red".into();
    let v = &b.chapter(42, 11)[0];
    assert_eq!(v.text, "Jesus said, I am the resurrection.");
    assert_eq!(v.red_letter, vec![(12, 33)]);
    let reloaded = Bible::from_tsv_gz(&b.to_tsv_gz().unwrap(), false).unwrap();
    assert_eq!(reloaded.chapter(42, 11)[0].red_letter, vec![(12, 33)]);

    let mut usfm = String::from("\\id JHN\n\\c 14\n\\v 6 Jesus said, \\wj I am the way\\wj*.\n");
    for v in 7..=120 {
        usfm.push_str(&format!("\\v {v} Plain {v}\n"));
    }
    std::fs::write(dir.join("jhn.usfm"), usfm).unwrap();
    let ub = import_file(&dir.join("jhn.usfm")).unwrap();
    let uv = &ub.chapter(42, 14)[0];
    assert_eq!(uv.text, "Jesus said, I am the way.");
    assert_eq!(uv.red_letter, vec![(12, 24)]);

    let mut zef = String::from("<VERS vnumber=\"1\">He said, <STYLE css=\"color:#ff0000\">Follow me</STYLE>.</VERS>");
    for v in 2..=120 {
        zef.push_str(&format!("<VERS vnumber=\"{v}\">Plain {v}</VERS>"));
    }
    let zefania = format!("<XMLBIBLE biblename=\"Zef Red\"><BIBLEBOOK bnumber=\"43\"><CHAPTER cnumber=\"1\">{zef}</CHAPTER></BIBLEBOOK></XMLBIBLE>");
    std::fs::write(dir.join("zef.xml"), zefania).unwrap();
    let zb = import_file(&dir.join("zef.xml")).unwrap();
    let zv = &zb.chapter(42, 1)[0];
    assert_eq!(zv.text, "He said, Follow me.");
    assert_eq!(zv.red_letter, vec![(9, 18)]);

    let kjv = passage(&Bibles::default(), "John 3:16", "kjv", None);
    assert_eq!(kjv.slides[0].red_letter, vec![(0, kjv.slides[0].text.chars().count())]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn opensong_beblia_usfx_and_catalogue_load_cleanly() {
    let mut os_verses = String::new();
    for v in 1..=120 {
        os_verses.push_str(&format!("<v n=\"{v}\">OpenSong verse {v}</v>"));
    }
    let opensong = format!("<bible name=\"OpenSong Test\" abbreviation=\"OST\"><b n=\"John\"><c n=\"1\">{os_verses}</c></b></bible>");
    let os_bible = import_bytes(opensong.as_bytes(), "ost").unwrap();
    assert_eq!(os_bible.info.abbreviation, "OST");
    assert_eq!(os_bible.chapter(42, 1)[0].text, "OpenSong verse 1");

    let mut beb_verses = String::new();
    for v in 1..=120 {
        beb_verses.push_str(&format!("<verse number=\"{v}\">Beblia verse {v}</verse>"));
    }
    let beblia = format!("<bible translation=\"Beblia Test\"><testament name=\"New\"><book number=\"43\"><chapter number=\"1\">{beb_verses}</chapter></book></testament></bible>");
    let beb_bible = import_bytes(beblia.as_bytes(), "beb").unwrap();
    assert_eq!(beb_bible.chapter(42, 1)[0].text, "Beblia verse 1");

    let mut usfx_verses = String::from("<v id=\"1\"/><wj>I am the way</wj><ve/>");
    for v in 2..=120 {
        usfx_verses.push_str(&format!("<v id=\"{v}\"/>USFX verse {v}<ve/>"));
    }
    let usfx = format!("<usfx><book id=\"JHN\"><c id=\"14\"/>{usfx_verses}</book></usfx>");
    let usfx_bible = import_bytes(usfx.as_bytes(), "usfx").unwrap();
    assert_eq!(usfx_bible.chapter(42, 14)[0].text, "I am the way");
    assert_eq!(usfx_bible.chapter(42, 14)[0].red_letter, vec![(0, 12)]);

    let list = catalogue();
    assert!(list.len() >= 10);
    assert!(catalogue_entry("web").is_some());
    assert!(catalogue_entry("synodal").is_some_and(|e| e.versification == Versification::Synodal));
}

#[test]
fn online_parsers_and_local_cache_work_offline_and_licensed_packs_enforce_flags() {
    let helloao = r#"{"chapter":{"content":[{"type":"verse","number":16,"content":[{"text":"For God so loved the world","wordsOfJesus":true}]}]}}"#;
    let hv = parse_helloao_chapter(42, 3, helloao).unwrap();
    assert_eq!(hv.len(), 1);
    assert_eq!(hv[0].text, "For God so loved the world");
    assert_eq!(hv[0].red_letter, vec![(0, 26)]);

    let esv = r#"{"passages":["[16] For God so loved the world. [17] For God did not send his Son."]}"#;
    let ev = parse_esv_response(42, 3, esv).unwrap();
    assert_eq!(ev.len(), 2);
    assert_eq!(ev[0].verse, 16);
    assert_eq!(ev[1].verse, 17);

    let apib = r#"{"data":{"content":"[1] The LORD is my shepherd; I shall not want. [2] He makes me lie down."}}"#;
    let av = parse_api_bible_chapter(18, 23, apib).unwrap();
    assert_eq!(av.len(), 2);
    assert_eq!(av[0].text, "The LORD is my shepherd; I shall not want.");

    let dir = std::env::temp_dir().join(format!("bible-online-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = OnlineSourcesConfig {
        esv_key: "test-token".into(),
        api_bible_key: String::new(),
        enabled: vec![OnlineBible {
            id: "online:esv".into(),
            source: OnlineSourceKind::Esv,
            remote_id: "esv".into(),
            name: "English Standard Version".into(),
            abbreviation: "ESV".into(),
            language: "en".into(),
            licensed: true,
            copyright: Some("ESV Copyright".into()),
        }],
    };
    save_online_config(&dir, &cfg).unwrap();
    store_cached_chapter(&dir, "online:esv", 42, 3, &ev, 0).unwrap();

    let store = Bibles::new(Some(dir.clone()));
    assert!(store.is_licensed("online:esv"));
    assert!(store.list().iter().any(|b| b.id == "online:esv" && b.online && b.licensed));
    let p = passage(&store, "John 3:16-17", "online:esv", None);
    assert_eq!(p.slides.len(), 2);
    assert_eq!(p.slides[0].text, "For God so loved the world.");

    let cleared = clear_online_cache(&dir).unwrap();
    assert_eq!(cleared, 1);
    store.invalidate(Some("online:esv"));
    let uncached = passage(&store, "John 3:16", "online:esv", None);
    assert!(uncached.slides.is_empty());
    assert!(uncached.warning.unwrap().contains("not cached yet"));

    let mut zip_buf = std::io::Cursor::new(Vec::new());
    {
        use std::io::Write;
        let mut zw = zip::ZipWriter::new(&mut zip_buf);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("manifest.json", opts).unwrap();
        zw.write_all(br#"{"id":"niv-pack","name":"New International Version","abbreviation":"NIV","language":"en","license":"Licensed","copyright":"NIV Copyright","publisher":"Biblica","licensed":true}"#).unwrap();
        zw.start_file("43JHN.usfm", opts).unwrap();
        let mut usfm = String::from("\\id JHN\n\\c 3\n");
        for v in 1..=120 {
            usfm.push_str(&format!("\\v {v} Licensed verse {v}\n"));
        }
        zw.write_all(usfm.as_bytes()).unwrap();
        zw.finish().unwrap();
    }
    let pack = import_bytes(zip_buf.get_ref(), "pack").unwrap();
    let info = store.install(pack, None).unwrap();
    assert_eq!(info.id, "niv-pack");
    assert!(info.licensed);
    assert_eq!(info.publisher.as_deref(), Some("Biblica"));
    assert!(store.is_licensed("niv-pack"));
    std::fs::remove_dir_all(&dir).unwrap();
}
