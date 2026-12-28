//! Writes the codes that stand for pictures in tables.

use imgops::Rgb;
use ttf_parser::{Face, OutlineBuilder};

/// Aileron, as Pillow has it.
static FONT: &[u8] = include_bytes!("../assets/aileron.ttf");
/// Lines of samples in a pixel.
const SAMPLES: usize = 4;

/// The straight parts of outlines, in pixels, with y down.
struct Lines {
    scale: f32,
    x: f32,
    y: f32,
    start: [f32; 2],
    at: [f32; 2],
    lines: Vec<[[f32; 2]; 2]>,
}

impl Lines {
    fn point(&self, x: f32, y: f32) -> [f32; 2] {
        [self.x + x * self.scale, self.y - y * self.scale]
    }

    fn go(&mut self, to: [f32; 2]) {
        self.lines.push([self.at, to]);
        self.at = to;
    }
}

impl OutlineBuilder for Lines {
    fn move_to(&mut self, x: f32, y: f32) {
        self.at = self.point(x, y);
        self.start = self.at;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.go(self.point(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.at, self.point(x1, y1), self.point(x, y));
        for step in 1..=8 {
            let t = step as f32 / 8.0;
            let u = 1.0 - t;
            self.go([0, 1].map(|i| u * u * a[i] + 2.0 * u * t * b[i] + t * t * c[i]));
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.at, self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        for step in 1..=12 {
            let t = step as f32 / 12.0;
            let u = 1.0 - t;
            self.go(
                [0, 1].map(|i| u * u * u * a[i] + 3.0 * u * u * t * b[i] + 3.0 * u * t * t * c[i] + t * t * t * d[i])
            );
        }
    }

    fn close(&mut self) {
        self.go(self.start);
    }
}

/// The outlines of a text whose first line starts at 0, and its extent.
fn outlines(face: &Face, text: &str, size: f32) -> (Vec<[[f32; 2]; 2]>, [f32; 4]) {
    let scale = size / f32::from(face.units_per_em());
    let y = f32::from(face.ascender()) * scale;
    let mut lines = Lines { scale, x: 0.0, y, start: [0.0; 2], at: [0.0; 2], lines: Vec::new() };
    for glyph in text.chars().filter_map(|c| face.glyph_index(c)) {
        face.outline_glyph(glyph, &mut lines);
        lines.x += f32::from(face.glyph_hor_advance(glyph).unwrap_or(0)) * scale;
    }
    let mut extent = [0.0, f32::INFINITY, lines.x, f32::NEG_INFINITY];
    for [_, y] in lines.lines.iter().flatten() {
        extent[1] = f32::min(extent[1], *y);
        extent[3] = f32::max(extent[3], *y);
    }
    (lines.lines, extent)
}

/// Colours what lies in the outlines, which are moved by `by`.
fn paint(image: &mut Rgb, lines: &[[[f32; 2]; 2]], by: [f32; 2], color: [u8; 3]) {
    let moved: Vec<_> = lines.iter().map(|line| line.map(|[x, y]| [x + by[0], y + by[1]])).collect();
    for row in 0..image.h {
        let mut cover = vec![0.0f32; image.w];
        for sample in 0..SAMPLES {
            let y = row as f32 + (sample as f32 + 0.5) / SAMPLES as f32;
            let mut crossings: Vec<(f32, i32)> = moved
                .iter()
                .filter(|[a, b]| (a[1] <= y) != (b[1] <= y))
                .map(|[a, b]| (a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), if a[1] < b[1] { 1 } else { -1 }))
                .collect();
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if winding == 0 {
                    continue;
                }
                let (from, to) = (pair[0].0.max(0.0), pair[1].0.min(image.w as f32));
                for (x, cover) in cover.iter_mut().enumerate().skip(from as usize) {
                    let part = to.min(x as f32 + 1.0) - from.max(x as f32);
                    if part <= 0.0 {
                        break;
                    }
                    *cover += part / SAMPLES as f32;
                }
            }
        }
        for (pixel, cover) in image.row_mut(row).iter_mut().zip(cover).filter(|(_, cover)| *cover > 0.0) {
            for (value, own) in pixel.iter_mut().zip(color) {
                let mixed = f32::from(*value) + (f32::from(own) - f32::from(*value)) * cover.min(1.0);
                *value = mixed.round() as u8;
            }
        }
    }
}

/// Writes text into the middle of a box, as large as fits well. Text that
/// does not fit is left out.
pub fn write(image: &mut Rgb, text: &str, [x0, y0, x1, y1]: [i64; 4], color: [u8; 3]) {
    let Ok(face) = Face::parse(FONT, 0) else { return };
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let measure = |size: i64| {
        let (lines, [x0, y0, x1, y1]) = outlines(&face, text, size as f32);
        (lines, x1 - x0, y1 - y0)
    };
    // As in Python, the largest size is searched by halves.
    let (mut least, mut most) = (4, 100.max((h * 0.7) as i64));
    let mut best = None;
    while least <= most {
        let size = (least + most) / 2;
        let found = measure(size);
        if found.1 <= w * 0.7 && found.2 <= h * 0.7 {
            best = Some(found);
            least = size + 1;
        } else {
            most = size - 1;
        }
    }
    let Some((lines, width, height)) = best else { return };
    let by = [x0 as f32 + (w - width) / 2.0, y0 as f32 + (h - height) / 2.0];
    paint(image, &lines, by, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_stands_in_the_box() {
        let mut image = Rgb::new(200, 100, [255; 3]);
        write(&mut image, "[ACDG]", [20, 10, 180, 90], [0; 3]);
        let dark: Vec<(usize, usize)> =
            (0..100).flat_map(|y| (0..200).map(move |x| (x, y))).filter(|(x, y)| image.row(*y)[*x][0] < 128).collect();
        assert!(dark.len() > 300);
        assert!(dark.iter().all(|(x, y)| (40..160).contains(x) && (10..90).contains(y)));
    }
}
