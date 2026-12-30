//! Pictures in tables: a code covers each before the model reads the table,
//! and the picture takes its place in the answer. The port of
//! `tokenize_figure_of_table` and `untokenize_figure_of_table`.

use imgops::Rgb;
use pyext::re;
use vision::layout::paddle::Region;
use vision::layout::{Label, Pixels};

use crate::name;

/// A code and the name of the picture that it stands for.
pub type Token = (String, String);

pub struct Figure {
    pub name: String,
    pub bbox: Pixels,
    pub image: Rgb,
}

/// The pictures of a page, also those that other regions cover.
pub fn find(page: &Rgb, regions: &[Region]) -> Vec<Figure> {
    let figures = regions.iter().filter(|r| matches!(r.label, Label::Image | Label::Seal));
    let figure = |region: &Region| {
        let [x0, y0, x1, y1] = region.bbox;
        let image = page.crop(x0 as usize, y0 as usize, x1 as usize, y1 as usize);
        Figure { name: name(region.label, region.bbox), bbox: region.bbox, image }
    };
    figures.map(figure).collect()
}

/// The generator MT19937 of Matsumoto and Nishimura, started with one number.
struct Random {
    state: [u32; 624],
    at: usize,
}

impl Random {
    fn new(seed: u32) -> Self {
        const N: usize = 624;
        let mut state = [0u32; N];
        state[0] = 19_650_218;
        let mix = |v: u32| v ^ (v >> 30);
        for i in 1..N {
            state[i] = mix(state[i - 1]).wrapping_mul(1_812_433_253).wrapping_add(i as u32);
        }
        let mut i = 1;
        let mut step = |state: &mut [u32; N], factor: u32, add: u32| {
            state[i] = (state[i] ^ mix(state[i - 1]).wrapping_mul(factor)).wrapping_add(add);
            if factor == 1_566_083_941 {
                state[i] = state[i].wrapping_sub(i as u32);
            }
            i += 1;
            if i == N {
                state[0] = state[N - 1];
                i = 1;
            }
        };
        (0..N).for_each(|_| step(&mut state, 1_664_525, seed));
        (0..N - 1).for_each(|_| step(&mut state, 1_566_083_941, 0));
        state[0] = 0x8000_0000;
        Self { state, at: N }
    }

    fn next(&mut self) -> u32 {
        let n = self.state.len();
        if self.at == n {
            for i in 0..n {
                let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % n] & 0x7fff_ffff);
                self.state[i] = self.state[(i + 397) % n] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.at = 0;
        }
        let mut y = self.state[self.at];
        self.at += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// A number below `most`: as many bits as that has, until they are below it.
    fn below(&mut self, most: usize) -> usize {
        let unused = 32 - (usize::BITS - most.leading_zeros());
        loop {
            let value = (self.next() >> unused) as usize;
            if value < most {
                return value;
            }
        }
    }
}

/// The numbers for `count` pictures, without the digits 0, 1 and 9, in an order
/// that is always the same.
fn numbers(count: usize) -> Vec<usize> {
    let is_clear = |number: &usize| !number.to_string().contains(['0', '1', '9']);
    let mut out: Vec<usize> = (0..).filter(is_clear).take(count).collect();
    let mut random = Random::new(1024);
    for at in (1..count).rev() {
        out.swap(at, random.below(at + 1));
    }
    out
}

pub struct Covered {
    pub tokens: Vec<Token>,
    /// All pictures in the table, also those that are too small for a code.
    pub placed: Vec<String>,
}

/// Covers the pictures in a table.
pub fn cover(image: &mut Rgb, table: Pixels, figures: &[Figure]) -> Covered {
    const LEAST: i64 = 25;
    let mut out = Covered { tokens: Vec::new(), placed: Vec::new() };
    let numbers = numbers(figures.len());
    for (figure, number) in figures.iter().zip(numbers) {
        let [x0, y0, x1, y1] = figure.bbox;
        if x0 < table[0] || y0 < table[1] || x1 > table[2] || y1 > table[3] {
            continue;
        }
        out.placed.push(figure.name.clone());
        if (x1 - x0).min(y1 - y0) < LEAST {
            continue;
        }
        let place = [x0 - table[0], y0 - table[1], x1 - table[0], y1 - table[1]];
        // The right and lower edges belong to it.
        for y in place[1]..=place[3].min(image.h as i64 - 1) {
            let end = (place[2] + 1).min(image.w as i64) as usize;
            image.row_mut(y as usize)[place[0] as usize..end].fill([255; 3]);
        }
        let token = format!("[F{number}]");
        vlm::write_code(image, &token, place, [0; 3]);
        out.tokens.push((token, figure.name.clone()));
    }
    out
}

/// Puts the pictures where their codes are, if they are on the page.
pub fn uncover(text: &str, tokens: &[Token], known: &[String]) -> String {
    let picture = |found: &pyext::re::Captures| {
        let name = tokens.iter().find(|(token, _)| *token == found[0]).map(|(_, name)| name);
        match name.filter(|name| known.contains(name)) {
            Some(name) => format!(r#"<img src="{name}" alt="Image"" />"#),
            None => found[0].to_string(),
        }
    };
    re!(r"\[F(\d+)\]").sub_with(text, picture).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From `random.seed(1024); random.shuffle(...)` in Python 3.13.
    #[test]
    fn numbers_as_in_python() {
        assert_eq!(numbers(1), [2]);
        assert_eq!(numbers(5), [6, 4, 3, 5, 2]);
        assert_eq!(numbers(12), [24, 26, 25, 23, 4, 6, 5, 3, 7, 8, 22, 2]);
    }
}
