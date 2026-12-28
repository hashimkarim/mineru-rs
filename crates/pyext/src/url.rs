//! Addresses as `urllib.parse` takes them apart and joins them.

use std::net::Ipv6Addr;

use unicode_normalization::UnicodeNormalization;

const HAS_RELATIVE: &[&str] = &[
    "", "ftp", "http", "gopher", "nntp", "imap", "wais", "file", "https", "shttp", "mms", "prospero", "rtsp", "rtsps",
    "rtspu", "sftp", "svn", "svn+ssh", "ws", "wss",
];
const HAS_HOST: &[&str] = &[
    "",
    "ftp",
    "http",
    "gopher",
    "nntp",
    "telnet",
    "imap",
    "wais",
    "file",
    "mms",
    "https",
    "shttp",
    "snews",
    "prospero",
    "rtsp",
    "rtsps",
    "rtspu",
    "rsync",
    "svn",
    "svn+ssh",
    "sftp",
    "nfs",
    "git",
    "git+ssh",
    "ws",
    "wss",
    "itms-services",
];
const HAS_PARAMS: &[&str] = &[
    "", "ftp", "hdl", "prospero", "http", "imap", "https", "shttp", "rtsp", "rtsps", "rtspu", "sip", "sips", "mms",
    "sftp", "tel",
];

/// The parts of an address.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Url {
    pub scheme: String,
    /// The host with user and port.
    pub place: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

/// The text between brackets must be an address.
fn is_bracketed_host(place: &str) -> bool {
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
    let host = match host.split_once('[') {
        Some((before, rest)) => {
            let (host, port) = rest.split_once(']').unwrap_or((rest, ""));
            if !before.is_empty() || !port.is_empty() && !port.starts_with(':') {
                return false;
            }
            host
        }
        None => host.split_once(':').map_or(host, |(host, _)| host),
    };
    if host.starts_with('v') {
        return crate::re!(r"\Av[a-fA-F0-9]+\..+\Z").is_match(host);
    }
    let (address, scope) = host.split_once('%').unwrap_or((host, "x"));
    !scope.is_empty() && !scope.contains('%') && address.parse::<Ipv6Addr>().is_ok()
}

impl Url {
    /// `urlsplit`; `None` where Python raises an error.
    pub fn split(text: &str) -> Option<Self> {
        let text = text.trim_start_matches(|c: char| c <= ' ');
        let text: String = text.chars().filter(|c| !matches!(c, '\t' | '\r' | '\n')).collect();
        let mut rest = text.as_str();
        let mut out = Self::default();
        if let Some((scheme, after)) = rest.split_once(':') {
            let is_part = |c: char| c.is_ascii_alphanumeric() || "+-.".contains(c);
            if scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(is_part) {
                (out.scheme, rest) = (scheme.to_ascii_lowercase(), after);
            }
        }
        if let Some(after) = rest.strip_prefix("//") {
            let end = after.find(['/', '?', '#']).unwrap_or(after.len());
            out.place = after[..end].into();
            rest = &after[end..];
            let (opens, closes) = (out.place.contains('['), out.place.contains(']'));
            if opens != closes || opens && !is_bracketed_host(&out.place) {
                return None;
            }
        }
        if let Some((before, fragment)) = rest.split_once('#') {
            (rest, out.fragment) = (before, fragment.into());
        }
        if let Some((before, query)) = rest.split_once('?') {
            (rest, out.query) = (before, query.into());
        }
        out.path = rest.into();
        if !out.place.is_ascii() {
            let plain: String = out.place.chars().filter(|c| !"@:#?".contains(*c)).collect();
            let normal: String = plain.nfkc().collect();
            if plain != normal && normal.contains(['/', '?', '#', '@', ':']) {
                return None;
            }
        }
        Some(out)
    }

    /// `urlunsplit`
    pub fn join_parts(&self) -> String {
        let mut out = self.path.clone();
        if !self.place.is_empty() {
            let slash = if out.is_empty() || out.starts_with('/') { "" } else { "/" };
            out = format!("//{}{slash}{out}", self.place);
        } else if out.starts_with("//")
            || !self.scheme.is_empty()
                && HAS_HOST.contains(&self.scheme.as_str())
                && (out.is_empty() || out.starts_with('/'))
        {
            out = format!("//{out}");
        }
        if !self.scheme.is_empty() {
            out = format!("{}:{out}", self.scheme);
        }
        for (sign, part) in [('?', &self.query), ('#', &self.fragment)] {
            if !part.is_empty() {
                out.push(sign);
                out.push_str(part);
            }
        }
        out
    }

    fn host_and_port(&self) -> (&str, Option<&str>) {
        let place = self.place.rsplit_once('@').map_or(self.place.as_str(), |(_, host)| host);
        let (host, port) = match place.split_once('[') {
            Some((_, rest)) => {
                let (host, port) = rest.split_once(']').unwrap_or((rest, ""));
                (host, port.split_once(':').map_or("", |(_, port)| port))
            }
            None => place.split_once(':').unwrap_or((place, "")),
        };
        (host, Some(port).filter(|port| !port.is_empty()))
    }

    /// The host in the case that it is written in.
    pub fn host(&self) -> &str {
        self.host_and_port().0
    }

    pub fn has_host(&self) -> bool {
        !self.host_and_port().0.is_empty()
    }

    /// Whether the port is missing or a number that ports can have.
    pub fn is_port_valid(&self) -> bool {
        let is_valid = |port: &str| port.bytes().all(|c| c.is_ascii_digit()) && port.trim_start_matches('0').len() < 6;
        self.host_and_port().1.is_none_or(|port| is_valid(port) && port.parse::<u64>().is_ok_and(|port| port <= 65535))
    }

    pub fn has_user(&self) -> bool {
        self.place.contains('@')
    }
}

/// `urljoin`; `None` where Python raises an error.
pub fn join(base: &str, url: &str) -> Option<String> {
    if base.is_empty() || url.is_empty() {
        return Some(if base.is_empty() { url } else { base }.into());
    }
    let from = Url::split(base)?;
    let mut to = Url::split(url)?;
    if to.scheme.is_empty() {
        to.scheme.clone_from(&from.scheme);
    }
    if to.scheme != from.scheme || !HAS_RELATIVE.contains(&to.scheme.as_str()) {
        return Some(url.into());
    }
    if HAS_HOST.contains(&to.scheme.as_str()) {
        if !to.place.is_empty() {
            return Some(to.join_parts());
        }
        to.place.clone_from(&from.place);
    }
    let split_params = |path: &str| {
        let start = path.rfind('/').unwrap_or(0);
        let at = path[start..].find(';').filter(|_| HAS_PARAMS.contains(&to.scheme.as_str()));
        at.map_or((path.to_string(), String::new()), |at| (path[..start + at].into(), path[start + at + 1..].into()))
    };
    let with_params = |path: String, params: &str| if params.is_empty() { path } else { format!("{path};{params}") };
    let (path, params) = split_params(&to.path);
    let (base_path, base_params) = split_params(&from.path);
    if path.is_empty() && params.is_empty() {
        to.path = with_params(base_path, &base_params);
        if to.query.is_empty() {
            to.query = from.query;
        }
        return Some(to.join_parts());
    }
    let mut segments: Vec<&str> = Vec::new();
    if !path.starts_with('/') {
        segments.extend(base_path.split('/'));
        if segments.last().is_some_and(|last| !last.is_empty()) {
            segments.pop();
        }
    }
    segments.extend(path.split('/'));
    if !path.starts_with('/') {
        let last = segments.len() - 1;
        let mut at = 0;
        segments.retain(|segment| {
            at += 1;
            at == 1 || at > last || !segment.is_empty()
        });
    }
    let mut out: Vec<&str> = Vec::new();
    for segment in &segments {
        match *segment {
            ".." => drop(out.pop()),
            "." => {}
            segment => out.push(segment),
        }
    }
    if matches!(segments.last(), Some(&("." | ".."))) {
        out.push("");
    }
    let path = out.join("/");
    to.path = with_params(if path.is_empty() { "/".into() } else { path }, &params);
    Some(to.join_parts())
}

/// The schemes that links may have; files of office programs may have `ftp` too.
pub const LINK_SCHEMES: &[&str] = &["http", "https", "mailto", "tel"];
pub const OFFICE_LINK_SCHEMES: &[&str] = &["http", "https", "mailto", "tel", "ftp"];

/// Which links without a scheme are good.
#[derive(Clone, Copy, Debug, Default)]
pub struct Local {
    pub relative: bool,
    pub fragment: bool,
    pub from_root: bool,
}

impl Local {
    pub const NONE: Self = Self { relative: false, fragment: false, from_root: false };
    pub const BELOW: Self = Self { relative: true, fragment: true, from_root: false };
    pub const ALL: Self = Self { relative: true, fragment: true, from_root: true };
}

/// A link without spaces around it, if it is safe to keep:
/// `sanitize_hyperlink_target`.
pub fn safe_link(text: &str, schemes: &[&str], local: Local) -> Option<String> {
    let text = crate::strip(text);
    let is_wrong = |c: char| c < ' ' || matches!(c, '\x7f' | '<' | '>' | '\\');
    if text.is_empty() || text == "." || text.contains(is_wrong) || text.starts_with("//") {
        return None;
    }
    let url = Url::split(text)?;
    let is_good = if !url.scheme.is_empty() {
        let has_target = match url.scheme.as_str() {
            "http" | "https" | "ftp" => url.has_host(),
            _ => !url.path.is_empty(),
        };
        schemes.contains(&url.scheme.as_str()) && has_target
    } else if let Some(fragment) = text.strip_prefix('#') {
        local.fragment && !crate::strip(fragment).is_empty()
    } else {
        local.relative && (local.from_root || !text.starts_with('/'))
    };
    is_good.then(|| text.to_string())
}

/// The address of a picture elsewhere, if it is a whole one without a user:
/// `validate_remote_image_url`.
pub fn picture_link(text: &str) -> Option<String> {
    let text = crate::strip(text);
    let url = Url::split(text)?;
    let is_wrong = |c: char| c < ' ' || matches!(c, '\x7f' | '<' | '>' | '\\');
    let is_good = ["http", "https"].contains(&url.scheme.as_str())
        && !text.contains(is_wrong)
        && url.is_port_valid()
        && url.has_host()
        && !url.has_user();
    is_good.then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_urllib_joins() {
        let base = "http://a/b/c/d;p?q";
        for (url, joined) in [
            ("g:h", "g:h"),
            ("g", "http://a/b/c/g"),
            ("g/", "http://a/b/c/g/"),
            ("/g", "http://a/g"),
            ("//g", "http://g"),
            ("?y", "http://a/b/c/d;p?y"),
            ("g?y#s", "http://a/b/c/g?y#s"),
            (";x", "http://a/b/c/;x"),
            ("", "http://a/b/c/d;p?q"),
            ("..", "http://a/b/"),
            ("../../../g", "http://a/g"),
            ("#s", "http://a/b/c/d;p?q#s"),
        ] {
            assert_eq!(join(base, url).unwrap(), joined, "{url}");
        }
        assert_eq!(join("file:///x/y.html", "a//b.png").unwrap(), "file:///x/a/b.png");
        assert_eq!(join("http://[a", "x"), None);
        assert!(!Url::split("http://a:99999/").unwrap().is_port_valid());
        assert!(Url::split("http://u@h:80/").unwrap().has_user());
        assert_eq!(Url::split("http://[::1]:8/x").unwrap().host_and_port(), ("::1", Some("8")));
    }
}
