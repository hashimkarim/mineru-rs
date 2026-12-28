/// `round(x)` / `round(x, 0)`: half to even.
pub fn round0(x: f64) -> f64 {
    x.round_ties_even()
}

/// `round(x, digits)` for floats: correctly rounded from the exact binary
/// value, as CPython does through its shortest-repr machinery.
pub fn round_n(x: f64, digits: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    // Rust formats the exact value with ties to even, which is what
    // CPython's `_Py_dg_dtoa` mode 3 does.
    format!("{x:.digits$}").parse().unwrap_or(x)
}

/// `format(x, "g")`: six digits, without zeros at their end.
pub fn general(x: f64) -> String {
    general_to(x, 6)
}

/// `format(x, ".{digits}g")`.
pub fn general_to(x: f64, digits: usize) -> String {
    if !x.is_finite() {
        return float_repr(x);
    }
    let short = |text: &str| match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => text.to_string(),
    };
    let scientific = format!("{x:.*e}", digits - 1);
    let (mantissa, power) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    let last = digits as i32 - 1;
    if (-4..=last).contains(&power) {
        return short(&format!("{x:.*}", (last - power) as usize));
    }
    let sign = if power < 0 { '-' } else { '+' };
    format!("{}e{sign}{:02}", short(mantissa), power.abs())
}

/// `repr(float)`.
pub fn float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    // As few digits as identify the number; where two such numbers are equally
    // near, Python takes the even one, as rounding to that length does.
    let shortest = format!("{x:e}");
    let digits = shortest.bytes().take_while(|b| *b != b'e').filter(u8::is_ascii_digit).count();
    let sci = format!("{x:.*e}", digits - 1);
    let sci = if sci.parse() == Ok(x) { sci } else { shortest };
    let (mantissa, exponent) = sci.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    if (-4..16).contains(&exponent) {
        let plain = format!("{x:.*}", (digits as i32 - 1 - exponent).max(0) as usize);
        if plain.contains('.') { plain } else { plain + ".0" }
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exponent.abs())
    }
}

/// `sum()` of floats, which compensates rounding errors since Python 3.12.
pub fn pysum(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut sum, mut lost) = (0.0f64, 0.0f64);
    for x in values {
        let t = sum + x;
        lost += if sum.abs() >= x.abs() { (sum - t) + x } else { (x - t) + sum };
        sum = t;
    }
    if lost != 0.0 && lost.is_finite() { sum + lost } else { sum }
}

/// `float(text)`.
pub fn parse_float(text: &str) -> Option<f64> {
    let text = crate::strip(text);
    let bytes = text.as_bytes();
    // Python allows an underscore between two digits.
    let is_digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let is_placed = |i: usize| i > 0 && is_digit(i - 1) && is_digit(i + 1);
    if !(0..bytes.len()).all(|i| bytes[i] != b'_' || is_placed(i)) {
        return None;
    }
    text.replace('_', "").parse().ok()
}

/// `statistics.median` / `numpy.median` of a non-empty slice.
pub fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    if n % 2 == 1 { sorted[n / 2] } else { (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0 }
}

/// `numpy.percentile(values, q)` with the default linear method.
pub fn percentile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let virtual_index = (n - 1) as f64 * (q / 100.0);
    let previous = virtual_index.floor();
    let lo = (previous as usize).min(n - 1);
    let hi = (lo + 1).min(n - 1);
    lerp(sorted[lo], sorted[hi], virtual_index - previous)
}

/// numpy's `_lerp`: interpolates from whichever end is nearer.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    let diff = b - a;
    if t >= 0.5 { b - diff * (1.0 - t) } else { a + diff * t }
}

/// `numpy.sum` over a contiguous float64 array (pairwise summation).
pub fn pairwise_sum(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        // numpy starts from -0.0 so that sums of negative zeros keep the sign
        return a.iter().fold(-0.0, |s, x| s + x) + if n == 0 { 0.0 } else { -0.0 };
    }
    if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - n % 8 {
            for (k, slot) in r.iter_mut().enumerate() {
                *slot += a[i + k];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res += a[i];
            i += 1;
        }
        return res;
    }
    let mut half = n / 2;
    half -= half % 8;
    pairwise_sum(&a[..half]) + pairwise_sum(&a[half..])
}

/// Same algorithm for float32 input accumulated in float32.
pub fn pairwise_sum_f32(a: &[f32]) -> f32 {
    let n = a.len();
    if n < 8 {
        return a.iter().fold(-0.0f32, |s, x| s + x) + if n == 0 { 0.0 } else { -0.0 };
    }
    if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - n % 8 {
            for (k, slot) in r.iter_mut().enumerate() {
                *slot += a[i + k];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res += a[i];
            i += 1;
        }
        return res;
    }
    let mut half = n / 2;
    half -= half % 8;
    pairwise_sum_f32(&a[..half]) + pairwise_sum_f32(&a[half..])
}

/// `numpy.mean` of a contiguous float64 array.
pub fn mean(a: &[f64]) -> f64 {
    pairwise_sum(a) / a.len() as f64
}

/// `numpy.mean` of a contiguous float32 array, in float32.
pub fn mean_f32(a: &[f32]) -> f32 {
    pairwise_sum_f32(a) / a.len() as f32
}

/// `numpy.median` of a float32 array, in float32.
pub fn median_f32(values: &[f32]) -> f32 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f32::total_cmp);
    let n = sorted.len();
    if n % 2 == 1 { sorted[n / 2] } else { (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0 }
}

/// `numpy.std` of a contiguous float64 array.
pub fn std_dev(a: &[f64]) -> f64 {
    let m = mean(a);
    let squares: Vec<f64> = a.iter().map(|x| (x - m) * (x - m)).collect();
    (pairwise_sum(&squares) / a.len() as f64).sqrt()
}

/// `numpy.std` of a contiguous float32 array, in float32.
pub fn std_f32(a: &[f32]) -> f32 {
    let m = mean_f32(a);
    let squares: Vec<f32> = a.iter().map(|x| (x - m) * (x - m)).collect();
    (pairwise_sum_f32(&squares) / a.len() as f32).sqrt()
}

#[inline(always)]
fn fma(a: f32, b: f32, c: f32) -> f32 {
    // the product is exact in f64
    (a as f64 * b as f64 + c as f64) as f32
}

/// Coefficients of numpy's `npy_simd_data.h`, highest power first.
#[allow(clippy::excessive_precision)]
mod poly {
    pub const EXP_P: [f32; 6] = [
        5.082762527590693718096e-04,
        6.757896990527504603057e-03,
        5.114512081637298353406e-02,
        2.473615434895520810817e-01,
        7.257664613233124478488e-01,
        9.999999999980870924916e-01,
    ];
    pub const EXP_Q: [f32; 3] = [2.159509375685829852307e-02, -2.742335390411667452936e-01, 1.0];
    pub const LN2_HIGH: f32 = -6.93145752e-1;
    pub const LN2_LOW: f32 = -1.42860677e-6;
    pub const LOG_P: [f32; 6] = [
        2.589979117907922693523e-02,
        3.808837741388407920751e-01,
        1.480000633576506585156e+00,
        2.112677543073053063722e+00,
        9.999999999999998702752e-01,
        0.0,
    ];
    pub const LOG_Q: [f32; 6] = [
        5.875095403124574342950e-03,
        1.546476374983906719538e-01,
        9.864942958519418960339e-01,
        2.453006071784736363091e+00,
        2.612677543073109236779e+00,
        1.0,
    ];
}

#[inline(always)]
fn horner(coefficients: &[f32], x: f32) -> f32 {
    coefficients[1..].iter().fold(coefficients[0], |acc, &c| fma(acc, x, c))
}

/// `numpy.exp` for float32 (its AVX2 kernel, which is not libm's `expf`).
pub fn exp_f32(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x >= 88.722_84 {
        return f32::INFINITY;
    }
    if x <= -103.972_08 {
        return 0.0;
    }
    const MAGIC: f32 = 12_582_912.0;
    let quadrant = (x * std::f32::consts::LOG2_E + MAGIC) - MAGIC;
    let r = fma(quadrant, poly::LN2_LOW, fma(quadrant, poly::LN2_HIGH, x));
    let value = horner(&poly::EXP_P, r) / horner(&poly::EXP_Q, r);
    // scale by a power of two, through f64 so that subnormal results round once
    (value as f64 * f64::from_bits(((1023 + quadrant as i64) as u64) << 52)) as f32
}

/// `numpy.log` for float32 (its AVX2 kernel).
pub fn log_f32(x: f32) -> f32 {
    if x.is_nan() || x < 0.0 {
        return f32::NAN;
    }
    if x == 0.0 {
        return f32::NEG_INFINITY;
    }
    if x.is_infinite() {
        return x;
    }
    let (normal, bias) = if x < f32::MIN_POSITIVE { (x * 8_388_608.0, 23) } else { (x, 0) };
    let bits = normal.to_bits();
    // mantissa in [1/2, 1), doubled when at most sqrt(1/2)
    let mut exponent = ((bits >> 23) as i32 - 126 - bias) as f32;
    let mut m = f32::from_bits(bits & 0x007F_FFFF | 0x3F00_0000);
    if m <= std::f32::consts::FRAC_1_SQRT_2 {
        m += m;
        exponent -= 1.0;
    }
    let y = m - 1.0;
    fma(exponent, std::f32::consts::LN_2, horner(&poly::LOG_P, y) / horner(&poly::LOG_Q, y))
}

/// `numpy.logaddexp` for float32.
pub fn logaddexp_f32(x: f32, y: f32) -> f32 {
    if x == y {
        return x + std::f32::consts::LN_2;
    }
    let d = x - y;
    if d > 0.0 {
        x + (-d).exp().ln_1p()
    } else if d <= 0.0 {
        y + d.exp().ln_1p()
    } else {
        d
    }
}

/// `np.searchsorted(edges, x, side="right")`.
pub fn searchsorted_right(edges: &[f32], x: f32) -> usize {
    edges.partition_point(|&e| e <= x)
}

/// `math.hypot(x, y)`, which CPython computes with a corrected square root.
pub fn hypot(x: f64, y: f64) -> f64 {
    let (x, y) = (x.abs(), y.abs());
    if x.is_infinite() || y.is_infinite() {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let max = x.max(y);
    if max == 0.0 {
        return 0.0;
    }
    if max < f64::MIN_POSITIVE {
        return f64::MIN_POSITIVE * hypot(x / f64::MIN_POSITIVE, y / f64::MIN_POSITIVE);
    }
    // 2^-e with max = m * 2^e and 0.5 <= m < 1, in two steps if it overflows.
    let exponent = (max.to_bits() >> 52) as i32 - 1022;
    if exponent < -1021 {
        return hypot(x * 2f64.powi(64), y * 2f64.powi(64)) * 2f64.powi(-64);
    }
    let scale = f64::from_bits(((1023 - exponent.min(1022)) as u64) << 52);
    if exponent > 1022 {
        return hypot(x * 0.25, y * 0.25) * 4.0;
    }
    let (mut sum, mut low1, mut low2) = (1.0f64, 0.0f64, 0.0f64);
    let mut add = |a: f64, b: f64| {
        let high = a * b;
        low1 += a.mul_add(b, -high);
        let total = sum + high;
        low2 += (sum - total) + high;
        sum = total;
        sum - 1.0 + (low1 + low2)
    };
    add(x * scale, x * scale);
    let h = add(y * scale, y * scale).sqrt();
    let rest = add(-h, h);
    (h + rest / (2.0 * h)) / scale
}

/// Python's `statistics.mean`: the exact mean, rounded once.
pub fn exact_mean(values: &[f64]) -> f64 {
    let count = values.len() as f64;
    let mean = fsum(values.iter().copied()) / count;
    let product = mean * count;
    let rest = mean.mul_add(count, -product);
    mean + fsum(values.iter().copied().chain([-product, -rest])) / count
}

/// `math.fsum` of finite values.
pub fn fsum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for mut x in values {
        let mut kept = 0;
        for i in 0..partials.len() {
            let mut y = partials[i];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[kept] = lo;
                kept += 1;
            }
            x = hi;
        }
        partials.truncate(kept);
        partials.push(x);
    }
    let Some(mut hi) = partials.pop() else { return 0.0 };
    let mut lo = 0.0;
    while let Some(y) = partials.pop() {
        let x = hi;
        hi = x + y;
        lo = y - (hi - x);
        if lo != 0.0 {
            break;
        }
    }
    // Rounds half to even over the remaining parts.
    if let Some(next) = partials.last()
        && ((lo < 0.0 && *next < 0.0) || (lo > 0.0 && *next > 0.0))
    {
        let y = lo * 2.0;
        let x = hi + y;
        if y == x - hi {
            hi = x;
        }
    }
    hi
}

/// `int(text)` for digits of any script; `None` if it is something else or
/// too large.
pub fn parse_int(text: &str) -> Option<i64> {
    let digits: String = crate::strip(text)
        .chars()
        .map(crate::digit_value)
        .collect::<Option<Vec<u32>>>()?
        .into_iter()
        .filter_map(|d| char::from_digit(d, 10))
        .collect();
    digits.parse().ok()
}

/// `sum` of floats, which makes up for rounding (Neumaier) since Python 3.12.
pub fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut sum, mut lost) = (0.0f64, 0.0f64);
    for x in values {
        let next = sum + x;
        lost += if sum.abs() >= x.abs() { (sum - next) + x } else { (x - next) + sum };
        sum = next;
    }
    if lost != 0.0 && lost.is_finite() { sum + lost } else { sum }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_numbers() {
        let known = [
            (0.0, "0"),
            (-0.0, "-0"),
            (1.5, "1.5"),
            (100_000.0, "100000"),
            (999_999.5, "1e+06"),
            (1_234_567.0, "1.23457e+06"),
            (0.0001, "0.0001"),
            (0.00001234, "1.234e-05"),
            (0.1 + 0.2, "0.3"),
            (f64::INFINITY, "inf"),
            (1e300, "1e+300"),
        ];
        for (x, text) in known {
            assert_eq!(general(x), text);
        }
    }

    #[test]
    fn repr_matches_cpython() {
        for (x, s) in [
            (1.0, "1.0"),
            (0.1, "0.1"),
            (1e16, "1e+16"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (1e-5, "1e-05"),
            (0.0001, "0.0001"),
            (1234567890123456.0, "1234567890123456.0"),
            (-2.5e-7, "-2.5e-07"),
        ] {
            assert_eq!(float_repr(x), s);
        }
    }

    #[test]
    fn rounding_matches_cpython() {
        assert_eq!(round_n(2.675, 2), 2.67);
        assert_eq!(round_n(0.125, 2), 0.12);
        assert_eq!(round_n(0.375, 2), 0.38);
        assert_eq!(round0(2.5), 2.0);
        assert_eq!(round0(-0.5), -0.0);
    }
}
