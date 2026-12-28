use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use super::*;

const DATA: &[u8] = b"0123456789abcdef";

/// A site with one repository, which ends its first answer about a file early.
fn site() -> String {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", server.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut is_first = true;
        for stream in server.incoming() {
            let mut stream = stream.unwrap();
            let lines: Vec<String> =
                BufReader::new(&stream).lines().map_while(|l| l.ok().filter(|l| !l.is_empty())).collect();
            let start = lines
                .iter()
                .find_map(|l| l.to_lowercase().strip_prefix("range: bytes=")?.trim_end_matches('-').parse().ok());
            let (status, body, length) = if lines[0].contains("/api/models/") {
                let list = serde_json::json!({"sha": "0123456789", "siblings": [
                    {"rfilename": "a/m.gguf", "size": 16, "lfs": {"sha256": state::hex(&<sha2::Sha256 as sha2::Digest>::digest(DATA))}},
                    {"rfilename": "../x", "size": 1},
                ]});
                (200, list.to_string().into_bytes(), None)
            } else if std::mem::take(&mut is_first) {
                (200, DATA[..5].to_vec(), Some(16))
            } else {
                let start: usize = start.expect("the rest is asked for");
                (206, DATA[start..].to_vec(), None)
            };
            let length = length.unwrap_or(body.len());
            write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n").unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    address
}

#[test]
fn loads_go_on_and_are_marked() {
    // SAFETY: no other test reads the environment.
    unsafe { std::env::set_var("HF_ENDPOINT", site()) };
    let folder = std::env::temp_dir().join(format!("mineru-fetch-{}", std::process::id()));
    let local = Store { folder: folder.clone(), source: Source::Local };
    assert!(local.need(&LARGE, "").is_err());
    let store = Store { source: Source::Site(Site::HuggingFace), ..local.clone() };
    let place = store.need(&LARGE, "").unwrap();
    assert_eq!(fs::read(place.join("a/m.gguf")).unwrap(), DATA);
    assert_eq!(local.need(&LARGE, "").unwrap(), place);
    let marker = fs::read_to_string(place.join(".mineru_complete")).unwrap();
    assert_eq!(marker, "{\"files\":{\"a/m.gguf\":16},\"version\":1}\n");
    fs::write(place.join("a/m.gguf"), "short").unwrap();
    assert_eq!(local.missing(&LARGE, false), ["a/m.gguf"]);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn names_of_files() {
    for name in ["", "/a", "a//b", "../a", "a/../b", "C:/a", "a\\b", ".cache/x", "a/.mineru_complete", ".mdl"] {
        assert!(!state::is_payload(name), "{name}");
    }
    assert!(state::is_payload("a/.gitattributes"));
    assert_eq!(state::Files::release(SMALL.release.unwrap()).within("Table/LynxTSR").0.len(), 2);
    assert_eq!(state::Files::release(SMALL.release.unwrap()).within("Table/Lynx").0.len(), 0);
}
