//! Takes the pictures out of a document, as files of their own: the port of
//! `materialize_middle` in `export/{files,_images}.py`.

use std::collections::BTreeMap;
use std::sync::Arc;

use blocks::block::{Block, Content, Kind, Picture};
use blocks::document::Document;
use pyext::re;
use pyext::url::Url;
use soup::Soup;

/// The files by their paths.
pub type Files = BTreeMap<String, Arc<[u8]>>;

/// Moves all pictures of a document into files with the page, the kind and the
/// number of the block in their names. Refuses documents that show files which
/// are no pictures or are not there.
pub fn take_pictures(document: &mut Document) -> Result<Files, String> {
    let files = move_pictures(document)?;
    document.pages.iter().flat_map(|page| &page.blocks).try_for_each(|block| check(block, &files))?;
    Ok(files)
}

/// Moves all pictures of a document into files, whether or not files that it
/// shows besides are there: `materialize_middle`.
pub fn move_pictures(document: &mut Document) -> Result<Files, String> {
    let mut files = Files::new();
    for page in &mut document.pages {
        for block in &mut page.blocks {
            let owner = (block.kind, block.index);
            take(block, page.index, owner, &mut files);
        }
    }
    for (path, data) in &files {
        if !media::is_valid(data, path.rsplit('.').next().unwrap_or_default()) {
            return Err(format!("not a picture: {path}"));
        }
    }
    if let Some(markdown) = document.markdown.take() {
        // The same pictures in the same order. Two may look the same.
        let mut left = Vec::new();
        document.pages.iter().flat_map(|page| &page.blocks).for_each(|block| shown(block, &mut left));
        let link = |source: &str, _| {
            let Some(picture) = Picture::from_uri(source) else { return Ok(None) };
            let at = left.iter().position(|path| files.get(path).is_some_and(|data| *data == picture.data));
            Ok(at.map(|at| left.remove(at)))
        };
        document.markdown = Some(change_sources(&markdown, link)?);
    }
    Ok(files)
}

/// Whether all pictures that a block shows are there: `validate_materialized_assets`.
fn check(block: &Block, files: &Files) -> Result<(), String> {
    let is_there = |path: &str| files.contains_key(path).then_some(()).ok_or_else(|| format!("no picture: {path}"));
    block.image.path.as_deref().filter(|path| !path.is_empty()).map_or(Ok(()), is_there)?;
    if let (Kind::ImageBody | Kind::TableBody | Kind::ChartBody, Content::Plain(html)) = (block.kind, &block.content)
        && html.to_lowercase().contains("<img")
    {
        let soup = Soup::parse(html);
        for id in soup.find_all(0, &["img"]) {
            let Some(source) = soup.attr_str(id, "src").filter(|source| !source.is_empty()) else { continue };
            if !Url::split(source).is_some_and(|url| matches!(url.scheme.as_str(), "http" | "https")) {
                is_there(source)?;
            }
        }
    }
    block.children().iter().try_for_each(|child| check(child, files))
}

/// The addresses of the pictures in a block.
fn shown(block: &Block, out: &mut Vec<String>) {
    out.extend(block.image.path.clone());
    if let (Kind::TableBody, Content::Plain(html)) = (block.kind, &block.content) {
        let note = |source: &str, _| {
            out.push(source.into());
            Ok(None)
        };
        change_sources(html, note).expect("nothing is refused");
    }
    block.children().iter().for_each(|child| shown(child, out));
}

fn extension(format: &str) -> String {
    let format = format.to_lowercase();
    match format.split('+').next() {
        Some("jpeg") => "jpg".into(),
        Some(first) => first.into(),
        None => format,
    }
}

/// Adds a file. One with other content that has its name gets another name.
fn add(files: &mut Files, stem: &str, picture: Picture) -> String {
    let extension = extension(&picture.format);
    let names = std::iter::once(String::new()).chain((1..).map(|n| format!("_duplicate_{n}")));
    let paths = names.map(|name| format!("{stem}{name}.{extension}"));
    let is_free = |path: &String| files.get(path).is_none_or(|data| *data == picture.data);
    let path = paths.into_iter().find(is_free).expect("there are always more names");
    files.insert(path.clone(), picture.data);
    path
}

fn take(block: &mut Block, page: usize, owner: (Kind, Option<usize>), files: &mut Files) {
    use Kind::*;
    if matches!(block.kind, Code | CodeBody | AlgorithmBody) {
        return;
    }
    let owner = if matches!(block.kind, Image | Table | Chart) { (block.kind, block.index) } else { owner };
    let (kind, number) = (owner.0.name(), owner.1.unwrap_or_default());
    if let Some(picture) = block.image.inline.take() {
        block.image.path = Some(add(files, &format!("images/page_{page}_{kind}_{number}"), picture));
        block.image.url = None;
    }
    if matches!(block.kind, ImageBody | TableBody | ChartBody)
        && let Content::Plain(html) = &mut block.content
        && html.contains("data:")
    {
        let name = if owner.0 == Image { kind.to_string() } else { format!("{kind}_image") };
        *html = take_from_html(html, &format!("images/page_{page}_{name}_{number}"), files);
    }
    for child in block.children_mut() {
        take(child, page, owner, files);
    }
}

/// Numbers all pictures in the HTML and moves those that are in it into files.
fn take_from_html(html: &str, stem: &str, files: &mut Files) -> String {
    let take = |source: &str, number: usize| {
        Ok(Picture::from_uri(source).map(|picture| add(files, &format!("{stem}_{number}"), picture)))
    };
    change_sources(html, take).unwrap_or_default()
}

/// Writes the addresses of pictures in HTML anew, where `change` gives a new
/// one for the address and its number.
pub fn change_sources(
    html: &str,
    mut change: impl FnMut(&str, usize) -> Result<Option<String>, String>,
) -> Result<String, String> {
    let images =
        re!(concat!(r#"(?is)(<img\b(?:[^>"']|"[^"]*"|'[^']*')*?\s+src\s*=\s*)"#, r#"(?:"(.*?)"|'(.*?)'|([^\s>]+))"#));
    let mut out = String::with_capacity(html.len());
    let mut at = 0;
    for (number, found) in (1..).zip(images.captures_all(html)) {
        let source = found.get(2).or(found.get(3)).or(found.get(4)).expect("one of the three is there");
        let address = soup::unescape(source.as_str());
        let Some(new) = change(pyext::strip(&address), number)? else { continue };
        out.push_str(&html[at..source.start()]);
        out.push_str(&pyext::html_escape(&new));
        at = source.end();
    }
    Ok(out + &html[at..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_in_html() {
        let mut files = Files::new();
        let html = "<img src='http://a/b'><img alt=\"x\" src=\"data:image/png;base64,AAAA\"><IMG src=data:image/jpeg;base64,AAAB >";
        let found = take_from_html(html, "images/page_0_table_image_2", &mut files);
        let expected = "<img src='http://a/b'><img alt=\"x\" src=\"images/page_0_table_image_2_2.png\"><IMG src=images/page_0_table_image_2_3.jpg >";
        assert_eq!(found, expected);
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn names_are_used_once() {
        let mut files = Files::new();
        let picture = |byte| Picture::webp(vec![byte]);
        assert_eq!(add(&mut files, "a", picture(1)), "a.webp");
        assert_eq!(add(&mut files, "a", picture(1)), "a.webp");
        assert_eq!(add(&mut files, "a", picture(2)), "a_duplicate_1.webp");
    }
}
