use super::*;

#[test]
fn replies_are_told_apart() {
    assert_eq!(parse(r#"{"ready":true,"title":"PowerPoint Slide Show - a.pptx","count":3,"slide":1}"#), Some(Reply::Ready("PowerPoint Slide Show - a.pptx".into(), State { slide: 1, count: 3, ended: false })));
    assert_eq!(parse(r#"{"slide":2,"count":3,"ended":true}"#), Some(Reply::State(State { slide: 2, count: 3, ended: true })));
    assert_eq!(parse(r#"{"error":"Every slide in this deck is hidden"}"#), Some(Reply::Failed("Every slide in this deck is hidden".into())));
    assert_eq!(parse("not json"), None);
}

#[test]
fn steps_are_one_short_line_each() {
    let lines: Vec<String> = [Step::Next, Step::Previous, Step::First, Step::Last, Step::Goto(4), Step::Poll].into_iter().map(Step::line).collect();
    assert_eq!(lines, ["next", "previous", "first", "last", "goto 4", "state"]);
}

#[cfg(unix)]
fn fake(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    command
}

#[cfg(unix)]
const GOOD: &str = r#"echo '{"ready":true,"title":"Show","count":5,"slide":1}'; n=1; while read line; do case "$line" in next) n=$((n+1));; quit) exit 0;; esac; echo "{\"slide\":$n,\"count\":5,\"ended\":false}"; done"#;

#[cfg(unix)]
#[test]
fn a_started_show_reports_its_slide_after_each_step() {
    let show = Show::start(fake(GOOD)).unwrap();
    assert_eq!((show.title(), show.state().slide, show.state().count), ("Show", 1, 5));
    show.send(Step::Next);
    show.send(Step::Next);
    let deadline = Instant::now() + Duration::from_secs(5);
    while show.state().slide < 3 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(show.state().slide, 3);
    assert!(!show.state().ended);
}

#[cfg(unix)]
#[test]
fn a_show_that_cannot_start_says_why() {
    let why = Show::start(fake(r#"echo '{"error":"PowerPoint is busy"}'"#)).err().unwrap();
    assert_eq!(why, "PowerPoint is busy");
    let closed = Show::start(fake("exit 0")).err().unwrap();
    assert!(closed.contains("closed before"), "{closed}");
}

#[cfg(unix)]
#[test]
fn a_show_that_exits_is_marked_ended() {
    let show = Show::start(fake(r#"echo '{"ready":true,"title":"Show","count":2,"slide":1}'; read line"#)).unwrap();
    show.send(Step::Next);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !show.state().ended && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(show.state().ended);
}
