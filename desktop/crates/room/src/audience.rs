use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

pub const MAX_QUESTIONS: usize = 200;
pub const MAX_VOTERS: usize = 3000;
pub const QUESTION_TEXT: usize = 280;
const ASKS_PER_MINUTE: usize = 3;
const MINUTE_MS: i64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Approved,
    Hidden,
    Answered,
}

#[derive(Debug, Clone, Serialize)]
pub struct Poll {
    pub id: u64,
    pub question: String,
    pub options: Vec<String>,
    pub open: bool,
}

#[derive(Debug, Clone)]
struct Question {
    id: u64,
    name: String,
    text: String,
    at_ms: i64,
    status: Status,
    asker: String,
    voters: HashSet<String>,
}

#[derive(Default)]
pub struct Audience {
    poll: Option<Poll>,
    votes: HashMap<String, usize>,
    qa_open: bool,
    questions: Vec<Question>,
    next: u64,
    asked: HashMap<String, VecDeque<i64>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuestionView {
    pub id: u64,
    pub name: String,
    pub text: String,
    pub status: Status,
    pub votes: usize,
    pub mine: bool,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PollView {
    pub id: u64,
    pub question: String,
    pub options: Vec<String>,
    pub open: bool,
    pub counts: Option<Vec<usize>>,
    pub total: usize,
    pub mine: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudienceView {
    pub poll: Option<PollView>,
    pub qa_open: bool,
    pub questions: Vec<QuestionView>,
}

fn trimmed(text: &str, limit: usize) -> String {
    text.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(limit).collect::<String>().trim().to_string()
}

impl Audience {
    pub fn start_poll(&mut self, question: &str, options: &[String]) -> Result<(), String> {
        let question = trimmed(question, 140);
        let options: Vec<String> = options.iter().map(|o| trimmed(o, 60)).filter(|o| !o.is_empty()).collect();
        if question.is_empty() {
            return Err("Write the question first".into());
        }
        if !(2..=6).contains(&options.len()) {
            return Err("A poll needs from 2 to 6 answers".into());
        }
        self.next += 1;
        self.poll = Some(Poll { id: self.next, question, options, open: true });
        self.votes.clear();
        Ok(())
    }

    pub fn close_poll(&mut self) -> bool {
        self.poll.as_mut().is_some_and(|p| std::mem::replace(&mut p.open, false))
    }

    pub fn end_poll(&mut self) -> bool {
        self.votes.clear();
        self.poll.take().is_some()
    }

    pub fn vote(&mut self, client: &str, poll: u64, choice: usize) -> Result<(), String> {
        let Some(current) = self.poll.as_ref().filter(|p| p.id == poll && p.open) else {
            return Err("This poll is closed".into());
        };
        if choice >= current.options.len() {
            return Err("That answer is not in the poll".into());
        }
        if !self.votes.contains_key(client) && self.votes.len() >= MAX_VOTERS {
            return Err("This poll has all the votes it can take".into());
        }
        self.votes.insert(client.to_string(), choice);
        Ok(())
    }

    pub fn set_qa_open(&mut self, open: bool) -> bool {
        std::mem::replace(&mut self.qa_open, open) != open
    }

    pub fn ask(&mut self, client: &str, name: &str, text: &str, now_ms: i64) -> Result<(), String> {
        if !self.qa_open {
            return Err("Questions are closed right now".into());
        }
        let text = trimmed(text, QUESTION_TEXT);
        if text.is_empty() {
            return Err("Write your question first".into());
        }
        if self.questions.len() >= MAX_QUESTIONS {
            return Err("There are too many questions waiting".into());
        }
        let recent = self.asked.entry(client.to_string()).or_default();
        while recent.front().is_some_and(|at| now_ms - at > MINUTE_MS) {
            recent.pop_front();
        }
        if recent.len() >= ASKS_PER_MINUTE {
            return Err("You are asking very fast. Wait a moment.".into());
        }
        recent.push_back(now_ms);
        self.next += 1;
        self.questions.push(Question { id: self.next, name: trimmed(name, 40), text, at_ms: now_ms, status: Status::Pending, asker: client.into(), voters: HashSet::new() });
        Ok(())
    }

    pub fn moderate(&mut self, id: u64, status: Status) -> bool {
        self.questions.iter_mut().find(|q| q.id == id).is_some_and(|q| std::mem::replace(&mut q.status, status) != status)
    }

    pub fn remove_question(&mut self, id: u64) -> bool {
        let before = self.questions.len();
        self.questions.retain(|q| q.id != id);
        before != self.questions.len()
    }

    pub fn clear_questions(&mut self) -> bool {
        self.asked.clear();
        !std::mem::take(&mut self.questions).is_empty()
    }

    pub fn upvote(&mut self, client: &str, id: u64) -> Result<(), String> {
        let question = self.questions.iter_mut().find(|q| q.id == id && q.status == Status::Approved).ok_or("That question is not open for votes")?;
        if !question.voters.remove(client) {
            question.voters.insert(client.to_string());
        }
        Ok(())
    }

    pub fn question_text(&self, id: u64) -> Option<String> {
        self.questions.iter().find(|q| q.id == id).map(|q| q.text.clone())
    }

    pub fn poll_text(&self) -> Option<String> {
        let poll = self.poll.as_ref()?;
        let counts = self.counts(poll);
        let total: usize = counts.iter().sum();
        let lines = poll.options.iter().zip(&counts).map(|(option, count)| {
            let percent = if total == 0 { 0 } else { (count * 100 + total / 2) / total };
            format!("{option}: {percent}%")
        });
        Some(std::iter::once(poll.question.clone()).chain(lines).collect::<Vec<_>>().join("\n"))
    }

    fn counts(&self, poll: &Poll) -> Vec<usize> {
        let mut counts = vec![0; poll.options.len()];
        for choice in self.votes.values() {
            if let Some(slot) = counts.get_mut(*choice) {
                *slot += 1;
            }
        }
        counts
    }

    fn poll_view(&self, client: Option<&str>) -> Option<PollView> {
        let poll = self.poll.as_ref()?;
        let mine = client.and_then(|c| self.votes.get(c).copied());
        let counts = self.counts(poll);
        let show = client.is_none() || !poll.open || mine.is_some();
        Some(PollView { id: poll.id, question: poll.question.clone(), options: poll.options.clone(), open: poll.open, total: counts.iter().sum(), counts: show.then_some(counts), mine })
    }

    fn view_of(&self, question: &Question, client: Option<&str>) -> QuestionView {
        QuestionView { id: question.id, name: question.name.clone(), text: question.text.clone(), status: question.status, votes: question.voters.len(), mine: client.is_some_and(|c| question.voters.contains(c) || question.asker == c), at_ms: question.at_ms }
    }

    pub fn for_client(&self, client: &str) -> AudienceView {
        let mut questions: Vec<QuestionView> = self.questions.iter().filter(|q| q.status == Status::Approved || (q.status == Status::Pending && q.asker == client)).map(|q| self.view_of(q, Some(client))).collect();
        questions.sort_by(|a, b| b.votes.cmp(&a.votes).then(a.id.cmp(&b.id)));
        AudienceView { poll: self.poll_view(Some(client)), qa_open: self.qa_open, questions }
    }

    pub fn for_operator(&self) -> AudienceView {
        AudienceView { poll: self.poll_view(None), qa_open: self.qa_open, questions: self.questions.iter().map(|q| self.view_of(q, None)).collect() }
    }

    pub fn waiting(&self) -> usize {
        self.questions.iter().filter(|q| q.status == Status::Pending).count()
    }

    pub fn export(&self) -> String {
        let mut lines = Vec::new();
        for question in self.questions.iter().filter(|q| q.status != Status::Hidden) {
            let who = if question.name.is_empty() { String::new() } else { format!(" ({})", question.name) };
            lines.push(format!("{}{who}: {} votes", question.text, question.voters.len()));
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Vec<String> {
        ["Yes", "No", "Not sure"].map(String::from).to_vec()
    }

    #[test]
    fn a_poll_needs_a_question_and_two_to_six_answers() {
        let mut audience = Audience::default();
        assert!(audience.start_poll("", &options()).is_err());
        assert!(audience.start_poll("Ready?", &["Only one".into(), "  ".into()]).is_err());
        assert!(audience.start_poll("Ready?", &(0..7).map(|n| n.to_string()).collect::<Vec<_>>()).is_err());
        assert!(audience.start_poll("Ready?", &options()).is_ok());
    }

    #[test]
    fn each_phone_has_one_vote_that_it_may_change_until_the_poll_closes() {
        let mut audience = Audience::default();
        audience.start_poll("Ready?", &options()).unwrap();
        let id = audience.for_operator().poll.unwrap().id;
        audience.vote("a", id, 0).unwrap();
        audience.vote("a", id, 1).unwrap();
        audience.vote("b", id, 1).unwrap();
        assert!(audience.vote("c", id, 9).is_err());
        assert!(audience.vote("c", id + 1, 0).is_err());
        let view = audience.for_operator().poll.unwrap();
        assert_eq!((view.counts.unwrap(), view.total), (vec![0, 2, 0], 2));
        assert!(audience.for_client("c").poll.unwrap().counts.is_none(), "results wait for a vote");
        assert_eq!(audience.for_client("a").poll.unwrap().mine, Some(1));
        assert!(audience.close_poll());
        assert!(audience.vote("c", id, 0).is_err());
        assert!(audience.for_client("c").poll.unwrap().counts.is_some(), "a closed poll shows everyone");
    }

    #[test]
    fn results_can_be_turned_into_text_for_the_screen() {
        let mut audience = Audience::default();
        audience.start_poll("Ready?", &options()).unwrap();
        let id = audience.for_operator().poll.unwrap().id;
        assert_eq!(audience.poll_text().unwrap(), "Ready?\nYes: 0%\nNo: 0%\nNot sure: 0%");
        audience.vote("a", id, 0).unwrap();
        audience.vote("b", id, 0).unwrap();
        audience.vote("c", id, 1).unwrap();
        assert_eq!(audience.poll_text().unwrap(), "Ready?\nYes: 67%\nNo: 33%\nNot sure: 0%");
    }

    #[test]
    fn questions_wait_for_the_operator_before_everyone_sees_them() {
        let mut audience = Audience::default();
        assert!(audience.ask("a", "Ann", "Why?", 0).is_err(), "closed");
        audience.set_qa_open(true);
        audience.ask("a", "Ann", "  Why?  ", 0).unwrap();
        assert!(audience.ask("a", "Ann", "   ", 1).is_err());
        assert_eq!(audience.waiting(), 1);
        assert_eq!(audience.for_client("a").questions.len(), 1, "the asker sees their own");
        assert!(audience.for_client("b").questions.is_empty());
        let id = audience.for_operator().questions[0].id;
        assert!(audience.upvote("b", id).is_err());
        assert!(audience.moderate(id, Status::Approved));
        audience.upvote("b", id).unwrap();
        audience.upvote("c", id).unwrap();
        audience.upvote("c", id).unwrap();
        let seen = audience.for_client("b").questions;
        assert_eq!((seen[0].votes, seen[0].mine, seen[0].text.as_str()), (1, true, "Why?"));
        assert!(audience.moderate(id, Status::Hidden));
        assert!(audience.for_client("b").questions.is_empty());
        assert_eq!(audience.question_text(id).unwrap(), "Why?");
    }

    #[test]
    fn asking_is_rate_limited_and_the_list_is_bounded() {
        let mut audience = Audience::default();
        audience.set_qa_open(true);
        for n in 0..ASKS_PER_MINUTE {
            audience.ask("a", "", "q", n as i64).unwrap();
        }
        assert!(audience.ask("a", "", "q", 10).is_err());
        assert!(audience.ask("a", "", "q", MINUTE_MS + 10).is_ok());
        assert!(audience.clear_questions());
        assert!(audience.for_operator().questions.is_empty());
    }

    #[test]
    fn approved_questions_sort_by_votes_and_export_lists_them() {
        let mut audience = Audience::default();
        audience.set_qa_open(true);
        audience.ask("a", "Ann", "First", 0).unwrap();
        audience.ask("b", "", "Second", 1).unwrap();
        let ids: Vec<u64> = audience.for_operator().questions.iter().map(|q| q.id).collect();
        for id in &ids {
            audience.moderate(*id, Status::Approved);
        }
        audience.upvote("x", ids[1]).unwrap();
        assert_eq!(audience.for_client("z").questions[0].text, "Second");
        assert_eq!(audience.export(), "First (Ann): 0 votes\nSecond: 1 votes");
    }
}
