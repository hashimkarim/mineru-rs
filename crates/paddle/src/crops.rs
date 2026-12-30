//! What is cut out of a page: the port of `CropByBoxes`, `merge_blocks` and
//! `crop_margin`.

use imgops::{Rgb, rgb_to_gray};
use vision::layout::paddle::Region;
use vision::layout::{Label, Pixels};

use crate::{Block, is_picture, polygon};

/// A region with its picture, which is white outside of the four corners.
pub fn cut(page: &Rgb, region: &Region) -> Block {
    let [x0, y0, x1, y1] = region.bbox;
    let mut image = page.crop(x0 as usize, y0 as usize, x1 as usize, y1 as usize);
    let inside = polygon::fill(image.w, image.h, region.quad.map(|[x, y]| [x as i64 - x0, y as i64 - y0]));
    for (pixel, _) in image.data.iter_mut().zip(inside).filter(|(_, is_inside)| !is_inside) {
        *pixel = [255; 3];
    }
    let Region { label, bbox, quad, .. } = *region;
    Block {
        label,
        bbox,
        quad,
        image: Some(image),
        group: None,
        content: String::new(),
        answer: String::new(),
        picture: None,
    }
}

/// On which side pictures that are put together are in line.
#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
    Center,
}

fn is_near(a: i64, b: i64) -> bool {
    (a - b).abs() <= 5
}

fn overlaps(a: &Pixels, b: &Pixels) -> bool {
    a[2].min(b[2]) > a[0].max(b[0]) && a[3].min(b[3]) > a[1].max(b[1])
}

/// How a text goes on the one before it, if it does: in the next column, or
/// below it around a picture.
fn joint(before: &Block, block: &Block, others: &[Pixels]) -> Option<Align> {
    if block.label != Label::Text || before.label != Label::Text {
        return None;
    }
    let (a, b) = (&before.bbox, &block.bbox);
    let is_beside = a[2].min(b[2]) <= a[0].max(b[0]);
    let widest = (a[2] - a[0]).max(b[2] - b[0]) as f64;
    if is_beside {
        let is_next = b[0] > a[2] && b[1] < a[3] && ((b[0] - a[2]) as f64) < widest * 0.3;
        return is_next.then_some(Align::Center);
    }
    let highest = (a[3] - a[1]).max(b[3] - b[1]) as f64;
    let both = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    let (left, right) = (is_near(a[0], b[0]), is_near(a[2], b[2]));
    let is_below = b[3] >= a[1] && (((b[1] - a[3]).abs()) as f64) < highest * 0.5 && left != right;
    (is_below && others.iter().any(|other| overlaps(&both, other))).then_some(if left {
        Align::Left
    } else {
        Align::Right
    })
}

/// Puts pictures below each other on white.
fn stack(images: &[&Rgb], aligns: &[Align]) -> Rgb {
    let mut offsets = vec![0];
    let mut width = images[0].w;
    for (image, align) in images[1..].iter().zip(aligns) {
        let wide = width.max(image.w);
        let shift = |own: usize| match align {
            Align::Center => (wide - own) / 2,
            Align::Right => wide - own,
            Align::Left => 0,
        };
        offsets.iter_mut().for_each(|offset| *offset += shift(width));
        offsets.push(shift(image.w));
        width = wide;
    }
    let mut out = Rgb::new(width, images.iter().map(|image| image.h).sum(), [255; 3]);
    let mut top = 0;
    for (image, x) in images.iter().zip(offsets) {
        for y in 0..image.h {
            out.row_mut(top + y)[x..x + image.w].copy_from_slice(image.row(y));
        }
        top += image.h;
    }
    out
}

/// Puts texts together that belong to each other, so that they are read at
/// once. What stood between them comes after them.
pub fn merge(mut blocks: Vec<Block>) -> Vec<Block> {
    let is_apart = |block: &Block| is_picture(block.label) || block.label == Label::Table;
    let others: Vec<Pixels> = blocks.iter().filter(|b| is_apart(b)).map(|b| b.bbox).collect();
    let mut groups: Vec<(Vec<usize>, Vec<Align>)> = Vec::new();
    for at in (0..blocks.len()).filter(|at| !is_apart(&blocks[*at])) {
        let before = groups.last().and_then(|(members, _)| members.last());
        match (before.and_then(|before| joint(&blocks[*before], &blocks[at], &others)), groups.last_mut()) {
            (Some(align), Some((members, aligns))) => {
                members.push(at);
                aligns.push(align);
            }
            _ => groups.push((vec![at], Vec::new())),
        }
    }
    let mut order = Vec::new();
    for (members, aligns) in &groups {
        let images: Vec<&Rgb> = members.iter().filter_map(|at| blocks[*at].image.as_ref()).collect();
        let (w, h) = (images.iter().map(|i| i.w).max(), images.iter().map(|i| i.h).sum::<usize>());
        if h < 3 * w.unwrap_or(0) {
            let whole = (images.len() > 1).then(|| stack(&images, aligns));
            for at in members {
                blocks[*at].group = Some(members[0]);
            }
            if let Some(whole) = whole {
                members.iter().for_each(|at| blocks[*at].image = None);
                blocks[members[0]].image = Some(whole);
            }
        }
        let (first, last) = (members[0], members[members.len() - 1]);
        // What is before the group and not yet there.
        order.extend((0..first).filter(|at| is_apart(&blocks[*at]) && !order.contains(at)).collect::<Vec<_>>());
        order.extend(members);
        order.extend((first..last).filter(|at| is_apart(&blocks[*at])));
    }
    order.extend((0..blocks.len()).filter(|at| is_apart(&blocks[*at]) && !order.contains(at)).collect::<Vec<_>>());
    let mut blocks: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    order.into_iter().filter_map(|at| blocks[at].take()).collect()
}

/// A formula without the empty space around it.
pub fn without_margin(image: &Rgb) -> Rgb {
    let gray = rgb_to_gray(image.data.as_flattened());
    let (Some(least), Some(most)) = (gray.iter().min(), gray.iter().max()) else { return image.clone() };
    if least == most {
        return image.clone();
    }
    let is_ink = |v: &u8| (f64::from(v - least) / f64::from(most - least) * 255.0) as u8 <= 200;
    let (mut x0, mut y0, mut x1, mut y1) = (image.w, image.h, 0, 0);
    for (y, row) in gray.chunks_exact(image.w).enumerate() {
        let (Some(first), Some(last)) = (row.iter().position(is_ink), row.iter().rposition(is_ink)) else { continue };
        (x0, x1) = (x0.min(first), x1.max(last + 1));
        (y0, y1) = (y0.min(y), y + 1);
    }
    let is_small = x1 < x0 + 3 || y1 < y0 + 3;
    if is_small { image.clone() } else { image.crop(x0, y0, x1, y1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(label: Label, bbox: Pixels) -> Block {
        let [x0, y0, x1, y1] = bbox;
        let image = Some(Rgb::new((x1 - x0) as usize, (y1 - y0) as usize, [0; 3]));
        Block {
            label,
            bbox,
            quad: [[0.0; 2]; 4],
            image,
            group: None,
            content: String::new(),
            answer: String::new(),
            picture: None,
        }
    }

    #[test]
    fn columns_are_read_together() {
        let blocks = vec![
            block(Label::Text, [0, 0, 100, 50]),
            block(Label::Text, [110, 0, 220, 40]),
            block(Label::Text, [400, 0, 500, 40]),
        ];
        let merged = merge(blocks);
        let sizes: Vec<_> = merged.iter().map(|b| b.image.as_ref().map(|i| (i.w, i.h))).collect();
        assert_eq!(sizes, [Some((110, 90)), None, Some((100, 40))]);
        assert_eq!(merged.iter().map(|b| b.group).collect::<Vec<_>>(), [Some(0), Some(0), Some(2)]);
        let whole = merged[0].image.as_ref().unwrap();
        assert_eq!([whole.row(0)[4], whole.row(0)[5], whole.row(50)[0]], [[255; 3], [0; 3], [0; 3]]);
    }

    #[test]
    fn a_picture_between_texts_comes_after_them() {
        let blocks = vec![
            block(Label::Text, [0, 0, 300, 100]),
            block(Label::Image, [200, 105, 300, 200]),
            block(Label::Text, [0, 110, 190, 200]),
            block(Label::Table, [0, 300, 100, 400]),
        ];
        let labels: Vec<Label> = merge(blocks).iter().map(|b| b.label).collect();
        assert_eq!(labels, [Label::Text, Label::Text, Label::Image, Label::Table]);
    }

    #[test]
    fn margins() {
        let mut image = Rgb::new(20, 10, [250; 3]);
        image.row_mut(3)[4..9].fill([0; 3]);
        assert_eq!(without_margin(&image).w, 20);
        (4..7).for_each(|y| image.row_mut(y)[5] = [9; 3]);
        assert_eq!((without_margin(&image).w, without_margin(&image).h), (5, 4));
    }
}
