//! Where pictures are: the port of `render/_internal/markdown/assets.py`.

use blocks::block::{Block, Picture};
use pyext::re;

/// The address of the picture of a block, if it has one.
pub fn source(block: &Block, base: &str) -> Option<String> {
    let set = |text: &Option<String>| text.clone().filter(|t| !t.is_empty());
    if let Some(path) = set(&block.image.path) {
        return Some(join(base, &path));
    }
    block.image.inline.as_ref().map(Picture::uri).or_else(|| set(&block.image.url))
}

fn join(base: &str, path: &str) -> String {
    if base.is_empty() {
        return path.to_string();
    }
    format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'))
}

/// Escapes all but what may stand in an address, except in data URIs.
pub fn quote(address: &str) -> String {
    if address.starts_with("data:") { address.to_string() } else { escape(address) }
}

pub fn escape(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    for byte in address.bytes() {
        if byte.is_ascii_alphanumeric() || b"/:#?&=%@+~,;!$'*-._".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out += &format!("%{byte:02X}");
        }
    }
    out
}

/// A picture without a description.
pub fn picture(source: Option<String>) -> String {
    source.map(|s| format!("![]({})", quote(&s))).unwrap_or_default()
}

/// Puts `base` before the relative addresses of pictures in HTML.
pub fn with_base(html: &str, base: &str) -> String {
    if html.is_empty() || base.is_empty() {
        return html.to_string();
    }
    let sources = re!(r#"(?is)(\bsrc\s*=\s*)(?:(")(.*?)"|(')(.*?)')"#);
    sources
        .sub_with(html, |found| {
            let (mark, source) = if found.get(2).is_some() { ('"', &found[3]) } else { ('\'', &found[5]) };
            let start = pyext::strip(source).to_lowercase();
            if ["data:", "http://", "https://", "//", "/", "#"].iter().any(|s| start.starts_with(s)) {
                return found[0].to_string();
            }
            format!("{}{mark}{}{mark}", &found[1], join(base, source))
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(picture(Some("a b/ü(1).webp".into())), "![](a%20b/%C3%BC%281%29.webp)");
        assert_eq!(
            with_base(r#"<img src="a.png"><img SRC = '/b'><img src='c'>"#, "x/"),
            r#"<img src="x/a.png"><img SRC = '/b'><img src='x/c'>"#
        );
    }
}
