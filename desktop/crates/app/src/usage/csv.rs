use persistence::UsageSong;

fn quoted(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) { format!("\"{}\"", value.replace('"', "\"\"")) } else { value.to_string() }
}

pub fn report_csv(songs: &[UsageSong], only_ccli: bool, last_used: impl Fn(i64) -> String) -> String {
    let mut out = String::from("CCLI Song #,Title,Times used,Last used\r\n");
    for song in songs.iter().filter(|s| !only_ccli || s.ccli.is_some()) {
        out.push_str(&format!("{},{},{},{}\r\n", quoted(song.ccli.as_deref().unwrap_or("")), quoted(&song.title), song.count, last_used(song.last_ms)));
    }
    out
}

pub fn day(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(title: &str, ccli: Option<&str>, count: u32) -> UsageSong {
        UsageSong { song_id: title.into(), title: title.into(), ccli: ccli.map(String::from), count, last_ms: 1_793_491_200_000 }
    }

    #[test]
    fn days_are_calendar_dates() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(1_793_491_200_000), "2026-11-01");
        assert_eq!(day(1_709_164_800_000), "2024-02-29");
    }

    #[test]
    fn the_csv_quotes_titles_and_can_leave_out_songs_without_a_number() {
        let songs = [song("Amazing Grace, My Chains", Some("22025"), 3), song("Home made", None, 1), song("Say \"yes\"", Some("7"), 2)];
        let all = report_csv(&songs, false, day);
        assert_eq!(all.lines().count(), 4);
        assert!(all.starts_with("CCLI Song #,Title,Times used,Last used\r\n"));
        assert!(all.contains("22025,\"Amazing Grace, My Chains\",3,2026-11-01\r\n"));
        assert!(all.contains(",Home made,1,"));
        let reported = report_csv(&songs, true, day);
        assert!(!reported.contains("Home made") && reported.contains("7,\"Say \"\"yes\"\"\",2,"));
    }
}
