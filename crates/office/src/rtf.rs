//! Rich Text Format: the port of `rtf`.

mod convert;
mod lexer;
mod locales;
mod math;
mod parser;
mod prelude;
mod tables;

use blocks::document::{self, Properties};

use self::lexer::{after, leading_number, named_groups, number_of, text_of};
use self::prelude::Prelude;
use crate::{Pages, Result, wrong};

const MOST_BYTES: usize = 128 << 20;

/// The data from the first brace on.
fn body(data: &[u8]) -> Result<&[u8]> {
    if data.len() > MOST_BYTES {
        return wrong("an RTF file is too large");
    }
    let start = &data[..data.len().min(128)];
    let is_rtf = |rest: &[u8]| rest.get(..5).is_some_and(|start| start.eq_ignore_ascii_case(b"{\\rtf"));
    match start.iter().position(|b| *b == b'{').filter(|at| is_rtf(&data[*at..])) {
        Some(at) => Ok(&data[at..]),
        None => wrong("not an RTF document"),
    }
}

/// Converts a file to its one page.
pub fn convert(data: &[u8]) -> Result<Pages> {
    let data = body(data)?;
    let prelude = Prelude::read(data)?;
    Ok(vec![convert::page(&parser::parse(data, &prelude)?)?])
}

fn date(group: &[u8], properties: &mut Properties) -> Option<String> {
    let last = |name| Some(after(group, name).filter_map(|rest| leading_number(rest, false)).last()?.0);
    let mut out = format!("{:04}", last("yr")?);
    for (before, name) in [("-", "mo"), ("-", "dy"), ("T", "hr"), (":", "min"), (":", "sec")] {
        let Some(value) = last(name) else { break };
        out += &format!("{before}{value:02}");
    }
    properties.date(&out)
}

/// What a file says about itself.
pub fn properties(data: &[u8]) -> Result<Properties> {
    let Prelude { page, info: basic, .. } = Prelude::read(body(data)?)?;
    let mut out = Properties {
        title: basic.title,
        authors: document::values(basic.author.as_deref()),
        subject: basic.subject,
        keywords: document::values(basic.keywords.as_deref()),
        ..Properties::default()
    };
    if let Some(info) = named_groups(data, "info")?.first() {
        let first = |name| Ok(named_groups(info, name)?.first().copied());
        out.created_at = first("creatim")?.and_then(|group| date(group, &mut out));
        out.modified_at = first("revtim")?.and_then(|group| date(group, &mut out));
        if let Some(comment) = first("doccomm")? {
            out.description = document::text(&text_of(comment, page)?);
        }
        out.page_count = number_of(info, "nofpages").and_then(|count| usize::try_from(count).ok());
        out.page_count_kind = out.page_count.map(|_| "declared");
    }
    if let Some(generator) = named_groups(data, "generator")?.first() {
        out.creator_application = document::text(text_of(generator, page)?.trim_end_matches(';'));
    }
    if let Some(language) = number_of(&data[..data.len().min(4096)], "deflang") {
        let known = locales::LOCALES.binary_search_by_key(&language, |(number, _)| i64::from(*number));
        out.languages.extend(known.ok().map(|i| locales::LOCALES[i].1.to_string()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use blocks::block::Kind;

    use super::*;

    #[test]
    fn converts_text_lists_and_tables() {
        let data = br"{\rtf1\ansi{\stylesheet{\s1 heading 1;}}{\info{\title T}{\creatim\yr2020\mo1\dy2}{\nofpages3}}
\deflang1033\pard\s1 Head\par\pard\plain\b x\b0 {\footnote\pard note\par}\par
{\pntext\'B7\tab}\ls5 item\par\pard\trowd\cellx10\cellx20\intbl a\cell b\cell\row\pard}";
        let pages = convert(data).unwrap();
        let kinds: Vec<Kind> = pages[0].iter().map(|block| block.kind).collect();
        assert_eq!(kinds, [Kind::ParagraphTitle, Kind::Text, Kind::List, Kind::Table, Kind::PageFootnote]);
        assert_eq!(pages[0][3].plain(), "<table><tr><td><p>a</p></td><td><p>b</p></td></tr></table>");
        assert_eq!(pages[0][4].plain(), "[1] note");
        let properties = properties(data).unwrap();
        assert_eq!(properties.created_at.as_deref(), Some("2020-01-02"));
        assert_eq!((properties.page_count, properties.languages), (Some(3), vec!["en-US".to_string()]));
    }
}
