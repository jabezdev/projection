use std::collections::HashMap;
use std::io::{Read, Write};

use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

use crate::books::{by_code, by_osis};
use crate::reference::Span;

pub const KEPT: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub span: Span,
    pub votes: i32,
}

#[derive(Debug, Default)]
pub struct CrossRefs {
    links: HashMap<(u8, u16, u16), Vec<Link>>,
}

fn place(text: &str) -> Option<(u8, u16, u16)> {
    let mut parts = text.trim().split('.');
    let name = parts.next()?;
    let book = by_osis(name).or_else(|| by_code(name))?;
    Some((book, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

fn target(text: &str) -> Option<Span> {
    let (from, to) = text.split_once('-').map_or((text, text), |(a, b)| (a, b));
    let (from, to) = (place(from)?, place(to)?);
    (from.0 == to.0 && (from.1, from.2) <= (to.1, to.2)).then_some(Span { book: from.0, from: (from.1, from.2), to: (to.1, to.2) })
}

impl CrossRefs {
    pub fn from_openbible(text: &str) -> Self {
        let mut links: HashMap<(u8, u16, u16), Vec<Link>> = HashMap::new();
        for line in text.lines() {
            let mut cols = line.split('\t');
            let (Some(from), Some(to), Some(votes)) = (cols.next(), cols.next(), cols.next()) else { continue };
            let (Some(from), Some(span), Ok(votes)) = (place(from), target(to), votes.trim().parse::<i32>()) else { continue };
            if votes > 0 {
                links.entry(from).or_default().push(Link { span, votes });
            }
        }
        Self::kept(links)
    }

    fn kept(mut links: HashMap<(u8, u16, u16), Vec<Link>>) -> Self {
        for list in links.values_mut() {
            list.sort_by(|a, b| b.votes.cmp(&a.votes).then(a.span.book.cmp(&b.span.book)).then(a.span.from.cmp(&b.span.from)));
            list.truncate(KEPT);
        }
        Self { links }
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    pub fn of(&self, book: u8, chapter: u16, verse: u16) -> &[Link] {
        self.links.get(&(book, chapter, verse)).map_or(&[], Vec::as_slice)
    }

    pub fn to_gz(&self) -> Result<Vec<u8>> {
        let mut out = GzEncoder::new(Vec::new(), Compression::best());
        let mut keys: Vec<_> = self.links.keys().copied().collect();
        keys.sort();
        for key in keys {
            for link in &self.links[&key] {
                let (s, e) = (link.span.from, link.span.to);
                writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", key.0, key.1, key.2, link.span.book, s.0, s.1, e.0, e.1, link.votes)?;
            }
        }
        Ok(out.finish()?)
    }

    pub fn from_gz(bytes: &[u8]) -> Result<Self> {
        let mut text = String::new();
        GzDecoder::new(bytes).read_to_string(&mut text).context("read cross references")?;
        let mut links: HashMap<(u8, u16, u16), Vec<Link>> = HashMap::new();
        for line in text.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            let [b, c, v, tb, c1, v1, c2, v2, votes] = cols[..] else { continue };
            let (Ok(b), Ok(c), Ok(v), Ok(tb), Ok(c1), Ok(v1), Ok(c2), Ok(v2), Ok(votes)) = (b.parse(), c.parse(), v.parse(), tb.parse(), c1.parse(), v1.parse(), c2.parse(), v2.parse(), votes.parse()) else { continue };
            links.entry((b, c, v)).or_default().push(Link { span: Span { book: tb, from: (c1, v1), to: (c2, v2) }, votes });
        }
        Ok(Self::kept(links))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "From Verse\tTo Verse\tVotes\nGen.1.1\tProv.8.22-Prov.8.30\t59\nGen.1.1\tJohn.1.1\t120\nGen.1.1\tHeb.11.3\t0\nGen.1.1\tNowhere.1.1\t5\nGen.1.1\tJohn.1.3-Gen.1.1\t9\nJohn.1.1\tGen.1.1\t80\n";

    #[test]
    fn links_are_read_ranked_and_filtered() {
        let refs = CrossRefs::from_openbible(SAMPLE);
        let genesis: Vec<_> = refs.of(0, 1, 1).iter().map(|l| (l.span.book, l.span.from, l.span.to, l.votes)).collect();
        assert_eq!(genesis, [(42, (1, 1), (1, 1), 120), (19, (8, 22), (8, 30), 59)]);
        assert_eq!(refs.of(42, 1, 1)[0].span.book, 0);
        assert!(refs.of(0, 2, 1).is_empty());
    }

    #[test]
    fn only_the_best_links_are_kept_and_they_survive_a_round_trip() {
        let many: String = (1..=30).map(|n| format!("Gen.1.1\tPs.{n}.1\t{n}\n")).collect();
        let refs = CrossRefs::from_openbible(&many);
        assert_eq!(refs.of(0, 1, 1).len(), KEPT);
        assert_eq!(refs.of(0, 1, 1)[0].votes, 30);
        let again = CrossRefs::from_gz(&refs.to_gz().unwrap()).unwrap();
        assert_eq!(again.of(0, 1, 1), refs.of(0, 1, 1));
    }

    #[test]
    fn a_file_without_links_is_empty() {
        assert!(CrossRefs::from_openbible("not\ta\tlist\n").is_empty());
    }
}
