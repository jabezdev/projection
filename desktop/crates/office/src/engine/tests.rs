use super::*;

fn only(powerpoint: bool, word: bool, libreoffice: bool) -> Availability {
    Availability { powerpoint, word, libreoffice }
}

#[test]
fn microsoft_formats_prefer_office_and_fall_back_to_libreoffice() {
    assert_eq!(choose(Kind::Slides, "pptx", only(true, true, true)), vec![Engine::PowerPoint, Engine::LibreOffice]);
    assert_eq!(choose(Kind::Slides, "pptx", only(false, true, true)), vec![Engine::LibreOffice]);
    assert_eq!(choose(Kind::Document, "docx", only(true, true, true)), vec![Engine::Word, Engine::LibreOffice]);
    assert_eq!(choose(Kind::Document, "doc", only(true, false, false)), Vec::<Engine>::new());
}

#[test]
fn open_formats_prefer_libreoffice() {
    assert_eq!(choose(Kind::Slides, "odp", only(true, true, true)), vec![Engine::LibreOffice, Engine::PowerPoint]);
    assert_eq!(choose(Kind::Document, "odt", only(true, true, true)), vec![Engine::LibreOffice, Engine::Word]);
}

#[test]
fn file_kinds_follow_the_extension() {
    assert_eq!(kind_of(Path::new("a/Sermon.PPTX")), Some(Kind::Slides));
    assert_eq!(kind_of(Path::new("Order.docx")), Some(Kind::Document));
    assert_eq!(kind_of(Path::new("song.mp3")), None);
}

#[test]
fn profile_addresses_escape_spaces_and_drive_letters() {
    assert_eq!(file_url(Path::new(r"C:\Users\Church Office\profile")), "file:///C:/Users/Church%20Office/profile");
    assert_eq!(file_url(Path::new("/tmp/palto office")), "file:///tmp/palto%20office");
}

#[test]
fn nothing_installed_gives_an_error_that_says_what_to_do() {
    let problem = convert_to_pdf(Path::new("Deck.pptx"), &std::env::temp_dir(), Availability::default()).unwrap_err();
    assert!(problem.contains("Install LibreOffice"), "{problem}");
    let other = convert_to_pdf(Path::new("song.mp3"), &std::env::temp_dir(), Availability::default()).unwrap_err();
    assert!(other.contains(".pptx"), "{other}");
}

#[test]
fn libreoffice_turns_a_document_into_a_pdf_when_it_is_installed() {
    if libreoffice().is_none() {
        return;
    }
    let deck = std::env::temp_dir().join(format!("palto-office-{}.fodt", std::process::id()));
    std::fs::write(&deck, "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\" office:mimetype=\"application/vnd.oasis.opendocument.text\"><office:body><office:text><text:p>Welcome</text:p></office:text></office:body></office:document>").unwrap();
    let out = std::env::temp_dir().join(format!("palto-office-pdf-{}", std::process::id()));
    let (pdf, engine) = convert_to_pdf(&deck, &out, only(false, false, true)).unwrap();
    assert_eq!(engine, Engine::LibreOffice);
    assert!(std::fs::read(pdf).unwrap().starts_with(b"%PDF"));
}
