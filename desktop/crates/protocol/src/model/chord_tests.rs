use serde_json::Value;

use super::*;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../../fixtures/chord-math.json")).unwrap()
}

fn text(case: &Value, field: &str) -> Option<String> {
    case[field].as_str().map(str::to_string)
}

#[test]
fn transposes_chords_and_respells_them() {
    for case in fixtures()["transpose"].as_array().unwrap() {
        let flats = case["flats"].as_bool();
        let got = transpose_chord(case["chord"].as_str().unwrap(), case["semitones"].as_i64().unwrap() as i32, flats);
        assert_eq!(got, case["out"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn measures_the_distance_between_keys() {
    for case in fixtures()["keys"].as_array().unwrap() {
        let from = parse_key(case["from"].as_str().unwrap());
        let to = parse_key(case["to"].as_str().unwrap());
        let got = from.zip(to).map(|(from, to)| key_shift(from, to));
        assert_eq!(got.map(i64::from), case["shift"].as_i64(), "{case}");
    }
}

#[test]
fn writes_nashville_numbers_from_the_major_tonic() {
    for case in fixtures()["nashville"].as_array().unwrap() {
        let key = parse_key(case["key"].as_str().unwrap()).unwrap();
        assert_eq!(nashville_chord(case["chord"].as_str().unwrap(), key), case["out"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn plans_follow_style_keys_and_capo() {
    for case in fixtures()["plans"].as_array().unwrap() {
        let style: ChordStyle = serde_json::from_value(case["style"].clone()).unwrap();
        let (source, play, first) = (text(case, "source"), text(case, "play"), text(case, "first"));
        let plan = ChordPlan::new(style, source.as_deref(), play.as_deref(), case["capo"].as_u64().unwrap() as u8, first.as_deref());
        assert_eq!(plan.apply(case["chord"].as_str().unwrap()), case["out"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn a_plan_without_a_move_is_unchanged() {
    assert!(ChordPlan::new(ChordStyle::Letters, Some("G"), Some("G"), 5, None).is_unchanged());
    assert!(ChordPlan::new(ChordStyle::Letters, None, None, 0, None).is_unchanged());
    assert!(!ChordPlan::new(ChordStyle::Nashville, Some("G"), None, 0, None).is_unchanged());
    assert_eq!(first_chord_of(["N.C.", "Am", "G"]), Some("Am"));
}

#[test]
fn keys_round_trip_through_their_names() {
    assert_eq!(format_key(parse_key("Bb").unwrap(), true), "Bb");
    assert_eq!(format_key(shift_key(parse_key("Em").unwrap(), 3), true), "Gm");
    assert_eq!(infer_key("F#m7"), parse_key("F#m"));
    assert!(parse_key("Hello").is_none());
}
