//! Whether a line is a caption, a source or a note, by its text alone: the
//! port of `annotation_text.py`.

use pyext::re;
use unicode_normalization::UnicodeNormalization;

pub fn normalize(text: &str) -> String {
    let text: String = text.nfkc().collect();
    pyext::strip(&text).to_string()
}

/// "Source: …", "Note: …" and the like.
pub fn is_note(text: &str) -> bool {
    re!(r"(?is)^\s*(?:source(?:s|\(s\))?|data\s+source|note(?:s|\(s\))?|资料来源|数据来源|来源|注|备注)\s*[:：]\s*\S")
        .is_match(text)
}

/// The number of a caption and what follows it.
fn parts(text: &str) -> Option<(String, String)> {
    let english = re!(
        r"(?is)^\s*(?:fig(?:ure)?|tab(?:le)?|alg(?:orithm)?|listing|chart|scheme|diagram)(?=[.\s0-9])\.?(?:\s*)(?P<identifier>(?:(?:[A-Z]\s*[.-]?\s*)?\d+(?:\s*[-./–—]\s*[A-Z]?\d+)*[A-Z]?|[IVXLCDM]+|[零〇一二三四五六七八九十百千两]+))(?P<tail>.*)$"
    );
    let chinese = re!(
        r"(?is)^\s*(?:程序清单|图表|表格|算法|图|表)\s*(?P<identifier>(?:(?:[A-Z]\s*[.-]?\s*)?\d+(?:\s*[-./–—]\s*[A-Z]?\d+)*[A-Z]?|[IVXLCDM]+|[零〇一二三四五六七八九十百千两]+))(?P<tail>.*)$"
    );
    let found = english.captures(text).or_else(|| chinese.captures(text))?;
    let part = |name| found.name(name).map_or(String::new(), |m| m.as_str().to_string());
    Some((part("identifier"), part("tail")))
}

/// Whether the text goes on as a sentence about the figure.
fn is_reference(tail: &str) -> bool {
    let tail = pyext::lstrip(tail);
    let Some(first) = tail.chars().next() else { return false };
    if re!(r"^[（(][^）)]+[）)]\s*(?:[、,，]|和|及|与)").is_match(tail) {
        return true;
    }
    if ".:：-–—()[]（）".contains(first) {
        return false;
    }
    let english = re!(
        r"(?i)^(?:[,;]|and\b|or\b|&|shows?\b|illustrates?\b|presents?\b|depicts?\b|demonstrates?\b|lists?\b|summari[sz]es?\b|reports?\b|compares?\b|provides?\b|is\b|are\b|was\b|were\b|has\b|have\b|can\b)"
    );
    let chinese =
        re!(r"^(?:[,;，；、]|和|及|与|为|是|展示|显示|给出|说明|列出|分别|可见|表明|描述|呈现|汇总|所示|中(?:的|为)?)");
    english.is_match(tail) || chinese.is_match(tail) || first.is_ascii_lowercase()
}

/// "Figure 3: …", but not "Figure 3 shows …".
pub fn is_caption(text: &str) -> bool {
    parts(&normalize(text)).is_some_and(|(_, tail)| !is_reference(&tail))
}

pub fn number(text: &str) -> Option<String> {
    let (number, _) = parts(&normalize(text))?;
    Some(pyext::casefold(&number.nfkc().collect::<String>()))
}
