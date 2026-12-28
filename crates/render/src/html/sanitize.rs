//! Keeps only harmless HTML and addresses: the port of `html/sanitizer.py`.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use pyext::re;
use pyext::url::Url;
use soup::{Id, Soup, StrKind};

use super::visible;
use crate::assets::escape;

const TAGS: &[&str] = &[
    "a",
    "b",
    "blockquote",
    "br",
    "caption",
    "code",
    "col",
    "colgroup",
    "div",
    "em",
    "eq",
    "i",
    "img",
    "li",
    "ol",
    "p",
    "pre",
    "s",
    "span",
    "strong",
    "sub",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
];
/// These go with all that is in them.
const ACTIVE: &[&str] = &[
    "audio", "button", "canvas", "embed", "form", "iframe", "input", "math", "noscript", "object", "script", "select",
    "style", "svg", "template", "textarea", "video",
];
const ATTRIBUTES: &[(&str, &[&str])] = &[
    ("a", &["href", "title"]),
    ("col", &["span"]),
    ("colgroup", &["span"]),
    ("img", &["alt", "src", "title"]),
    ("li", &["value"]),
    ("ol", &["start"]),
    ("td", &["colspan", "rowspan"]),
    ("th", &["colspan", "rowspan", "scope"]),
];
/// Stands for `eq`, which holds LaTeX, while the HTML is cleaned.
const FORMULA: &str = "docvortex-eq-placeholder";

/// Whether the text has an element of HTML that is known, with its end.
pub fn is_markup(text: &str) -> bool {
    has_markup(text, |name| TAGS.contains(&name) || ACTIVE.contains(&name), &["br"])
}

/// The same for other names of elements and of those that have no end.
pub fn has_markup(text: &str, is_known: impl Fn(&str) -> bool, endless: &[&str]) -> bool {
    if !text.contains('<') || !text.contains('>') {
        return false;
    }
    let tag = re!(r"<\s*(/)?\s*([A-Za-z][A-Za-z0-9:-]*)\b([^>]*)>");
    let mut closed = HashSet::new();
    let mut open = Vec::new();
    for found in tag.captures_all(text) {
        let name = found[2].to_lowercase();
        if !is_known(&name) {
            continue;
        }
        if found.get(1).is_some() {
            closed.insert(name);
        } else if endless.contains(&name.as_str())
            || matches!(name.as_str(), "img" | "embed") && re!(r"(?i)\bsrc\s*=").is_match(&found[3])
        {
            return true;
        } else {
            open.push(name);
        }
    }
    open.iter().any(|name| closed.contains(name))
}

/// The address without entities and spaces around it.
fn plain(address: &str) -> Option<String> {
    let mut address = pyext::strip(address).to_string();
    for _ in 0..8 {
        let decoded = soup::unescape(&address);
        if decoded == address {
            break;
        }
        address = decoded;
    }
    let address = pyext::strip(&address);
    let is_good = !address.is_empty() && !address.contains(|c: char| c < ' ' || c == '\x7f');
    is_good.then(|| address.to_string())
}

fn has_scheme(address: &str) -> bool {
    re!(r"(?i)\A[a-z][a-z0-9+.-]*:").is_match(address)
}

/// The address of a link, if it is safe to follow.
pub fn link(address: &str) -> Option<String> {
    let address = plain(address)?;
    if address.starts_with("//") || address.starts_with('\\') {
        return None;
    }
    if has_scheme(&address) {
        let url = Url::split(&address)?;
        let is_good = match url.scheme.as_str() {
            "http" | "https" => url.has_host(),
            "mailto" | "tel" => !url.path.is_empty(),
            _ => false,
        };
        if !is_good {
            return None;
        }
    }
    Some(escape(&address))
}

fn is_far(address: &str) -> bool {
    !address.starts_with("//")
        && !address.starts_with('\\')
        && Url::split(address).is_some_and(|url| matches!(url.scheme.as_str(), "http" | "https") && url.has_host())
}

/// The address of a picture, if it is safe to load. `base` is put before
/// relative ones.
pub fn picture(address: &str, base: &str) -> Option<String> {
    let address = plain(address)?;
    if address.get(..5).is_some_and(|start| start.eq_ignore_ascii_case("data:")) {
        let picture = media::read_uri(&address)?;
        let is_drawing = media::extension(&picture.format) == "svg";
        return (!is_drawing || media::generated_png(&picture.data).is_some()).then_some(address);
    }
    if is_far(&address) {
        return Some(escape(&address));
    }
    if has_scheme(&address) || address.starts_with(['\\', '#', '?']) || !is_path(&address) {
        return None;
    }
    if address.starts_with('/') || base.is_empty() {
        return Some(escape(&address));
    }
    Some(escape(&format!("{}/{address}", folder(base)?.trim_end_matches('/'))))
}

/// A path that has no way to other folders.
fn is_path(address: &str) -> bool {
    !address.contains('\\')
        && Url::split(address).is_some_and(|url| {
            url.scheme.is_empty() && url.place.is_empty() && !url.path.is_empty() && !leads_up(&url.path)
        })
}

fn leads_up(path: &str) -> bool {
    let mut path = path.to_string();
    for _ in 0..8 {
        let decoded = pyext::unquote(&path);
        if decoded == path {
            break;
        }
        path = decoded;
    }
    path.contains(|c: char| c == '\\' || c < ' ' || c == '\x7f') || path.split('/').any(|part| part == "..")
}

fn folder(base: &str) -> Option<String> {
    let base = plain(base)?;
    if base.starts_with("//") || base.starts_with(['\\', '#', '?']) {
        return None;
    }
    let url = Url::split(&base)?;
    let is_good = if is_far(&base) { !leads_up(&url.path) } else { !has_scheme(&base) && is_path(&base) };
    (is_good && url.query.is_empty() && url.fragment.is_empty()).then_some(base)
}

/// A cleaner that knows the elements that may stay.
static CLEANER: LazyLock<ammonia::Builder> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::new();
    builder
        .tags(TAGS.iter().copied().chain([FORMULA]).collect())
        .clean_content_tags(ACTIVE.iter().copied().collect())
        .tag_attributes(
            ATTRIBUTES.iter().map(|(tag, names)| (*tag, names.iter().copied().collect())).collect::<HashMap<_, _>>(),
        )
        .attribute_filter(|tag, name, value| match (tag, name) {
            ("a", "href") => link(value).map(Cow::Owned),
            ("img", "src") => picture(value, "").map(Cow::Owned),
            _ => Some(Cow::Borrowed(value)),
        })
        .link_rel(None)
        .url_schemes(["data", "http", "https", "mailto", "tel"].into());
    builder
});

/// HTML with nothing in it that acts or loads something unwanted.
pub fn html(markup: &str, base: &str) -> String {
    let mut soup = Soup::parse(&visible(markup));
    for id in soup.find_all(0, ACTIVE) {
        soup.extract(id);
    }
    for id in soup.find_all(0, &[]) {
        match soup.name(id).unwrap_or_default() {
            "a" => match link(&attribute(&soup, id, "href")) {
                Some(address) => {
                    let title = attribute(&soup, id, "title");
                    soup.set_attrs(id, with_title(vec![("href".into(), address)], title));
                }
                None => soup.unwrap(id),
            },
            "img" => {
                let alt = attribute(&soup, id, "alt");
                match picture(&attribute(&soup, id, "src"), base) {
                    Some(address) => {
                        let title = attribute(&soup, id, "title");
                        soup.set_attrs(id, with_title(vec![("alt".into(), alt), ("src".into(), address)], title));
                    }
                    None => {
                        let text = soup.new_string(StrKind::Text, alt);
                        soup.replace_with(id, text);
                    }
                }
            }
            _ => {
                let attributes = attributes(&soup, id);
                soup.set_attrs(id, attributes);
            }
        }
    }
    for id in soup.find_all(0, &[FORMULA]) {
        soup.unwrap(id);
    }
    for id in soup.find_all(0, &["eq"]) {
        let latex = soup.text(id, "", false);
        for child in soup.children(id).to_vec() {
            soup.extract(child);
        }
        let text = soup.new_string(StrKind::Text, latex);
        soup.append(id, text);
        soup.rename(id, FORMULA);
    }
    let cleaned = CLEANER.clean(&soup.to_string()).to_string();
    let cleaned = cleaned.replace(&format!("<{FORMULA}>"), "<eq>").replace(&format!("</{FORMULA}>"), "</eq>");
    let mut soup = Soup::parse(&cleaned);
    repair(&mut soup);
    soup.to_string()
}

fn attribute(soup: &Soup, id: Id, name: &str) -> String {
    soup.attr(id, name).map(|value| value.joined()).unwrap_or_default()
}

fn with_title(mut attributes: Vec<(String, String)>, title: String) -> Vec<(String, String)> {
    if !title.is_empty() {
        attributes.push(("title".into(), title));
    }
    attributes
}

/// The attributes that may stay on elements that lead nowhere.
fn attributes(soup: &Soup, id: Id) -> Vec<(String, String)> {
    let tag = soup.name(id).unwrap_or_default();
    let (names, least, most): (&[&str], i64, i64) = match tag {
        "td" | "th" => (&["colspan", "rowspan"], 1, 1000),
        "col" | "colgroup" => (&["span"], 1, 1000),
        "ol" => (&["start"], -1_000_000, 1_000_000),
        "li" => (&["value"], -1_000_000, 1_000_000),
        _ => return Vec::new(),
    };
    let number = |name: &str| {
        let number = integer(&attribute(soup, id, name)).filter(|number| (least..=most).contains(number))?;
        Some((name.to_string(), number.to_string()))
    };
    let mut out: Vec<_> = names.iter().filter_map(|name| number(name)).collect();
    let scope = attribute(soup, id, "scope");
    if tag == "th" && ["col", "colgroup", "row", "rowgroup"].contains(&scope.as_str()) {
        out.push(("scope".into(), scope));
    }
    out
}

pub fn integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let mut number = 0_i64;
    for c in digits.chars() {
        let digit = Some(c).filter(|c| pyext::is_decimal(*c)).and_then(pyext::digit_value)?;
        number = number.saturating_mul(10).saturating_add(digit.into());
    }
    (!digits.is_empty()).then_some(if text.starts_with('-') { -number } else { number })
}

/// Puts items into lists, and gives lists only items.
fn repair(soup: &mut Soup) {
    for id in soup.find_all(0, &["img"]) {
        if soup.attr(id, "alt").is_none() {
            soup.set_attr(id, "alt", "");
        }
    }
    for id in soup.find_all(0, &["colgroup"]) {
        if soup.children(id).iter().any(|child| soup.name(*child) == Some("col")) {
            soup.remove_attr(id, "span");
        }
    }
    for list in soup.find_all(0, &["ul", "ol"]) {
        for child in soup.children(list).to_vec() {
            let is_good = match soup.string(child) {
                Some(text) => pyext::strip(text).is_empty(),
                None => soup.name(child) == Some("li"),
            };
            if !is_good {
                let item = soup.new_tag("li", Vec::new());
                soup.replace_with(child, item);
                soup.append(item, child);
            }
        }
    }
    for item in soup.find_all(0, &["li"]) {
        let is = |soup: &Soup, id: Option<Id>, names: &[&str]| {
            id.and_then(|id| soup.name(id)).is_some_and(|name| names.contains(&name))
        };
        if is(soup, soup.parent(item), &["ul", "ol"]) {
            continue;
        }
        const TEXT: &[&str] = &["a", "b", "code", "em", "i", "p", "s", "span", "strong", "sub", "sup", "u"];
        while let Some(parent) = soup.parent(item).filter(|id| is(soup, Some(*id), TEXT)) {
            soup.unwrap(parent);
        }
        const TABLE: &[&str] = &["colgroup", "table", "tbody", "tfoot", "thead", "tr"];
        let list = soup.new_tag("ul", Vec::new());
        match soup.parent(item).filter(|id| is(soup, Some(*id), TABLE)) {
            Some(mut edge) => {
                while let Some(parent) = soup.parent(edge).filter(|id| is(soup, Some(*id), TABLE)) {
                    edge = parent;
                }
                soup.insert_before(edge, list);
            }
            None => soup.replace_with(item, list),
        }
        soup.append(list, item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_harmless_html_stays() {
        let markup = "<p onclick=x>a<script>b</script><a href='javascript:c'>d</a><img src='../e' alt=f>\
                      <img src=g.png><eq>x<b>&lt;</b></eq></p>";
        let expected = "<p>ad<!--f-->".replace("<!--f-->", "f") + "<img alt=\"\" src=\"h/g.png\"/><eq>x&lt;</eq></p>";
        assert_eq!(html(markup, "h/"), expected);
        assert_eq!(html("<li>a</li>", ""), "<ul><li>a</li></ul>");
    }

    #[test]
    fn addresses() {
        assert_eq!(link(" http://a/b c&amp;amp;d ").unwrap(), "http://a/b%20c&d");
        for address in ["//a", "javascript:a", "http://", "mailto:", "a\u{1}"] {
            assert_eq!(link(address), None, "{address}");
        }
        assert_eq!(picture("a%2e%2e/b", "").unwrap(), "a%2e%2e/b");
        for address in ["%2e%2e/b", "a\\b", "data:image/png;base64,AAAA", "?a", "ftp://a/b"] {
            assert_eq!(picture(address, ""), None, "{address}");
        }
        assert_eq!(picture("a.png", "http://x/y?z"), None);
    }
}
