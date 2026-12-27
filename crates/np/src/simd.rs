//! Functions that NumPy computes with its own code for vectors.
#![allow(clippy::excessive_precision)]

/// `exp` in single precision, after NumPy's kernel for AVX2 with FMA.
pub fn exp(v: f32) -> f32 {
    if v.is_nan() {
        return v;
    }
    if v >= 88.722_84 {
        return f32::INFINITY;
    }
    if v <= -103.972_084 {
        return 0.0;
    }
    const MAGIC: f32 = 12_582_912.0;
    let q = v * std::f32::consts::LOG2_E;
    let q = (q + MAGIC) - MAGIC;
    let x = q.mul_add(-6.931_457_5e-1, v);
    let x = q.mul_add(-1.428_606_77e-6, x);
    let mut num = 5.082_762_527_590_693_718_096e-4_f32;
    for c in [
        6.757_896_990_527_504_603_057e-3,
        5.114_512_081_637_298_353_406e-2,
        2.473_615_434_895_520_810_817e-1,
        7.257_664_613_233_124_478_488e-1,
        1.0,
    ] {
        num = num.mul_add(x, c);
    }
    let den = 2.159_509_375_685_829_852_307e-2_f32.mul_add(x, -2.742_335_390_411_667_452_936e-1).mul_add(x, 1.0);
    // Scales in two steps, so that small results are rounded once.
    let (p, q) = (num / den, q as i32);
    let half = |e: i32| f32::from_bits(((e + 127) as u32) << 23);
    if q < -125 {
        p * half(q + 100) * half(-100)
    } else if q > 127 {
        p * half(127) * half(q - 127)
    } else {
        p * half(q)
    }
}

/// `log` in single precision.
pub fn log(v: f32) -> f32 {
    if v.is_nan() || v < 0.0 {
        return f32::NAN;
    }
    if v == 0.0 {
        return f32::NEG_INFINITY;
    }
    if v == f32::INFINITY {
        return v;
    }
    let (w, shift) = if v < f32::MIN_POSITIVE { (v * f32::from_bits(0x7180_0000), 100.0) } else { (v, 0.0) };
    let mut e = ((w.to_bits() >> 23) as i32 - 0x7e) as f32 - shift;
    let mut x = f32::from_bits(w.to_bits() & 0x7f_ffff | 126 << 23);
    if x <= std::f32::consts::FRAC_1_SQRT_2 {
        x += x;
        e -= 1.0;
    }
    x -= 1.0;
    let fold = |c: [f32; 6]| c[1..].iter().fold(c[0], |s, c| s.mul_add(x, *c));
    let num = fold([
        2.589_979_117_907_922_693_523e-2,
        3.808_837_741_388_407_920_751e-1,
        1.480_000_633_576_506_585_156,
        2.112_677_543_073_053_063_722,
        9.999_999_999_999_998_702_752e-1,
        0.0,
    ]);
    let den = fold([
        5.875_095_403_124_574_342_95e-3,
        1.546_476_374_983_906_719_538e-1,
        9.864_942_958_519_418_960_339e-1,
        2.453_006_071_784_736_363_091,
        2.612_677_543_073_109_236_779,
        1.0,
    ]);
    e.mul_add(std::f32::consts::LN_2, num / den)
}

/// `sin` (`turn` is 0) or `cos` (`turn` is 1) in single precision.
fn wave(v: f32, turn: i32) -> f32 {
    let limit = if turn == 1 { 71_476.062_5 } else { 117_435.992 };
    if v.is_nan() {
        return f32::NAN;
    }
    if v.abs() > limit {
        return if turn == 1 { v.cos() } else { v.sin() };
    }
    let hex = f32::from_bits;
    const MAGIC: f32 = 12_582_912.0;
    let q = (v * hex(0x3f22_f983) + MAGIC) - MAGIC;
    // Pi / 2 in three parts, negated.
    let x = q.mul_add(hex(0xbfc9_0fd8), v);
    let x = q.mul_add(hex(0xb4a8_885a), x);
    let x = q.mul_add(hex(0xa7c2_34c4), x);
    let y = x * x;
    let k = q as i32 + turn;
    let r = if k & 1 == 0 {
        let r = hex(0x363e_9dde).mul_add(y, hex(0xb950_35dd)).mul_add(y, hex(0x3c08_88cd)).mul_add(y, hex(0xbe2a_aaab));
        r.mul_add(y, 0.0).mul_add(x, x)
    } else {
        hex(0x37cc_730b).mul_add(y, hex(0xbab6_036e)).mul_add(y, hex(0x3d2a_aa9e)).mul_add(y, -0.5).mul_add(y, 1.0)
    };
    if k & 2 == 2 { 0.0 - r } else { r }
}

pub fn sin(v: f32) -> f32 {
    wave(v, 0)
}

pub fn cos(v: f32) -> f32 {
    wave(v, 1)
}
