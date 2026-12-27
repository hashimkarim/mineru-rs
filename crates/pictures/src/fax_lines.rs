//! Fax compression in TIFF files: ITU-T T.4 (one and two dimensions) and T.6.

use fax::maps::{Mode, black, mode, white};
use fax::{BitReader, slice_reader};

/// How rows are coded.
#[derive(Clone, Copy, PartialEq)]
pub enum Coding {
    /// Runs only, each row starting on a byte.
    Rle,
    /// T.4: rows end with a mark; two-dimensional rows have a bit that says so.
    Group3 { is_2d: bool },
    /// T.6: every row refers to the one above.
    Group4,
}

/// A run of one colour, which may take several codes.
fn run(reader: &mut impl BitReader, is_black: bool) -> Option<usize> {
    let mut total = 0;
    loop {
        let code = usize::from(if is_black { black::decode(reader) } else { white::decode(reader) }?);
        total += code;
        if code < 64 {
            return Some(total);
        }
    }
}

/// The places where the colour changes in a row coded by its own runs.
fn row_1d(reader: &mut impl BitReader, w: usize) -> Option<Vec<usize>> {
    let (mut changes, mut at, mut is_black) = (Vec::new(), 0, false);
    while at < w {
        at = (at + run(reader, is_black)?).min(w);
        changes.push(at);
        is_black = !is_black;
    }
    Some(changes)
}

/// The same for a row coded by its difference from the one `above`.
fn row_2d(reader: &mut impl BitReader, above: &[usize], w: usize) -> Option<Vec<usize>> {
    let (mut changes, mut at, mut is_black) = (Vec::new(), 0usize, false);
    let mut is_start = true;
    while at < w {
        // The first change above to the right of here, to the other colour.
        let next = (usize::from(is_black)..above.len())
            .step_by(2)
            .find(|&i| above[i] > at || (is_start && above[i] == 0 && at == 0));
        let place = |i: usize| above.get(i).copied().unwrap_or(w);
        let b1 = next.map_or(w, place);
        match mode::decode(reader)? {
            Mode::Pass => at = next.map_or(w, |i| place(i + 1)),
            Mode::Horizontal => {
                for color in [is_black, !is_black] {
                    at = (at + run(reader, color)?).min(w);
                    changes.push(at);
                }
            }
            Mode::Vertical(by) => {
                at = b1.checked_add_signed(isize::from(by))?.min(w);
                changes.push(at);
                is_black = !is_black;
            }
            Mode::Extension | Mode::EOF => return None,
        }
        is_start = false;
    }
    Some(changes)
}

/// Decodes up to `h` rows of `w` pixels to packed bits, 1 for black. Rows after
/// an error are white.
pub fn decode(data: &[u8], w: usize, h: usize, coding: Coding) -> Vec<u8> {
    let stride = w.div_ceil(8);
    let mut out = vec![0u8; stride * h];
    let mut reader = slice_reader(data);
    let mut above: Vec<usize> = Vec::new();
    for row in out.chunks_mut(stride) {
        let changes = match coding {
            Coding::Group4 => row_2d(&mut reader, &above, w),
            Coding::Rle => {
                let changes = row_1d(&mut reader, w);
                let _ = reader.consume(reader.bits_to_byte_boundary());
                changes
            }
            Coding::Group3 { is_2d } => {
                // The mark is 11 zeros and a one, after any number of zeros.
                while reader.peek(11) == Some(0) && reader.peek(12) != Some(1) {
                    let _ = reader.consume(1);
                }
                if reader.peek(12) == Some(1) {
                    let _ = reader.consume(12);
                }
                let is_1d = !is_2d || {
                    let bit = reader.peek(1);
                    let _ = reader.consume(1);
                    bit != Some(0)
                };
                if is_1d { row_1d(&mut reader, w) } else { row_2d(&mut reader, &above, w) }
            }
        };
        let Some(changes) = changes else { break };
        for black in changes.chunks(2) {
            let end = black.get(1).copied().unwrap_or(w);
            for x in black[0]..end {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        above = changes;
    }
    out
}
