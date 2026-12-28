//! Cuts the pictures of figures, tables and formulas out of a page: the port
//! of DocVortex's `document/pdf/visuals.py`.

use blocks::block::{BBox, Block, Kind, Picture};
use imgops::{Rgb, encode_webp};
use native::geom;

/// So much of a block in a group of pictures belongs to it.
pub const IN_GROUP: f64 = 0.8;

/// What `bbox` (pixels) covers of a page.
pub fn cut(page: &Rgb, bbox: BBox) -> Option<Rgb> {
    let within = |v: f64, size: usize| v.clamp(0.0, size as f64) as usize;
    let (x0, y0) = (within(bbox[0].floor(), page.w), within(bbox[1].floor(), page.h));
    let (x1, y1) = (within(bbox[2].ceil(), page.w), within(bbox[3].ceil(), page.h));
    (x0 < x1 && y0 < y1).then(|| page.crop(x0, y0, x1, y1))
}

/// What `bbox` (pixels) covers of a page, turned upright.
pub fn crop(page: &Rgb, bbox: BBox, angle: i32) -> Option<Picture> {
    let image = cut(page, bbox)?.rot90(angle.rem_euclid(360) / 90);
    encode_webp(&image, 90.0, 0).map(Picture::webp)
}

pub fn is_visual(kind: Kind) -> bool {
    matches!(kind, Kind::Image | Kind::Chart | Kind::Table | Kind::Equation)
}

/// Whether a block still needs its picture.
pub fn needs_picture(block: &Block) -> bool {
    is_visual(block.kind) && block.image.inline.is_none()
}

/// Makes one picture of each group of pictures, without the blocks in it.
fn join_groups(blocks: &mut Vec<Block>) {
    let is_group = |b: &Block| b.kind == Kind::ImageBlock;
    let groups: Vec<BBox> = blocks.iter().filter(|b| is_group(b)).filter_map(|b| geom::valid(b.bbox?)).collect();
    let is_inside = |b: BBox| groups.iter().any(|group| geom::share_in(&b, group) >= IN_GROUP);
    blocks.retain(|b| is_group(b) || !b.bbox.and_then(geom::valid).is_some_and(is_inside));
    blocks.iter_mut().filter(|b| b.kind == Kind::ImageBlock).for_each(|b| b.kind = Kind::Image);
}

/// Gives the blocks of a page their pictures. `None` if one of them has no
/// size on the page.
pub fn attach(blocks: &mut Vec<Block>, page: &Rgb) -> Option<()> {
    join_groups(blocks);
    let (w, h) = (page.w as f64, page.h as f64);
    for block in blocks.iter_mut().filter(|b| needs_picture(b)) {
        let [x0, y0, x1, y1] = block.bbox?;
        let angle = if block.hints.angle % 90 == 0 { block.hints.angle } else { 0 };
        block.image.inline = Some(crop(page, [x0 * w, y0 * h, x1 * w, y1 * h], angle)?);
    }
    Some(())
}
