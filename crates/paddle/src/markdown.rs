//! Blocks as Markdown: the port of `MarkdownConverter` and
//! `markdown_format_funcs.py` in PaddleX with `pretty`.

use pyext::re;
use vision::layout::Label;

use crate::Block;

pub fn on_one_line(text: &str) -> String {
    text.replace("-\n", "").replace('\n', " ")
}

fn centered(content: &str) -> String {
    format!("<div style=\"text-align: center;\">{}</div>\n", on_one_line(content))
}

/// A title, whose level follows from its number.
fn title(text: &str) -> String {
    let numbered = re!(concat!(
        r"^\s*((?:[1-9][0-9]*(?:\.[1-9][0-9]*)*[\.、]?",
        r"|[\(\（](?:[1-9][0-9]*|[一二三四五六七八九十百千万亿零壹贰叁肆伍陆柒捌玖拾]+)[\)\）]",
        r"|[一二三四五六七八九十百千万亿零壹贰叁肆伍陆柒捌玖拾]+[、\.]?",
        r"|(?:I|II|III|IV|V|VI|VII|VIII|IX|X)(?:\.|\s)))(\s*)(.*)$",
    ));
    let text = match numbered.captures(text) {
        Some(found) => format!("{} {}", pyext::strip(&found[1]), pyext::lstrip(&found[3])),
        None => text.to_string(),
    };
    let text = text.trim_end_matches('.');
    on_one_line(&format!("{} {text}", "#".repeat(text.matches('.').count() + 2)))
}

/// The level of a title.
pub fn level(text: &str) -> usize {
    title(text).bytes().take_while(|b| *b == b'#').count()
}

/// A text whose first word may be its title.
fn summary(text: &str) -> String {
    let mut words: Vec<String> = text.split(' ').map(String::from).collect();
    let first = words.iter_mut().find(|word| !pyext::strip(word).is_empty());
    if let Some(word) = first.filter(|word| ["摘要", "abstract"].contains(&word.to_lowercase().as_str())) {
        *word = format!("## {word}\n");
    }
    words.join(" ")
}

fn table(html: &str) -> String {
    let html = html.replace("<table>", "<table border=1 style='margin: auto; word-wrap: break-word;'>");
    let html = html.replace("<th>", "<th style='text-align: center; word-wrap: break-word;'>");
    format!("\n{}", html.replace("<td>", "<td style='text-align: center; word-wrap: break-word;'>"))
}

/// `None` for blocks that are left out. `width` is that of the page.
fn block(block: &Block, width: usize) -> Option<String> {
    use Label::*;
    let text = &block.content;
    Some(match block.label {
        AsideText | Footer | FooterImage | Footnote | FormulaNumber | Header | HeaderImage | Number => return None,
        // They were left out before.
        Reference => return None,
        ParagraphTitle => title(text),
        DocTitle => on_one_line(&format!("# {text}")),
        FigureTitle => centered(text),
        Text | VerticalText | ReferenceContent | VisionFootnote => text.replace("\n\n", "\n").replace('\n', "\n\n"),
        Abstract => summary(text),
        Content => text.replace("-\n", "  \n").replace('\n', "  \n"),
        Algorithm => text.trim_matches('\n').into(),
        DisplayFormula | InlineFormula => text.clone(),
        Table => table(text),
        Image | Chart | Seal => {
            let share = (block.bbox[2] - block.bbox[0]) as f64 / width as f64 * 100.0;
            let name = block.picture.as_deref().unwrap_or_default();
            centered(&format!(r#"<img src="{name}" alt="Image" width="{}%" />"#, share as i64))
        }
    })
}

pub fn write(blocks: &[Block], width: usize) -> String {
    let mut out = String::new();
    for text in blocks.iter().filter_map(|b| block(b, width)) {
        if !out.is_empty() {
            out += "\n\n";
        }
        out += &text;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(title("2.1 Data-\nsets"), "### 2.1 Datasets");
        assert_eq!(title("3 Results."), "## 3 Results");
        assert_eq!(title("4.Results"), "### 4. Results");
        assert_eq!(title("二、方法"), "## 二、 方法");
        assert_eq!(title("Summary"), "## Summary");
        assert_eq!(level("2.1.3 Data"), 4);
    }

    #[test]
    fn texts() {
        assert_eq!(summary(" Abstract We show"), " ## Abstract\n We show");
        assert_eq!(centered("a-\nb\nc"), "<div style=\"text-align: center;\">ab c</div>\n");
    }
}
