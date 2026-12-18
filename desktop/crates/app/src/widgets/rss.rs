use quick_xml::events::Event;
use quick_xml::Reader;

const LONGEST: usize = 220;

pub fn headlines(xml: &str, count: usize) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    let (mut in_entry, mut in_title) = (false, false);
    let mut title = String::new();
    while found.len() < count {
        match reader.read_event() {
            Ok(Event::Start(element)) => match element.local_name().as_ref() {
                "item" | "entry" => (in_entry, title) = (true, String::new()),
                "title" if in_entry => (in_title, title) = (true, String::new()),
                _ => {}
            },
            Ok(Event::Text(text)) if in_title => title.push_str(&text.xml10_content()),
            Ok(Event::CData(text)) if in_title => title.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) if in_title => {
                if let Some(text) = reference.resolve_char_ref().ok().flatten().map(String::from).or_else(|| quick_xml::escape::resolve_predefined_entity(&reference).map(str::to_string)) {
                    title.push_str(&text);
                }
            }
            Ok(Event::End(element)) => match element.local_name().as_ref() {
                "title" if in_title => {
                    in_title = false;
                    let clean = tidy(&title);
                    if !clean.is_empty() {
                        found.push(clean);
                    }
                    in_entry = false;
                }
                "item" | "entry" => in_entry = false,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    found
}

fn tidy(raw: &str) -> String {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= LONGEST {
        return text;
    }
    let cut: String = text.chars().take(LONGEST).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::headlines;

    const RSS: &str = r#"<?xml version="1.0"?><rss><channel><title>Feed name</title>
        <item><title>Rain &amp; wind &#8211; stay safe</title><link>x</link></item>
        <item><title><![CDATA[ Church   picnic
        on Saturday ]]></title></item>
        <item><description>no title</description></item>
        <item><title>Third</title></item></channel></rss>"#;

    #[test]
    fn rss_headlines_skip_the_feed_title_and_tidy_text() {
        assert_eq!(headlines(RSS, 5), ["Rain & wind – stay safe", "Church picnic on Saturday", "Third"]);
        assert_eq!(headlines(RSS, 2).len(), 2);
    }

    #[test]
    fn atom_entries_read_the_same_way() {
        let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Site</title><entry><title type="text">First post</title><link href="x"/></entry><entry><title>Second</title></entry></feed>"#;
        assert_eq!(headlines(atom, 5), ["First post", "Second"]);
    }

    #[test]
    fn broken_or_empty_feeds_give_nothing() {
        assert!(headlines("<html><body>Not a feed", 5).is_empty());
        assert!(headlines("", 5).is_empty());
    }

    #[test]
    fn long_headlines_are_cut() {
        let xml = format!("<rss><item><title>{}</title></item></rss>", "word ".repeat(100));
        let found = headlines(&xml, 1);
        assert!(found[0].chars().count() <= 221 && found[0].ends_with('…'));
    }
}
