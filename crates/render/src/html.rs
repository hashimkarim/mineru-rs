//! HTML: the port of `render/_internal/html`.

pub(crate) mod blocks;
pub(crate) mod inline;
pub(crate) mod sanitize;
mod table;

use std::collections::{HashMap, HashSet};

use ::blocks::block::{Kind, Picture};
use ::blocks::post::Page;
use pyext::re;
use soup::Soup;

use crate::files::Files;
use crate::plan::{note_places, plan};
use crate::{Mode, anchors};

#[derive(Clone, Debug)]
pub struct Options {
    pub mode: Mode,
    /// Stands before the paths of pictures.
    pub base: String,
    /// A whole page with its styles, or only the `article`.
    pub is_whole: bool,
    pub title: Option<String>,
    /// Notes at each element where it stands in the document.
    pub has_places: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { mode: Mode::Default, base: String::new(), is_whole: true, title: None, has_places: false }
    }
}

const STYLES: &str = include_str!("../data/document.css");
/// Programs from the network that show formulas, colour code and draw
/// flowcharts.
const MATH: &str = include_str!("../data/mathjax.html");
const CODE: &str = include_str!("../data/prism.html");
const FLOWCHARTS: &str = include_str!("../data/mermaid.html");

pub fn render(pages: &[Page], options: &Options) -> String {
    let noted = options.has_places.then(|| {
        let mut pages = pages.to_vec();
        note_places(&mut pages);
        pages
    });
    let source = noted.as_deref().unwrap_or(pages);
    let mut writer = blocks::Writer { options, ids: ids(pages), written: HashSet::new(), placed: HashSet::new() };
    let mode = if options.mode == Mode::Full { "full" } else { "default" };
    let written: Vec<Vec<String>> = plan(source, options.mode)
        .iter()
        .map(|page| page.iter().map(|planned| writer.top(planned)).filter(|text| !text.is_empty()).collect())
        .collect();
    let body = match options.mode {
        Mode::Default => written.concat().join("\n"),
        Mode::Full => {
            let section = |(page, blocks): (&Page, Vec<String>)| {
                let blocks = blocks.join("\n");
                format!("<section class=\"docvortex-page\" data-page-idx=\"{}\">\n{blocks}\n</section>", page.index)
            };
            let sections: Vec<String> = pages.iter().zip(written).map(section).collect();
            sections.join("\n<hr class=\"docvortex-page-break\" aria-hidden=\"true\">\n")
        }
    };
    let article = format!(
        "<article class=\"docvortex-document docvortex-document--{mode}\" data-docvortex-html-version=\"1\" \
         data-render-mode=\"{mode}\">\n{body}\n</article>"
    );
    if options.is_whole { page(&article, &title(pages, options)) } else { article }
}

/// Puts the picture files into the HTML; `None` if one is not there.
pub fn with_pictures(html: &str, files: &Files) -> Option<String> {
    let mut soup = Soup::parse(html);
    for id in soup.find_all(0, &["img"]) {
        let Some(source) = soup.attr_str(id, "src").filter(|source| !source.is_empty()) else { continue };
        if source.starts_with("data:") {
            media::read_uri(source)?;
            continue;
        }
        let path = pyext::unquote(source);
        let data = files.get(&path).filter(|_| ::blocks::read::is_safe_path(&path))?;
        let format = match path.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
            "jpg" | "jpeg" => "jpeg",
            "svg" => "svg+xml",
            "png" => "png",
            "gif" => "gif",
            "webp" => "webp",
            "bmp" => "bmp",
            "tif" | "tiff" => "tiff",
            _ => return None,
        };
        let uri = Picture { format: format.into(), data: data.clone() }.uri();
        soup.set_attr(id, "src", &uri);
    }
    Some(soup.to_string())
}

fn page(article: &str, title: &str) -> String {
    // A `<` only stands before the name of an element.
    let programs = [
        (["<span class=\"docvortex-math ", "<div class=\"docvortex-math "].as_slice(), MATH),
        (&["<code class=\"language-"], CODE),
        (&["<div class=\"docvortex-flowchart\""], FLOWCHARTS),
    ];
    let needed = programs.iter().filter(|(signs, _)| signs.iter().any(|sign| article.contains(sign)));
    let programs = needed.map(|(_, program)| *program).collect::<Vec<_>>().join("\n");
    let title = pyext::html_escape_text(&visible(title));
    format!(
        "<!doctype html>\n<html lang=\"und\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n<title>{title}</title>\n\
         <style>{STYLES}</style>\n{programs}\n</head>\n<body class=\"docvortex-html-body\">\n{article}\n</body>\n</html>"
    )
}

fn title(pages: &[Page], options: &Options) -> String {
    document_title(pages, options.title.as_deref()).unwrap_or_else(|| "DocVortex Document".into())
}

/// The title that is asked for, or the first one in the document.
pub(crate) fn document_title(pages: &[Page], asked: Option<&str>) -> Option<String> {
    let asked = asked.map(|title| pyext::strip(title).to_string());
    asked.filter(|title| !title.is_empty()).or_else(|| {
        let titles = pages.iter().flat_map(|page| &page.blocks).filter(|block| block.kind == Kind::DocTitle);
        titles.map(|block| pyext::strip(&block.plain()).to_string()).find(|title| !title.is_empty())
    })
}

/// The `id` in the HTML for each name that links can lead to.
fn ids(pages: &[Page]) -> HashMap<String, String> {
    let mut ids = HashMap::new();
    let mut used = HashSet::new();
    for name in anchors::all(pages) {
        if ids.contains_key(name) {
            continue;
        }
        let base = re!(r"\s+").sub("-", &visible(name)).into_owned();
        let more = (2..).map(|number| format!("{base}-{number}"));
        let id = std::iter::once(base.clone()).chain(more).find(|id| !used.contains(id));
        let id = id.expect("there are always more numbers");
        used.insert(id.clone());
        ids.insert(name.to_string(), id);
    }
    ids
}

/// Control characters as signs that HTML can have.
pub(crate) fn visible(text: &str) -> String {
    let is_control = |c: char| matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f');
    text.replace(is_control, "\u{fffd}")
}
