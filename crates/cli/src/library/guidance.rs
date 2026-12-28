//! Advice on the key for the remote server: the port of `cli/guidance.py`.

use library::fault::Fault;
use library::settings::{REMOTE_KEY, REMOTE_URL};
use serde_json::{Value, json};

use super::Client;
use crate::say::say;

const KEYS: &str = "https://mineru.net/apiManage/token";
const COMMAND: &str = "mineru config set parse_server.remote.api_key '<API_KEY>'";

/// What somebody can do.
pub struct Advice {
    pub data: Value,
    pub text: String,
}

/// Whether an address is that of MinerU's own server.
fn is_official(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|url| {
        let has_more = !url.username().is_empty() || url.password().is_some();
        url.scheme() == "https"
            && url.host_str() == Some("mineru.net")
            && url.port().is_none()
            && url.path().trim_end_matches('/') == "/api"
            && !has_more
            && url.query().unwrap_or_default().is_empty()
            && url.fragment().unwrap_or_default().is_empty()
    })
}

fn advice(is_needed: bool, message: String) -> Advice {
    let (manage, set) = (say!("Manage or create an API Key:"), say!("Set the API Key:"));
    Advice {
        text: format!("{message}\n\n{manage}\n{KEYS}\n\n{set}\n{COMMAND}"),
        data: json!({"type": "configure_official_api_key", "required": is_needed, "message": message,
            "url": KEYS, "command": COMMAND}),
    }
}

/// How to get more than strangers do.
pub fn for_strangers(url: &str) -> Option<Advice> {
    is_official(url).then(|| advice(false, say!("An Official API Key is optional and enables registered access.")))
}

pub fn for_fault(fault: &Fault) -> Option<Advice> {
    let code = fault.code.as_str();
    if !["invalid_api_key", "feature_requires_api_key", "rate_limit_exceeded", "quota_exceeded"].contains(&code) {
        return None;
    }
    let settings = Client::new(3).ok()?.get(&["configs"], &[]).ok()?;
    let value = |key: &str| settings["config"][key].as_str().unwrap_or_default().to_string();
    if !is_official(&value(REMOTE_URL)) {
        return None;
    }
    let has_key = !value(REMOTE_KEY).is_empty();
    match code {
        "invalid_api_key" => Some(advice(true, say!("Configure a valid Official API Key to continue."))),
        "feature_requires_api_key" => {
            Some(advice(true, say!("This remote parse service feature requires an official API Key.")))
        }
        _ if has_key => None,
        "rate_limit_exceeded" => {
            Some(advice(false, say!("An Official API Key is optional and may provide registered rate limits.")))
        }
        _ => for_strangers(&value(REMOTE_URL)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_mineru() {
        assert!(["https://mineru.net/api", "https://mineru.net:443/api/"].iter().all(|url| is_official(url)));
        for url in ["http://mineru.net/api", "https://mineru.net", "https://a@mineru.net/api", "https://x.net/api", ""]
        {
            assert!(!is_official(url), "{url}");
        }
    }
}
