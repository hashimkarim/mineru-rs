//! Asks a server that speaks OpenAI's protocol. The port of
//! `vlm_client/http_client.py`, and of what the engine in Python's process is
//! asked.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use imgops::Rgb;
use pyext::log::Logger;
use serde_json::{Map, Value, json};
use ureq::Agent;

use crate::{Engine, Request, Result};

const LOG: Logger = Logger("vlm");

/// How long an answer of PaddleOCR-VL may get.
pub const PADDLE_TOKENS: u32 = 4096;

/// How a server wants to be asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dialect {
    /// The `llama-server` that comes with the port.
    Llama,
    /// vLLM and others.
    OpenAi,
}

pub struct Client {
    agent: Agent,
    /// Up to and including the version.
    base: String,
    key: Option<String>,
    model: String,
    dialect: Dialect,
    /// How many questions are asked at the same time.
    most: usize,
    /// What the model ends its answers with.
    end: String,
}

/// Where a server is, and how it is used.
#[derive(Clone, Debug)]
pub struct Remote {
    pub url: String,
    pub key: Option<String>,
    /// Its only model if there is no name.
    pub model: Option<String>,
    /// How long an answer may take.
    pub timeout: Duration,
    pub most: usize,
}

/// The address up to the version, which is `v1` if there is none. Other paths
/// only count if a slash ends them.
fn base(url: &str) -> Result<String> {
    let whole = url.trim_end_matches('/');
    let rest = ["http://", "https://"].iter().find_map(|scheme| whole.strip_prefix(scheme)).unwrap_or_default();
    if rest.is_empty() || rest.starts_with('/') {
        return Err(format!("Invalid server URL: {url}").into());
    }
    let is_version = |part: &str| {
        let number = part.strip_prefix('v').unwrap_or_default();
        !number.is_empty() && number.chars().all(pyext::is_digit)
    };
    if rest.rsplit_once('/').is_some_and(|(_, last)| is_version(last)) {
        return Ok(whole.into());
    }
    let host = rest.find('/').map_or(whole, |at| &whole[..whole.len() - rest.len() + at]);
    Ok(format!("{}/v1", if url.ends_with('/') { whole } else { host }))
}

pub(crate) fn agent(connect: Duration, answer: Duration) -> Agent {
    let config = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(connect))
        .timeout_send_body(Some(answer))
        .timeout_recv_response(Some(answer))
        .timeout_recv_body(Some(answer))
        .max_redirects(0);
    config.build().into()
}

fn png(image: &Rgb) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.w as u32, image.h as u32);
    encoder.set_color(png::ColorType::Rgb);
    // it only goes to a server and is unpacked there
    encoder.set_compression(png::Compression::Fast);
    encoder.write_header()?.write_image_data(image.data.as_flattened())?;
    Ok(out)
}

/// What is sent about a picture.
fn body(dialect: Dialect, model: &str, Request { task, image }: &Request) -> Result<Value> {
    let picture = format!("data:image/png;base64,{}", BASE64_STANDARD.encode(png(image)?));
    if task.is_paddle() {
        let question = json!([
            {"type": "image_url", "image_url": {"url": picture}},
            {"type": "text", "text": task.prompt()},
        ]);
        return Ok(json!({
            "model": model,
            "messages": [{"role": "user", "content": question}],
            "temperature": 0,
            "max_tokens": PADDLE_TOKENS,
        }));
    }
    let [presence, frequency] = task.penalties();
    let mut body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": "You are a helpful assistant."},
            {"role": "user", "content": [
                {"type": "image_url", "image_url": {"url": picture}},
                {"type": "text", "text": task.prompt()},
            ]},
        ],
        "temperature": 0.0,
        "top_p": 0.01,
        "top_k": 1,
        "presence_penalty": presence,
        "frequency_penalty": frequency,
    });
    let more = match dialect {
        Dialect::Llama => {
            let mut more = json!({
                "stream": false,
                "repeat_penalty": 1.0,
                "no_repeat_ngram_size": 100,
                // only whole characters
                "grammar": "root ::= .*",
            });
            if let Some(window) = task.window() {
                more["repeat_last_n"] = window.into();
            }
            more
        }
        Dialect::OpenAi => json!({
            "repetition_penalty": 1.0,
            "vllm_xargs": {"no_repeat_ngram_size": 100, "debug": false},
            "skip_special_tokens": false,
        }),
    };
    let (Value::Object(fields), Value::Object(more)) = (&mut body, more) else { unreachable!("both are objects") };
    fields.extend(more);
    if dialect == Dialect::OpenAi && model.to_lowercase().starts_with("gpt") {
        without(fields, &["top_k", "repetition_penalty", "skip_special_tokens"]);
    }
    Ok(body)
}

fn without(fields: &mut Map<String, Value>, names: &[&str]) {
    fields.retain(|name, _| !names.contains(&name.as_str()));
}

/// The text of an answer, also of one that was cut off.
fn content(answer: &Value, end: &str) -> Result<String> {
    if answer["object"] == "error" {
        return Err(format!("Error from server: {answer}").into());
    }
    let choice = &answer["choices"][0];
    match choice["finish_reason"].as_str() {
        Some("stop") => {}
        Some("length") => LOG.warning("The response was truncated due to length limit."),
        Some(other) => return Err(format!("Unexpected finish reason: {other}").into()),
        None => return Err("Finish reason is None in the response.".into()),
    }
    let text = match choice["message"].get("content") {
        Some(Value::String(text)) => text.as_str(),
        Some(Value::Null) => "",
        _ => return Err("Content not found in the message.".into()),
    };
    Ok(if end.is_empty() { text } else { text.strip_suffix(end).unwrap_or(text) }.into())
}

impl Client {
    /// A client of a server that somebody else runs.
    pub fn connect(remote: &Remote) -> Result<Self> {
        let mut client = Self {
            agent: agent(Duration::from_secs(10), remote.timeout),
            base: base(&remote.url)?,
            key: remote.key.clone(),
            model: String::new(),
            dialect: Dialect::OpenAi,
            most: remote.most,
            end: std::env::var("MINERU_VLM_END_TOKEN").unwrap_or_else(|_| "<|im_end|>".into()),
        };
        let known = client.models()?;
        client.model = match &remote.model {
            Some(name) if known.contains(name) => name.clone(),
            Some(name) => return Err(format!("Model '{name}' not found on the server {}", client.base).into()),
            None => match &known[..] {
                [name] if !name.is_empty() => name.clone(),
                [_] => return Err(format!("The model of {} has no name", client.base).into()),
                _ => {
                    let count = known.len();
                    return Err(format!(
                        "Expected exactly one model from {}, but got {count}. Please specify the model name",
                        client.base
                    )
                    .into());
                }
            },
        };
        Ok(client)
    }

    /// A client of the server that this process started.
    pub(crate) fn local(base: String, key: String, end: String, most: usize) -> Self {
        // a slow computer may need long for a page
        let agent = agent(Duration::from_secs(10), Duration::from_secs(24 * 3600));
        Self { agent, base, key: Some(key), model: "mineru".into(), dialect: Dialect::Llama, most, end }
    }

    /// The names of the server's models.
    fn models(&self) -> Result<Vec<String>> {
        let answer = self.ask("models", None)?;
        let models = answer["data"].as_array().ok_or_else(|| format!("No models found on {}", self.base))?;
        Ok(models.iter().map(|model| model["id"].as_str().unwrap_or_default().into()).collect())
    }

    /// The answer to a question, or to one without a body. Tries again when
    /// the failure may pass.
    fn ask(&self, path: &str, body: Option<&Value>) -> Result<Value> {
        const RETRIES: u32 = 3;
        let url = format!("{}/{path}", self.base);
        let key = self.key.as_ref().map(|key| format!("Bearer {key}"));
        let text = body.map(Value::to_string);
        let send = || match &text {
            Some(text) => {
                let mut request = self.agent.post(&url).header("Content-Type", "application/json");
                if let Some(key) = &key {
                    request = request.header("Authorization", key);
                }
                request.send(text)
            }
            None => {
                let mut request = self.agent.get(&url);
                if let Some(key) = &key {
                    request = request.header("Authorization", key);
                }
                request.call()
            }
        };
        let retries = if self.dialect == Dialect::Llama { 0 } else { RETRIES };
        let mut tries = 0;
        loop {
            let mut wait = Duration::from_millis(500 << tries);
            let failure = match send() {
                Ok(mut answer) => {
                    let status = answer.status().as_u16();
                    let asked = answer.headers().get("retry-after").and_then(|v| v.to_str().ok()?.parse().ok());
                    let text = answer.body_mut().with_config().limit(1 << 30).read_to_string();
                    match (status, text) {
                        (200, Ok(text)) => {
                            return serde_json::from_str(&text)
                                .map_err(|e| format!("Failed to parse response JSON: {e}").into());
                        }
                        (429 | 502 | 503 | 504, _) if tries < retries => {
                            wait = asked.map_or(wait, Duration::from_secs);
                            String::new()
                        }
                        (200, Err(e)) => e.to_string(),
                        (_, text) => {
                            let text = text.unwrap_or_default();
                            return Err(format!("Unexpected status code: [{status}], response body: {text}").into());
                        }
                    }
                }
                Err(e) => e.to_string(),
            };
            if tries == retries {
                return Err(format!("Failed to connect to server {}: {failure}", self.base).into());
            }
            thread::sleep(wait);
            tries += 1;
        }
    }

    fn read(&self, request: &Request) -> Result<String> {
        let mut body = body(self.dialect, &self.model, request)?;
        if self.dialect == Dialect::Llama && !self.end.is_empty() {
            body["stop"] = json!([self.end]);
        }
        content(&self.ask("chat/completions", Some(&body))?, &self.end)
    }
}

impl Engine for Client {
    fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>> {
        let next = AtomicUsize::new(0);
        let work = || {
            let mut done = Vec::new();
            loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(request) = requests.get(at) else { return done };
                let answer = self.read(request);
                if answer.is_err() {
                    // the others would be of no use
                    next.store(requests.len(), Ordering::Relaxed);
                }
                done.push((at, answer));
            }
        };
        let mut done = thread::scope(|scope| {
            let workers: Vec<_> = (0..self.most.min(requests.len())).map(|_| scope.spawn(work)).collect();
            workers.into_iter().flat_map(|w| w.join().expect("asking does not panic")).collect::<Vec<_>>()
        });
        done.sort_by_key(|(at, _)| *at);
        done.into_iter().map(|(_, answer)| answer).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Task;

    #[test]
    fn what_paddle_is_asked() {
        let request = Request { task: Task::PaddleTable, image: Rgb::new(30, 30, [255; 3]) };
        let mut body = body(Dialect::Llama, "m", &request).unwrap();
        let picture = body["messages"][0]["content"][0]["image_url"]["url"].take();
        assert!(picture.as_str().is_some_and(|url| url.starts_with("data:image/png;base64,")));
        let content = json!([
            {"type": "image_url", "image_url": {"url": null}},
            {"type": "text", "text": "Table Recognition:"},
        ]);
        let messages = json!([{"role": "user", "content": content}]);
        assert_eq!(body, json!({"model": "m", "messages": messages, "temperature": 0, "max_tokens": 4096}));
    }
}
