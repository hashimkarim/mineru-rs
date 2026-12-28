//! Asks a language model on a server what rules cannot tell: which level a
//! title has, and which cells of a table go on over the end of a page. Off
//! unless the settings turn it on. The port of `backend/postprocess/{llm_aided,
//! title_leveling}.py` and `backend/postprocess/table_merge/llm_cell_merge.py`.

pub mod answer;
mod ask;
mod cells;
mod titles;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use blocks::post::Page;
use config::LlmAided;
use pyext::log::Logger;
use serde_json::Value;

use ask::Client;

const LOG: Logger = Logger("llm_aided");

/// Something to find out, and where the answer belongs.
enum Question {
    Titles(titles::Group),
    Cells(cells::Edge),
}

/// What the model said, once it fits the question.
enum Judged {
    Levels(Vec<i64>),
    Cells(Vec<u8>),
}

impl Question {
    fn name(&self) -> &'static str {
        match self {
            Self::Titles(_) => "title_leveling",
            Self::Cells(_) => "cross_page_table_cell_merge",
        }
    }

    fn prompt(&self) -> String {
        match self {
            Self::Titles(group) => group.prompt(),
            Self::Cells(edge) => edge.prompt(),
        }
    }

    fn temperature(&self) -> f64 {
        match self {
            Self::Titles(_) => 0.7,
            Self::Cells(_) => 0.1,
        }
    }

    fn judge(&self, value: &Value) -> Option<Judged> {
        Some(match self {
            Self::Titles(group) => Judged::Levels(group.levels(value)?),
            Self::Cells(edge) => Judged::Cells(edge.merged(value)?),
        })
    }

    /// Asks until an answer fits.
    fn ask(&self, client: &Client) -> Option<Judged> {
        const TRIES: usize = 3;
        let (name, prompt) = (self.name(), self.prompt());
        for attempt in 1..=TRIES {
            match client.ask(&prompt, self.temperature()) {
                Ok(text) => match self.judge(&answer::read(&text)) {
                    Some(judged) => return Some(judged),
                    None => LOG.warning(&format!("{name}: answer {attempt} of {TRIES} does not fit")),
                },
                Err(why) => LOG.warning(&format!("{name}: try {attempt} of {TRIES} failed: {why}")),
            }
        }
        LOG.error(&format!("{name}: given up after {TRIES} tries"));
        None
    }
}

/// Improves the pages of a PDF file as the settings say. What fails stays as
/// it is.
pub fn improve(pages: &mut [Page], is_full: bool, config: &LlmAided) {
    let features = &config.features;
    let mut questions = Vec::new();
    if features.title_leveling {
        if is_full || config.allow_partial_title_leveling {
            questions.extend(titles::groups(pages).into_iter().map(Question::Titles));
        } else {
            LOG.info("the levels of titles stay, as this is not the whole document");
        }
    }
    if features.cross_page_table_cell_merge {
        questions.extend(cells::edges(pages).into_iter().map(Question::Cells));
    }
    if questions.is_empty() {
        return;
    }
    let client = Client::new(config);
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while let Some(question) = questions.get(next.fetch_add(1, Ordering::Relaxed)) {
            done.extend(question.ask(&client).map(|judged| (question, judged)));
        }
        done
    };
    let done = thread::scope(|scope| {
        let workers = questions.len().min(config.max_concurrency as usize);
        let workers: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        workers.into_iter().flat_map(|w| w.join().expect("asking does not panic")).collect::<Vec<_>>()
    });
    for (question, judged) in done {
        match (question, judged) {
            (Question::Titles(group), Judged::Levels(levels)) => group.put(pages, &levels),
            (Question::Cells(edge), Judged::Cells(flags)) => edge.put(pages, flags),
            _ => unreachable!("each question judges its own answers"),
        }
    }
}

/// Texts as a list or an object in JSON, with spaces as Python writes them.
fn joined(parts: impl Iterator<Item = String>) -> String {
    parts.collect::<Vec<_>>().join(", ")
}

fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}
