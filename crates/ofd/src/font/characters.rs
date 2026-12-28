//! Which character is which glyph (`cmap`).

use super::{Characters, array, u16_at, u32_at};

/// The pairs of all tables one after the other. `None` if there is a mistake.
pub fn read(data: &[u8]) -> Option<Characters> {
    let mut out = Vec::new();
    let mut seen: Vec<(usize, std::ops::Range<usize>)> = Vec::new();
    for i in 0..usize::from(u16_at(data, 2)?) {
        let at = u32_at(data, 4 + 8 * i + 4)? as usize;
        let table = data.get(at..)?;
        let format = u16_at(table, 0)?;
        let (length, header) = match format {
            8 | 10 | 12 | 13 => (u32_at(table, 4)? as usize, 16),
            14 | 15 => (u32_at(table, 2)? as usize, 10),
            _ => (usize::from(u16_at(table, 2)?), 6),
        };
        if length == 0 {
            continue;
        }
        let table = table.get(..length)?;
        if let Some((_, known)) = seen.iter().find(|(known, _)| *known == at) {
            out.extend_from_within(known.clone());
            continue;
        }
        let start = out.len();
        match format {
            0 | 2 | 4 | 6 | 12 | 13 | 14 | 15 if length < header => return None,
            0 if length != 262 => return None,
            0 => out.extend((0..).zip(&table[6..]).map(|(code, glyph)| (code, u32::from(*glyph)))),
            2 => high_bytes(&table[6..], &mut out)?,
            4 => segments(&table[6..], &mut out)?,
            6 => {
                let (first, count) = (u16_at(table, 6)?, u16_at(table, 8)?);
                let list = &table[10..];
                let list = &list[..list.len().min(2 * usize::from(count))];
                if list.len() % 2 != 0 {
                    return None;
                }
                out.extend((u32::from(first)..).zip(words(list)));
            }
            12 | 13 => groups(table, format == 12, &mut out)?,
            14 | 15 => check_variants(table, if format == 14 { 5 } else { 6 })?,
            _ => {}
        }
        let mut kept = start;
        for i in start..out.len() {
            if out[i].1 != 0 {
                out[kept] = out[i];
                kept += 1;
            }
        }
        out.truncate(kept);
        seen.push((at, start..kept));
    }
    Some(out)
}

fn words(data: &[u8]) -> impl Iterator<Item = u32> {
    data.as_chunks().0.iter().map(|pair| u32::from(u16::from_be_bytes(*pair)))
}

/// Codes of one or two bytes (format 2).
fn high_bytes(data: &[u8], out: &mut Characters) -> Option<()> {
    let keys: Vec<usize> = words(data.get(..512)?).map(|key| key as usize / 8).collect();
    let data = &data[512..];
    let part = |key: usize| {
        let at = 8 * key;
        let [first, count, delta] = [0, 2, 4].map(|i| u16_at(data, at + i));
        let offset = usize::from(u16_at(data, at + 6)?);
        let from = (at + 8 + offset).checked_sub(2)?;
        let list = data.get(from.min(data.len())..(from + 2 * usize::from(count?)).min(data.len()))?;
        let list: Vec<u32> = words(list).collect();
        Some((u32::from(first?), count?, u32::from(delta?), list))
    };
    let parts = (0..=*keys.iter().max()?).map(part).collect::<Option<Vec<_>>>()?;
    for (byte, key) in (0u32..).zip(keys) {
        let (first, count, delta, list) = &parts[key];
        let glyph = |i: usize| list.get(i).map(|glyph| if *glyph == 0 { 0 } else { (glyph + delta) % 0x1_0000 });
        if key == 0 {
            if let Some(i) = byte.checked_sub(*first).filter(|i| *i < u32::from(*count)) {
                out.push((byte, glyph(i as usize)?));
            }
        } else {
            for i in 0..usize::from(*count) {
                out.push((byte * 256 + first + i as u32, glyph(i)?));
            }
        }
    }
    Some(())
}

/// Ranges of characters (format 4).
fn segments(data: &[u8], out: &mut Characters) -> Option<()> {
    let count = usize::from(u16_at(data, 0)?) / 2;
    let rest = data.get(8..).filter(|rest| rest.len() % 2 == 0)?;
    let list: Vec<u32> = words(rest).collect();
    let part = |from: usize| &list[from.min(list.len())..(from + count).min(list.len())];
    let [ends, starts, deltas, offsets] = [0, count + 1, 2 * count + 1, 3 * count + 1].map(part);
    let glyphs = &list[(4 * count + 1).min(list.len())..];
    // The last range only marks the end.
    let last = starts.len().saturating_sub(1);
    for (i, &start) in starts[..last].iter().enumerate() {
        let end = *ends.get(i)?;
        let (delta, offset) = (*deltas.get(i)?, *offsets.get(i)?);
        for code in start..=end {
            let glyph = if offset == 0 {
                code + delta
            } else {
                let at = i64::from(code) + i64::from(offset / 2) - i64::from(start) + i as i64 - offsets.len() as i64;
                match glyphs.get(usize::try_from(at).ok()?)? {
                    0 => 0,
                    glyph => glyph + delta,
                }
            };
            out.push((code, glyph & 0xffff));
        }
    }
    Some(())
}

/// Ranges of any characters (formats 12 and 13).
fn groups(data: &[u8], is_counting: bool, out: &mut Characters) -> Option<()> {
    let count = u32_at(data, 12)? as usize;
    if data.len() != 16 + count.checked_mul(12)? {
        return None;
    }
    let mut last = 0;
    for group in data[16..].as_chunks::<12>().0 {
        let [mut start, end, mut glyph] = [0, 4, 8].map(|at| u32_at(group, at).unwrap_or(0));
        let end = end.min(0x10_ffff);
        if start > end || start < last {
            continue;
        }
        last = end;
        if glyph == 0 {
            if !is_counting {
                continue;
            }
            (start, glyph) = (start + 1, 1);
        }
        out.extend(
            (start..=end).map(|code| (code, if is_counting { glyph.saturating_add(code - start) } else { glyph })),
        );
    }
    Some(())
}

/// Variants of characters (formats 14 and 15) are not used, only checked.
fn check_variants(data: &[u8], size: usize) -> Option<()> {
    for i in 0..u32_at(data, 6)? as usize {
        let record: [u8; 11] = array(data, 10 + 11 * i)?;
        for (field, size) in [(3, 4), (7, size)] {
            let at = u32_at(&record, field)? as usize;
            if at != 0 {
                let count = u32_at(data, at)? as usize;
                data.get(at + 4..(at + 4).checked_add(count.checked_mul(size)?)?)?;
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        let words: [u16; 13] = [4, 0, 0, 0, 0x42, 0xffff, 0, 0x41, 0xffff, 0xffc4, 1, 0, 0];
        let data: Vec<u8> = words.iter().flat_map(|word| word.to_be_bytes()).collect();
        let mut out = Vec::new();
        segments(&data, &mut out).unwrap();
        assert_eq!(out, [(0x41, 5), (0x42, 6)]);
        let mut data = [0u32, 28, 0, 1].iter().flat_map(|word| word.to_be_bytes()).collect::<Vec<u8>>();
        data.extend([0x20u32, 0x22, 0].iter().flat_map(|word| word.to_be_bytes()));
        let mut out = Vec::new();
        groups(&data, true, &mut out).unwrap();
        assert_eq!(out, [(0x21, 1), (0x22, 2)]);
    }
}
