use serde::{Deserialize, Serialize};

pub const FEED_COUNT: u8 = 5;
pub const WEATHER_DAYS: u8 = 3;
pub const WAITING: &str = "Waiting for the first update. PALTO fetches it in the background.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Widget {
    Quiz {
        #[serde(default)]
        questions: Vec<QuizQuestion>,
    },
    Feed {
        url: String,
        #[serde(default = "feed_count")]
        count: u8,
    },
    Weather {
        place: String,
        #[serde(default = "weather_days")]
        days: u8,
        #[serde(default)]
        fahrenheit: bool,
    },
    Giving {
        label: String,
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct QuizQuestion {
    pub prompt: String,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WidgetCache {
    pub at_ms: i64,
    pub steps: Vec<String>,
}

fn feed_count() -> u8 {
    FEED_COUNT
}

fn weather_days() -> u8 {
    WEATHER_DAYS
}

impl Widget {
    pub fn label(&self) -> &'static str {
        match self {
            Widget::Quiz { .. } => "Quiz",
            Widget::Feed { .. } => "News feed",
            Widget::Weather { .. } => "Weather",
            Widget::Giving { .. } => "Giving",
        }
    }

    pub fn default_title(&self) -> String {
        match self {
            Widget::Weather { place, .. } if !place.trim().is_empty() => format!("Weather: {}", place.trim()),
            Widget::Feed { url, .. } if !url.trim().is_empty() => format!("News: {}", host(url)),
            Widget::Giving { label, .. } if !label.trim().is_empty() => label.trim().to_string(),
            other => other.label().to_string(),
        }
    }

    pub fn is_online(&self) -> bool {
        matches!(self, Widget::Feed { .. } | Widget::Weather { .. })
    }

    pub fn cache_key(&self) -> Option<String> {
        match self {
            Widget::Feed { url, count } if !url.trim().is_empty() => Some(format!("widget:feed:{}:{}", url.trim(), (*count).clamp(1, 20))),
            Widget::Weather { place, days, fahrenheit } if !place.trim().is_empty() => Some(format!("widget:weather:{}:{}:{}", place.trim().to_lowercase(), (*days).clamp(1, 5), fahrenheit)),
            _ => None,
        }
    }

    pub fn steps(&self, cached: Option<&WidgetCache>) -> Vec<String> {
        match self {
            Widget::Quiz { questions } => quiz_steps(questions),
            Widget::Giving { label, url, note } => vec![giving_step(label, url, note.as_deref())],
            Widget::Feed { .. } | Widget::Weather { .. } => match cached {
                Some(cache) if !cache.steps.is_empty() => cache.steps.clone(),
                _ => vec![WAITING.to_string()],
            },
        }
    }
}

pub fn host(url: &str) -> String {
    let rest = url.trim().split_once("://").map_or(url.trim(), |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or(rest).trim_start_matches("www.").to_string()
}

fn giving_step(label: &str, url: &str, note: Option<&str>) -> String {
    let url = url.trim().split_once("://").map_or(url.trim(), |(_, rest)| rest).trim_end_matches('/');
    [label.trim(), url, note.map(str::trim).unwrap_or("")].iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("\n\n")
}

fn letter(index: usize) -> char {
    (b'A' + (index % 26) as u8) as char
}

fn quiz_steps(questions: &[QuizQuestion]) -> Vec<String> {
    let total = questions.len();
    questions
        .iter()
        .enumerate()
        .flat_map(|(n, question)| {
            let choices: Vec<_> = question.choices.iter().enumerate().map(|(i, choice)| format!("{}. {}", letter(i), choice.trim())).collect();
            let mut ask = format!("Question {} of {total}\n\n{}", n + 1, question.prompt.trim());
            if !choices.is_empty() {
                ask = format!("{ask}\n\n{}", choices.join("\n"));
            }
            let answer = question.answer.and_then(|a| question.choices.get(a as usize).map(|choice| (a as usize, choice)));
            let reveal = answer.map(|(a, choice)| format!("Answer\n\n{}. {}", letter(a), choice.trim()));
            std::iter::once(ask).chain(reveal)
        })
        .collect()
}
