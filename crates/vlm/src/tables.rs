//! Pictures in tables: a code covers each before the model reads the table,
//! and the picture takes the place of the code in what it wrote. The port of
//! `post_process/table_image_processor.py`.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use blocks::block::{BBox, Kind};
use imgops::{Rgb, encode_jpeg};

use crate::layout::cover;
use crate::{Block, code};

/// A code and the picture it stands for, as a data URI.
pub type Token = (String, String);

/// The code with a number. Python draws them by lot.
fn name(number: usize) -> String {
    const LETTERS: &[u8] = b"ACDGHKTWXYZ2345678";
    let mut rest = (number * 7919 + 40_961) % LETTERS.len().pow(4);
    let mut out = String::new();
    for _ in 0..4 {
        out.push(LETTERS[rest % LETTERS.len()] as char);
        rest /= LETTERS.len();
    }
    out
}

/// The pictures in each of `tables`, from top to bottom.
pub fn pictures(blocks: &[Block], tables: &[usize]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); tables.len()];
    let area = |b: &BBox| (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0);
    // Seals lie over text, which must not be covered.
    let is_picture = |b: &Block| b.kind == Kind::Image && b.sub_type.as_deref() != Some("seal");
    for (at, block) in blocks.iter().enumerate().filter(|(_, block)| is_picture(block)) {
        let mut best: Option<(usize, f64, f64)> = None;
        for (slot, table) in tables.iter().enumerate() {
            let table = &blocks[*table].bbox;
            let (share, size) = (cover(&block.bbox, table), area(table));
            if share >= 0.9 && best.is_none_or(|(_, s, a)| share > s || share == s && size < a) {
                best = Some((slot, share, size));
            }
        }
        if let Some((slot, ..)) = best {
            out[slot].push(at);
        }
    }
    for own in &mut out {
        let start = |at: &usize| (blocks[*at].bbox[1], blocks[*at].bbox[0]);
        own.sort_by(|a, b| start(a).0.total_cmp(&start(b).0).then(start(a).1.total_cmp(&start(b).1)));
    }
    out
}

fn turned([x0, y0, x1, y1]: [i64; 4], [w, h]: [i64; 2], angle: i32) -> [i64; 4] {
    match angle {
        90 => [y0, w - x1, y1, w - x0],
        180 => [w - x1, h - y1, w - x0, h - y0],
        270 => [h - y1, x0, h - y0, x1],
        _ => [x0, y0, x1, y1],
    }
}

/// The mean of eight points around a box.
fn color_around(image: &Rgb, [x0, y0, x1, y1]: [i64; 4]) -> [u8; 3] {
    let (x, y) = ((x0 + x1).div_euclid(2), (y0 + y1).div_euclid(2));
    let (l, t, r, b) = (x0 - 2, y0 - 2, x1 + 2, y1 + 2);
    let points = [(l, t), (x, t), (r, t), (r, y), (r, b), (x, b), (l, b), (l, y)];
    let mut sum = [0u32; 3];
    for (x, y) in points {
        let (x, y) = (x.clamp(0, image.w as i64 - 1) as usize, y.clamp(0, image.h as i64 - 1) as usize);
        image.row(y)[x].iter().zip(&mut sum).for_each(|(value, sum)| *sum += u32::from(*value));
    }
    sum.map(|sum| (sum / 8) as u8)
}

/// Covers the pictures in a table with codes and turns it upright. Without
/// `writes` the covers stay empty.
pub fn mask(page: &Rgb, table: &Block, pictures: &[&Block], cut: Rgb, writes: bool) -> (Rgb, Vec<Token>) {
    let (w, h) = (page.w as f64, page.h as f64);
    let (left, top) = ((table.bbox[0] * w) as i64 as f64, (table.bbox[1] * h) as i64 as f64);
    let size = [cut.w as i64, cut.h as i64];
    let angle = table.angle.unwrap_or(0);
    let mut out = cut.rot90(angle / 90);
    let mut tokens: Vec<Token> = Vec::new();
    for picture in pictures {
        let b = [picture.bbox[0] * w, picture.bbox[1] * h, picture.bbox[2] * w, picture.bbox[3] * h];
        let (x0, y0) = ((b[0] - left).max(0.0) as i64, (b[1] - top).max(0.0) as i64);
        let (x1, y1) = ((b[2] - left).min(size[0] as f64) as i64, (b[3] - top).min(size[1] as f64) as i64);
        let [px0, py0, px1, py1] = b.map(|v| v as i64);
        if x1 <= x0 || y1 <= y0 || px1 <= px0 || py1 <= py0 {
            continue;
        }
        let token = format!("[{}]", name(tokens.len()));
        let own = page.crop_padded(px0, py0, px1, py1, [0; 3]).rot90(angle / 90);
        let uri = format!("data:image/jpeg;base64,{}", STANDARD.encode(encode_jpeg(&own)));
        let place = turned([x0, y0, x1, y1], size, angle);
        let color = color_around(&out, place);
        // As in Pillow, the right and lower edges belong to the rectangle.
        for y in place[1]..=place[3].min(out.h as i64 - 1) {
            let end = (place[2] + 1).min(out.w as i64) as usize;
            out.row_mut(y as usize)[place[0] as usize..end].fill(color);
        }
        let [r, g, b] = color.map(f64::from);
        let ink = if 0.299 * r + 0.587 * g + 0.114 * b < 128.0 { [255; 3] } else { [0; 3] };
        if writes {
            code::write(&mut out, &token, place, ink);
        }
        tokens.push((token, uri));
    }
    (out, tokens)
}

/// Puts the pictures where their codes are.
pub fn unmask(html: String, tokens: &[Token]) -> String {
    tokens.iter().fold(html, |html, (token, uri)| {
        let code = &token[1..token.len() - 1];
        let mut out = String::with_capacity(html.len());
        let mut rest = &html[..];
        while let Some(at) = rest.find('[') {
            let inner = pyext::lstrip(&rest[at + 1..]);
            let after = inner.strip_prefix(code).and_then(|after| pyext::lstrip(after).strip_prefix(']'));
            out += &rest[..at];
            match after {
                Some(after) => {
                    out += &format!("<img src=\"{uri}\"/>");
                    rest = after;
                }
                None => {
                    out.push('[');
                    rest = &rest[at + 1..];
                }
            }
        }
        out + rest
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes() {
        let names: std::collections::HashSet<String> = (0..1000).map(name).collect();
        assert_eq!(names.len(), 1000);
        let tokens = [("[AC23]".to_string(), "data:x".to_string())];
        assert_eq!(unmask("a [ AC23 ] [b".into(), &tokens), "a <img src=\"data:x\"/> [b");
    }

    #[test]
    fn covers_pictures() {
        let page = Rgb::new(100, 100, [200; 3]);
        let table = Block::new(Kind::Table, [0.1, 0.1, 0.9, 0.9]);
        let picture = Block::new(Kind::Image, [0.2, 0.2, 0.5, 0.5]);
        let blocks = [table.clone(), picture.clone()];
        assert_eq!(pictures(&blocks, &[0]), [vec![1]]);
        let (image, tokens) = mask(&page, &table, &[&picture], page.crop(10, 10, 90, 90), true);
        assert_eq!((image.w, tokens.len()), (80, 1));
        assert!(image.data.iter().any(|p| p[0] < 100));
    }
}
