//! Values of the settings file.

fn without_quotes(value: &str) -> &str {
    let value = pyext::strip(value);
    let inner = |mark: char| value.strip_prefix(mark)?.strip_suffix(mark);
    inner('"').or_else(|| inner('\'')).unwrap_or(value)
}

/// Puts variables of the environment in: `${NAME}`, `${NAME:-default}` and
/// `${NAME-default}`.
pub fn filled(mut value: String, variable: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    const ROUNDS: usize = 20;
    for _ in 0..ROUNDS {
        let mut out = String::new();
        let mut at = 0;
        let places = pyext::re!(r"\$\{(\w+)(?:(:?-)([^${}]*))?\}");
        for found in places.captures_all(&value) {
            let whole = found.get(0).expect("the whole match");
            let part = |i| found.get(i).map(|part| part.as_str());
            let name = part(1).expect("a name");
            let own = variable(name).filter(|own| !own.is_empty() || part(2) != Some(":-"));
            let put = match (own, part(3)) {
                (Some(own), _) => own,
                (None, Some(default)) => without_quotes(default).into(),
                (None, None) => {
                    return Err(format!(
                        "Environment variable '{name}' is referenced in MinerU config but is not set and has no default value."
                    ));
                }
            };
            out.push_str(&value[at..whole.start()]);
            out.push_str(&put);
            at = whole.end();
        }
        out.push_str(&value[at..]);
        if out == value {
            return Ok(value);
        }
        value = out;
    }
    Err(format!("MinerU config interpolation did not converge after {ROUNDS} passes."))
}

/// The address of a server up to its version, with a slash at the end. An
/// empty one stays empty.
pub fn server(value: &str) -> Option<String> {
    let value = pyext::strip(value);
    if value.is_empty() {
        return Some(String::new());
    }
    let (scheme, rest) = value.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let (host, path) = rest.find('/').map_or((rest, ""), |at| rest.split_at(at));
    let port = host.rsplit_once(':').filter(|(_, port)| !port.ends_with(']')).map(|(_, port)| port);
    let is_port =
        |port: &str| port.is_empty() || port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok();
    let name = port.map_or(host, |port| &host[..host.len() - port.len() - 1]);
    let is_good = matches!(scheme.as_str(), "http" | "https")
        && !name.is_empty()
        && port.is_none_or(is_port)
        && !value.contains(['@', '?', '#'])
        && !value.chars().any(pyext::is_space);
    let path = path.trim_end_matches('/');
    is_good.then(|| format!("{scheme}://{host}{}/", path.strip_suffix("/v1").unwrap_or(path)))
}
