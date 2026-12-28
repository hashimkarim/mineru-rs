//! Files that a task names by their address: the port of
//! `parser/url_source.py`. Only computers that anybody can reach are asked, so
//! that nobody uses the server to look into its own network.

use std::fmt;
use std::io::{self, Read};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use markup::page;
use mineru::pdf::Stop;
use ureq::Agent;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

use crate::files::{Blob, Files};
use crate::problem::Detail;
use crate::request::Input;

fn is_public_v4(address: Ipv4Addr) -> bool {
    let is_blocked = match address.octets() {
        [0 | 10 | 127 | 224..=255, ..]
        | [100, 64..=127, ..]
        | [169, 254, ..]
        | [172, 16..=31, ..]
        | [192, 0, 0 | 2, _]
        | [192, 88, 99, _]
        | [192, 168, ..]
        | [198, 18 | 19, ..]
        | [198, 51, 100, _]
        | [203, 0, 113, _]
        // the server of Azure's own services
        | [168, 63, 129, 16] => true,
        _ => false,
    };
    !is_blocked
}

fn is_public_v6(address: Ipv6Addr) -> bool {
    if let Some(address) = address.to_ipv4_mapped() {
        return is_public_v4(address);
    }
    let [first, second, ..] = address.segments();
    match first {
        0x2001 => second > 0x1ff && second != 0xdb8,
        0x2002 => false,
        0x3fff => second > 0xfff,
        _ => first & 0xe000 == 0x2000,
    }
}

/// Whether anybody can reach the address, and only one computer has it.
pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => is_public_v6(address),
    }
}

#[derive(Debug)]
struct NotPublic;

impl fmt::Display for NotPublic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("URL sources must resolve only to public unicast IP addresses")
    }
}

impl std::error::Error for NotPublic {}

/// Finds addresses, and refuses names of which one address is not public. The
/// connection is made to just these.
#[derive(Debug)]
struct PublicOnly;

impl Resolver for PublicOnly {
    fn resolve(&self, uri: &Uri, _: &Config, _: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let host = uri.host().ok_or(ureq::Error::HostNotFound)?.trim_matches(['[', ']']);
        let port = uri.port_u16().unwrap_or(if uri.scheme_str() == Some("https") { 443 } else { 80 });
        let found: Vec<SocketAddr> = (host, port).to_socket_addrs().map_err(|_| ureq::Error::HostNotFound)?.collect();
        if found.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        if !found.iter().all(|address| is_public(address.ip())) {
            return Err(ureq::Error::Io(io::Error::other(NotPublic)));
        }
        let mut out = self.empty();
        found.into_iter().take(16).for_each(|address| out.push(address));
        Ok(out)
    }
}

pub struct Downloads {
    agent: Agent,
    most_bytes: u64,
}

fn failed(e: impl fmt::Display) -> Detail {
    Detail::new("parse_failed", e.to_string())
}

impl From<ureq::Error> for Detail {
    fn from(e: ureq::Error) -> Self {
        let is_private = |e: &io::Error| e.get_ref().is_some_and(|inner| inner.is::<NotPublic>());
        match &e {
            ureq::Error::Io(inner) if is_private(inner) => Self::new("unsupported_source", NotPublic.to_string()),
            _ => failed(e),
        }
    }
}

/// A file that was downloaded.
pub struct Download {
    pub blob: Blob,
    pub page: page::Source,
    /// Whether the server said that it is a page.
    pub is_page: bool,
}

impl Downloads {
    pub fn new(wait: Duration, most_bytes: u64) -> Self {
        let wait = Some(wait);
        let config = Agent::config_builder()
            .timeout_resolve(wait)
            .timeout_connect(wait)
            .timeout_recv_response(wait)
            .timeout_per_read(wait)
            .timeout_per_write(wait)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .proxy(None)
            .user_agent("mineru-rs")
            .build();
        Self { agent: Agent::with_parts(config, DefaultConnector::default(), PublicOnly), most_bytes }
    }

    pub fn get(&self, files: &Arc<Files>, input: &Input, stop: &Stop) -> Result<Download, Detail> {
        let url = input.url.as_deref().and_then(crate::request::web_address).ok_or_else(|| failed("no address"))?;
        let mut answer = self.agent.get(url.as_str()).call()?;
        if !answer.status().is_success() {
            return Err(failed(format!("the server of the file answered {}", answer.status())));
        }
        let kind = answer.headers().get("content-type").and_then(|kind| kind.to_str().ok()).unwrap_or_default();
        let is_page = kind.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("text/html");
        let named = |part: &str| {
            let (name, value) = part.split_once('=')?;
            name.trim().eq_ignore_ascii_case("charset").then(|| value.trim().trim_matches(['"', '\'']).to_string())
        };
        let encoding = kind.split(';').skip(1).find_map(named);
        let mut incoming = files.receive().map_err(failed)?;
        let mut body = answer.body_mut().as_reader();
        let mut buffer = vec![0; 1 << 16];
        loop {
            if stop.is_asked() {
                return Err(failed("the download was stopped"));
            }
            let count = body.read(&mut buffer).map_err(failed)?;
            if count == 0 {
                break;
            }
            if incoming.bytes + count as u64 > self.most_bytes {
                return Err(failed(format!("url source exceeds max_url_bytes ({})", self.most_bytes)));
            }
            incoming.write(&buffer[..count]).map_err(failed)?;
        }
        if incoming.bytes == 0 {
            return Err(Detail::new("invalid_request", "Empty files are not supported"));
        }
        if input.bytes.is_some_and(|bytes| bytes != incoming.bytes) {
            return Err(Detail::new("bytes_mismatch", "Declared size does not match downloaded bytes"));
        }
        if input.sha256.as_ref().is_some_and(|sha256| *sha256 != incoming.sha256()) {
            return Err(Detail::new("file_hash_mismatch", "SHA-256 mismatch"));
        }
        let page = page::Source { uri: Some(url.into()), folder: None, encoding };
        Ok(Download { blob: incoming.keep().map_err(failed)?, page, is_page })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_public_addresses() {
        let is_public = |text: &str| super::is_public(text.parse().unwrap());
        for text in
            ["8.8.8.8", "172.32.0.1", "192.0.1.1", "168.63.129.17", "2606:4700::1", "2001:200::1", "::ffff:1.1.1.1"]
        {
            assert!(is_public(text), "{text}");
        }
        for text in [
            "0.0.0.0",
            "10.1.1.1",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "168.63.129.16",
            "172.31.0.1",
            "192.0.0.9",
            "192.0.2.1",
            "192.168.0.1",
            "198.19.0.1",
            "203.0.113.1",
            "224.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "64:ff9b::8.8.8.8",
            "2001::1",
            "2001:db8::1",
            "2002:808:808::1",
            "3fff::1",
            "fd00::1",
            "fe80::1",
            "ff02::1",
        ] {
            assert!(!is_public(text), "{text}");
        }
    }
}
