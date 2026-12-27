//! CPython's hashes. Sets iterate in the order of their hash table, so the
//! order of results can depend on them. Strings hash as with `PYTHONHASHSEED=0`.

const BITS: u32 = 61;
const MODULUS: u64 = (1 << BITS) - 1;

pub const NONE: i64 = 0xFCA86420;

pub fn int(x: i64) -> i64 {
    let r = (x.unsigned_abs() % MODULUS) as i64;
    let r = if x < 0 { -r } else { r };
    if r == -1 { -2 } else { r }
}

pub fn big(digits: &[u32], negative: bool) -> i64 {
    let mut x = 0u64;
    for d in digits.iter().rev() {
        x = ((x as u128 * (1u128 << 32) + *d as u128) % MODULUS as u128) as u64;
    }
    let r = if negative { -(x as i64) } else { x as i64 };
    if r == -1 { -2 } else { r }
}

pub fn float(v: f64) -> i64 {
    if !v.is_finite() {
        return if v.is_nan() {
            0
        } else if v > 0.0 {
            314159
        } else {
            -314159
        };
    }
    let (mut m, mut e) = frexp(v.abs());
    let mut x = 0u64;
    while m != 0.0 {
        x = ((x << 28) & MODULUS) | (x >> (BITS - 28));
        m *= 268435456.0;
        e -= 28;
        let y = m as u64;
        m -= y as f64;
        x += y;
        if x >= MODULUS {
            x -= MODULUS;
        }
    }
    let e = if e >= 0 { e as u32 % BITS } else { BITS - 1 - ((-1 - e) as u32 % BITS) };
    x = ((x << e) & MODULUS) | (x >> (BITS - e));
    let r = if v < 0.0 { -(x as i64) } else { x as i64 };
    if r == -1 { -2 } else { r }
}

/// `math.frexp`
pub fn frexp(x: f64) -> (f64, i32) {
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    let bits = x.to_bits();
    let raw = (bits >> 52 & 0x7ff) as i32;
    if raw == 0 {
        let (m, e) = frexp(x * 18014398509481984.0);
        return (m, e - 54);
    }
    (f64::from_bits(bits & !(0x7ff << 52) | 1022 << 52), raw - 1022)
}

pub fn tuple(hashes: impl ExactSizeIterator<Item = i64>) -> i64 {
    const P1: u64 = 11400714785074694791;
    const P2: u64 = 14029467366897019727;
    const P5: u64 = 2870177450012600261;
    let len = hashes.len() as u64;
    let mut acc = P5;
    for lane in hashes {
        acc = acc.wrapping_add((lane as u64).wrapping_mul(P2));
        acc = acc.rotate_left(31).wrapping_mul(P1);
    }
    acc = acc.wrapping_add(len ^ (P5 ^ 3527539));
    if acc == u64::MAX { 1546275796 } else { acc as i64 }
}

pub fn frozenset(hashes: impl ExactSizeIterator<Item = i64>, mask: usize, fill: usize) -> i64 {
    let shuffle = |h: u64| ((h ^ 89869747) ^ (h << 16)).wrapping_mul(3644798167);
    let used = hashes.len();
    let mut hash = hashes.fold(0u64, |acc, h| acc ^ shuffle(h as u64));
    if (mask + 1 - fill) & 1 == 1 {
        hash ^= shuffle(0);
    }
    if (fill - used) & 1 == 1 {
        hash ^= shuffle(-1i64 as u64);
    }
    hash ^= (used as u64 + 1).wrapping_mul(1927868237);
    hash ^= (hash >> 11) ^ (hash >> 25);
    hash = hash.wrapping_mul(69069).wrapping_add(907133923);
    if hash == u64::MAX { 590923713 } else { hash as i64 }
}

/// SipHash-1-3 with the all-zero key that `PYTHONHASHSEED=0` gives.
pub fn bytes(data: &[u8]) -> i64 {
    if data.is_empty() {
        return 0;
    }
    let mut v = [0x736f6d6570736575u64, 0x646f72616e646f6d, 0x6c7967656e657261, 0x7465646279746573];
    let round = |v: &mut [u64; 4]| {
        v[0] = v[0].wrapping_add(v[1]);
        v[2] = v[2].wrapping_add(v[3]);
        v[1] = v[1].rotate_left(13) ^ v[0];
        v[3] = v[3].rotate_left(16) ^ v[2];
        v[0] = v[0].rotate_left(32);
        v[2] = v[2].wrapping_add(v[1]);
        v[0] = v[0].wrapping_add(v[3]);
        v[1] = v[1].rotate_left(17) ^ v[2];
        v[3] = v[3].rotate_left(21) ^ v[0];
        v[2] = v[2].rotate_left(32);
    };
    let (chunks, rest) = data.as_chunks::<8>();
    for chunk in chunks {
        let m = u64::from_le_bytes(*chunk);
        v[3] ^= m;
        round(&mut v);
        v[0] ^= m;
    }
    let mut last = [0u8; 8];
    last[..rest.len()].copy_from_slice(rest);
    last[7] = data.len() as u8;
    let m = u64::from_le_bytes(last);
    v[3] ^= m;
    round(&mut v);
    v[0] ^= m;
    v[2] ^= 0xff;
    for _ in 0..3 {
        round(&mut v);
    }
    let h = (v[0] ^ v[1] ^ v[2] ^ v[3]) as i64;
    if h == -1 { -2 } else { h }
}

/// A string hashes as its array of code units, whose width is that of its
/// widest character.
pub fn text(s: &str, ascii: bool) -> i64 {
    if ascii {
        return bytes(s.as_bytes());
    }
    let widest = s.chars().map(crate::text::code).max().unwrap_or(0);
    let mut units = Vec::with_capacity(s.len() * 2);
    for c in s.chars().map(crate::text::code) {
        match widest {
            0..=0xff => units.push(c as u8),
            0x100..=0xffff => units.extend((c as u16).to_le_bytes()),
            _ => units.extend(c.to_le_bytes()),
        }
    }
    bytes(&units)
}
