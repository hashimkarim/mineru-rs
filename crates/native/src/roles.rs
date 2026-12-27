//! What some short texts say about themselves: the port of `text_roles.py`.

use pyext::re;
use unicode_normalization::UnicodeNormalization;

/// The parts of a paper that have a heading of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Metadata,
    Abstract,
    Affiliations,
}

pub fn section(text: &str) -> Option<Section> {
    let text: String = text.nfkc().collect();
    match &*pyext::casefold(&re!(r"[\s:：]+").sub("", &text)) {
        "articleinfo" | "articleinformation" | "文章信息" | "论文信息" => Some(Section::Metadata),
        "abstract" | "summary" | "摘要" | "内容摘要" => Some(Section::Abstract),
        "affiliations" | "authoraffiliations" | "作者单位" | "作者机构" | "机构信息" => {
            Some(Section::Affiliations)
        }
        _ => None,
    }
}

/// Lines such as "Received 3 May", by what they state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Received,
    Revised,
    Accepted,
    Published,
    Keywords,
    Contact,
}

pub fn field(text: &str) -> Option<Field> {
    let text = pyext::strip(text);
    let fields = [
        (Field::Received, re!(r"(?i)^(?:received|收稿|收稿日期)")),
        (Field::Revised, re!(r"(?i)^(?:revised|修订|修回)")),
        (Field::Accepted, re!(r"(?i)^(?:accepted|录用|接受日期)")),
        (Field::Published, re!(r"(?i)^(?:available\s+online|published|出版日期|发表日期)")),
        (Field::Keywords, re!(r"(?i)^(?:key\s*words?|关键词|关键字)")),
        (Field::Contact, re!(r"(?i)(?:\bcorrespond(?:ing|ence)\b|通讯作者|通信作者|[\w.+-]+@[\w.-]+\.[a-z]{2,})")),
    ];
    fields.into_iter().find(|(_, form)| form.is_match(text)).map(|(field, _)| field)
}

/// The name of a journal, a copyright line or the kind of an article.
pub fn is_publication(text: &str) -> bool {
    re!(r"(?i)copyright|©|\bjournal\b|\bissn\b|\bdoi\b|出版|版权所有").is_match(text)
        || pyext::split_ws(text).count() <= 4
            && re!(r"(?i)\b(?:review|editorial|letter|research article|original article)\b|综述|研究论文")
                .is_match(text)
}

/// The text without what looks like formulas.
pub fn without_formulas(text: &str) -> String {
    let text: String = text.nfkc().collect();
    let expression = re!(
        r"(?:[A-Za-z\u00c0-\u02af\u0370-\u03ff][A-Za-z0-9_\u00c0-\u02af\u0370-\u03ff]*|\d+(?:\.\d+)?)(?:\s*[(\[{][^()\[\]{}\n]*[)\]}])*(?:\s*[+−\-*/=<>≤≥≠≈∝∈×÷^_]\s*(?:[A-Za-z\u00c0-\u02af\u0370-\u03ff][A-Za-z0-9_\u00c0-\u02af\u0370-\u03ff]*|\d+(?:\.\d+)?)(?:\s*[(\[{][^()\[\]{}\n]*[)\]}])*)+"
    );
    let call = re!(r"[A-Za-z\u00c0-\u02af\u0370-\u03ff][A-Za-z0-9_\u00c0-\u02af\u0370-\u03ff]*\s*\([^()\n]*\)");
    call.sub(" ", &expression.sub(" ", &text)).into_owned()
}

/// Whether a text has words beside its formulas.
pub fn has_prose(text: &str, least: usize) -> bool {
    let rest = without_formulas(text);
    re!(r"(?i)\b(?:where|with|when|from|that|then|the|this|these|which|is|are)\b").is_match(&rest)
        || re!(r"(?<![A-Za-z\d])[A-Za-z]{2,}(?![A-Za-z\d])").count(&rest) >= least
        || re!(r"[\u3400-\u9fff]").count(&rest) >= least
}
