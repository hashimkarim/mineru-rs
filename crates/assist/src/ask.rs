//! A server that speaks OpenAI's protocol, asked as the package `openai` does.

use std::thread;
use std::time::{Duration, SystemTime};

use config::LlmAided;
use serde_json::{Value, json};
use ureq::Agent;

pub struct Client {
    agent: Agent,
    url: String,
    login: String,
    model: String,
    thinks: Option<bool>,
}

/// How long to wait after a failure, by its number from 0, if the server does
/// not say.
fn pause(failures: u32) -> Duration {
    Duration::from_millis(500 << failures.min(4)).min(Duration::from_secs(8))
}

/// How long the server asks to wait: a number of seconds or a time.
fn asked_pause(answer: &ureq::http::Response<ureq::Body>) -> Option<Duration> {
    let header = |name: &str| answer.headers().get(name)?.to_str().ok();
    let milliseconds = header("retry-after-ms").and_then(|text| text.trim().parse::<f64>().ok());
    let seconds = || header("retry-after").and_then(|text| text.trim().parse::<f64>().ok());
    let until = || {
        let time = httpdate::parse_http_date(header("retry-after")?).ok()?;
        time.duration_since(SystemTime::now()).ok().map(|left| left.as_secs_f64())
    };
    let seconds = milliseconds.map(|ms| ms / 1000.0).or_else(seconds).or_else(until)?;
    (seconds > 0.0 && seconds <= 60.0).then(|| Duration::from_secs_f64(seconds))
}

impl Client {
    pub fn new(config: &LlmAided) -> Self {
        let answer = Some(Duration::from_secs(600));
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(5)))
            .timeout_send_body(answer)
            .timeout_recv_response(answer)
            .timeout_recv_body(answer);
        Self {
            agent: agent.build().into(),
            url: format!("{}/chat/completions", config.base_url.trim_end_matches('/')),
            login: format!("Bearer {}", config.api_key),
            model: config.model.clone(),
            thinks: config.enable_thinking,
        }
    }

    /// The text of an answer without what the model thought before.
    pub fn ask(&self, prompt: &str, temperature: f64) -> Result<String, String> {
        let messages = json!([{"role": "user", "content": prompt}]);
        let mut body = json!({"model": self.model, "messages": messages, "temperature": temperature});
        if let Some(thinks) = self.thinks {
            body["enable_thinking"] = thinks.into();
        }
        let answer: Value = serde_json::from_str(&self.send(&body.to_string())?).map_err(|e| e.to_string())?;
        let text = answer["choices"][0]["message"]["content"].as_str().map_or("", pyext::strip);
        let said = text.rsplit_once("</think>").map_or(text, |(_, said)| pyext::strip(said));
        if said.is_empty() { Err("the answer is empty".into()) } else { Ok(said.into()) }
    }

    fn send(&self, body: &str) -> Result<String, String> {
        const RETRIES: u32 = 2;
        for failures in 0.. {
            let request = self.agent.post(&self.url).header("Authorization", &self.login);
            let (why, wait) = match request.header("Content-Type", "application/json").send(body) {
                Ok(mut answer) => {
                    let status = answer.status();
                    if status.is_success() {
                        return answer.body_mut().read_to_string().map_err(|e| e.to_string());
                    }
                    let says = answer.headers().get("x-should-retry").and_then(|says| says.to_str().ok());
                    let may_pass = match says {
                        Some("true") => true,
                        Some("false") => false,
                        _ => matches!(status.as_u16(), 408 | 409 | 429 | 500..),
                    };
                    let why = format!("the server answered {status}");
                    if !may_pass {
                        return Err(why);
                    }
                    (why, asked_pause(&answer))
                }
                Err(e) => (e.to_string(), None),
            };
            if failures == RETRIES {
                return Err(why);
            }
            thread::sleep(wait.unwrap_or_else(|| pause(failures)));
        }
        unreachable!("the last failure returns")
    }
}
