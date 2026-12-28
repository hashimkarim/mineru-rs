//! Drawings that were Windows metafiles: SVG files that `metafile` makes, with
//! a PNG file of the same in them. The port of `extract_generated_svg_fallback`.

use xml::{Element, Node};

const SVG: &str = "http://www.w3.org/2000/svg";
const MAX_NODES: usize = 100_000;

/// The attributes that such a file has, by element.
fn attributes(tag: &str) -> Option<&'static [&'static str]> {
    Some(match tag {
        "svg" => &["width", "height", "viewBox", "data-metafile-render"],
        "metadata" => &["id", "data-mime"],
        "defs" => &[],
        "clipPath" => &["id"],
        "path" => &[
            "d",
            "fill",
            "fill-rule",
            "fill-opacity",
            "opacity",
            "stroke",
            "stroke-width",
            "stroke-linecap",
            "stroke-linejoin",
            "stroke-miterlimit",
            "stroke-opacity",
            "stroke-dasharray",
        ],
        "g" => &["clip-path"],
        "image" => &["width", "height", "transform", "href"],
        "text" => &[
            "x",
            "y",
            "fill",
            "opacity",
            "font-family",
            "font-size",
            "font-weight",
            "font-style",
            "text-anchor",
            "dominant-baseline",
            "text-decoration",
            "transform",
        ],
        "rect" => &["x", "y", "width", "height", "fill", "opacity"],
        _ => return None,
    })
}

fn png(uri: &str) -> Option<Vec<u8>> {
    let picture = uri.starts_with("data:image/png;").then(|| super::read_uri(uri))??;
    Some(picture.data.to_vec())
}

fn is_good(tag: &str, name: &str, value: &str) -> bool {
    let lower = value.to_lowercase();
    if lower.contains("javascript:") || lower.contains("data:text") || name != "clip-path" && lower.contains("url(") {
        return false;
    }
    match name {
        "href" => png(value).is_some(),
        "clip-path" => pyext::re!(r"^url\(#metafile-render-clip-\d+\)\Z").is_match(value),
        "transform" => pyext::re!(r"^(?:matrix|rotate)\([0-9eE+.,\- ]+\)\Z").is_match(value),
        "d" => value.bytes().all(|b| b.is_ascii_digit() || b"MmLlCcZzeE+.,- ".contains(&b)),
        _ => attributes(tag).is_some_and(|names| names.contains(&name)),
    }
}

/// The PNG file in a drawing and its size; `None` if the drawing is not one of
/// ours or has something unknown in it.
pub fn generated_png(data: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let root = super::read_svg(data)?;
    let side = |name: &str| root.attr(name).and_then(pyext::parse_int).filter(|side| (1..=8192).contains(side));
    let (width, height) = (side("width")?, side("height")?);
    let is_ours = &*root.name == "svg"
        && root.attr("data-metafile-render") == Some("wmf-emf")
        && root.attr("viewBox") == Some(&format!("0 0 {width} {height}"));
    if !is_ours {
        return None;
    }
    let mut found = None;
    for (count, element) in std::iter::once(&root).chain(root.descendants()).enumerate() {
        let known = attributes(&element.name).filter(|_| element.ns.as_deref() == Some(SVG) && count < MAX_NODES)?;
        let is_known =
            |a: &xml::Attr| a.ns.is_none() && known.contains(&&*a.name) && is_good(&element.name, &a.name, &a.value);
        if !element.attrs.iter().all(is_known) {
            return None;
        }
        let text = own_text(element);
        if &*element.name == "metadata" {
            let is_png = element.attr("id") == Some("metafile-render-raster-fallback")
                && element.attr("data-mime") == Some("image/png");
            if !is_png || found.is_some() {
                return None;
            }
            found = Some(png(&format!("data:image/png;base64,{}", pyext::strip(&text)))?);
        } else if &*element.name != "text" && !pyext::strip(&text).is_empty() {
            return None;
        }
    }
    Some((found?, width as u32, height as u32))
}

fn own_text(element: &Element) -> String {
    let texts = element.children.iter().filter_map(|child| match child {
        Node::Text(text) | Node::CData(text) => Some(text.as_str()),
        _ => None,
    });
    texts.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_drawings() {
        let file = |inner: &str| {
            format!(
                "<svg xmlns=\"{SVG}\" width=\"2\" height=\"3\" viewBox=\"0 0 2 3\" data-metafile-render=\"wmf-emf\">\
                 <metadata id=\"metafile-render-raster-fallback\" data-mime=\"image/png\">iVBORw0KGgo=</metadata>\
                 {inner}</svg>"
            )
        };
        let png = b"\x89PNG\r\n\x1a\n".to_vec();
        assert_eq!(generated_png(file("<path d=\"M0 0\"/>").as_bytes()), Some((png, 2, 3)));
        for inner in ["<path d=\"x\"/>", "<path onclick=\"M\"/>", "<script/>", "text", "<g clip-path=\"url(a)\"/>"] {
            assert_eq!(generated_png(file(inner).as_bytes()), None, "{inner}");
        }
    }
}
