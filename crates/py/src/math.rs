//! `math`

use crate::*;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

fn arg(args: &Args, i: usize) -> R<f64> {
    match args.pos.get(i) {
        Some(v) => builtins::to_f64(v),
        None => raise(T::TypeError, format!("expected at least {} arguments, got {}", i + 1, args.pos.len())),
    }
}

fn num(a: impl Opnd) -> R<f64> {
    match a.num() {
        Num::F(f) => Ok(f),
        Num::I(i) => Ok(i as f64),
        _ => builtins::to_f64(&a.val()),
    }
}

fn domain<V>() -> R<V> {
    raise(T::ValueError, "math domain error")
}

pub fn isfinite_of(a: impl Opnd) -> R<bool> {
    num(a).map(f64::is_finite)
}
pub fn isnan_of(a: impl Opnd) -> R<bool> {
    num(a).map(f64::is_nan)
}
pub fn isinf_of(a: impl Opnd) -> R<bool> {
    num(a).map(f64::is_infinite)
}
pub fn sqrt_of(a: impl Opnd) -> R<f64> {
    let x = num(a)?;
    if x < 0.0 { domain() } else { Ok(x.sqrt()) }
}
pub fn cos_of(a: impl Opnd) -> R<f64> {
    let x = num(a)?;
    if x.is_infinite() { domain() } else { Ok(x.cos()) }
}
pub fn sin_of(a: impl Opnd) -> R<f64> {
    let x = num(a)?;
    if x.is_infinite() { domain() } else { Ok(x.sin()) }
}

fn whole(a: impl Opnd, name: Sym, f: fn(f64) -> f64) -> R {
    match a.num() {
        Num::F(x) => builtins::float_to_int(f(x)),
        Num::I(i) => Ok(Val::Int(i)),
        _ => match a.val() {
            v @ (Val::Bool(_) | Val::Big(_)) => builtins::to_int(&v),
            v @ (Val::Obj(_) | Val::Native(_)) if has_attr(&v, name)? => call_method(&v, name, Args::default()),
            v => builtins::float_to_int(f(builtins::to_f64(&v)?)),
        },
    }
}

pub fn ceil_of(a: impl Opnd) -> R {
    whole(a, S::__ceil__, f64::ceil)
}
pub fn floor_of(a: impl Opnd) -> R {
    whole(a, S::__floor__, f64::floor)
}
pub fn hypot_of(a: impl Opnd, b: impl Opnd) -> R<f64> {
    Ok(norm(&mut [num(a)?, num(b)?]))
}

macro_rules! plain {
    ($($name:ident $of:ident $wrap:expr;)*) => { $(pub fn $name(args: Args) -> R { match args.pos.first() { Some(v) => $of(v).map($wrap), None => arg(&args, 0).map(Val::Float) } })* };
}
plain! {
    isfinite isfinite_of Val::Bool; isnan isnan_of Val::Bool; isinf isinf_of Val::Bool;
    sqrt sqrt_of Val::Float; cos cos_of Val::Float; sin sin_of Val::Float;
    ceil ceil_of |v| v; floor floor_of |v| v;
}

macro_rules! direct {
    ($($name:ident $f:expr;)*) => { $(pub fn $name(args: Args) -> R { let f: fn(f64) -> f64 = $f; let x = arg(&args, 0)?; let r = f(x); if r.is_nan() && !x.is_nan() { return domain(); } Ok(Val::Float(r)) })* };
}
direct! {
    tan f64::tan; atan f64::atan; asin f64::asin; acos f64::acos; fabs f64::abs; tanh f64::tanh; sinh f64::sinh; cosh f64::cosh;
    degrees |x| x * (180.0 / std::f64::consts::PI); radians |x| x * (std::f64::consts::PI / 180.0);
}

pub fn exp(args: Args) -> R {
    let x = arg(&args, 0)?;
    let r = x.exp();
    if r.is_infinite() && x.is_finite() { raise(T::OverflowError, "math range error") } else { Ok(Val::Float(r)) }
}

fn log_of(v: &Val, f: fn(f64) -> f64, per_bit: f64) -> R<f64> {
    if let Val::Big(b) = v {
        if !b.is_positive() {
            return domain();
        }
        if b.to_f64().is_none_or(f64::is_infinite) {
            let shift = b.bits() - 64;
            return Ok(f((&**b >> shift).to_f64().unwrap_or(1.0)) + shift as f64 * per_bit);
        }
    }
    let x = builtins::to_f64(v)?;
    if x <= 0.0 { domain() } else { Ok(f(x)) }
}

pub fn log(args: Args) -> R {
    let a = log_of(&args.pos[0], f64::ln, std::f64::consts::LN_2)?;
    match args.pos.get(1) {
        Some(b) => {
            let b = log_of(b, f64::ln, std::f64::consts::LN_2)?;
            if b == 0.0 { raise(T::ZeroDivisionError, "float division by zero") } else { Ok(Val::Float(a / b)) }
        }
        None => Ok(Val::Float(a)),
    }
}
pub fn log2(args: Args) -> R {
    log_of(&args.pos[0], f64::log2, 1.0).map(Val::Float)
}
pub fn log10(args: Args) -> R {
    log_of(&args.pos[0], f64::log10, std::f64::consts::LOG10_2).map(Val::Float)
}
pub fn log1p(args: Args) -> R {
    arg(&args, 0).map(|x| Val::Float(x.ln_1p()))
}

pub fn atan2(args: Args) -> R {
    Ok(Val::Float(arg(&args, 0)?.atan2(arg(&args, 1)?)))
}
pub fn copysign(args: Args) -> R {
    Ok(Val::Float(arg(&args, 0)?.copysign(arg(&args, 1)?)))
}
pub fn fmod(args: Args) -> R {
    let (x, y) = (arg(&args, 0)?, arg(&args, 1)?);
    if (y == 0.0 && !x.is_nan()) || (x.is_infinite() && !y.is_nan()) { domain() } else { Ok(Val::Float(x % y)) }
}
pub fn pow(args: Args) -> R {
    let (x, y) = (arg(&args, 0)?, arg(&args, 1)?);
    let r = x.powf(y);
    if r.is_nan() && !x.is_nan() && !y.is_nan() || x == 0.0 && y < 0.0 {
        return domain();
    }
    if r.is_infinite() && x.is_finite() && y.is_finite() {
        raise(T::OverflowError, "math range error")
    } else {
        Ok(Val::Float(r))
    }
}
pub fn trunc(args: Args) -> R {
    whole(&args.pos[0], S::__trunc__, f64::trunc)
}
pub fn modf(args: Args) -> R {
    let x = arg(&args, 0)?;
    let part = if x.is_infinite() { 0f64.copysign(x) } else { (x - x.trunc()).copysign(x) };
    Ok(Val::tuple([Val::Float(part), Val::Float(x.trunc())]))
}
pub fn frexp(args: Args) -> R {
    let (m, e) = hash::frexp(arg(&args, 0)?);
    Ok(Val::tuple([Val::Float(m), e.into()]))
}
pub fn ldexp(args: Args) -> R {
    let (mut x, mut e) = (arg(&args, 0)?, index_of(&args.pos[1])?.clamp(-5000, 5000) as i32);
    while e > 1000 {
        x *= 2f64.powi(1000);
        e -= 1000;
    }
    while e < -1000 {
        x *= 2f64.powi(-1000);
        e += 1000;
    }
    Ok(Val::Float(x * 2f64.powi(e)))
}
pub fn remainder(args: Args) -> R {
    let (x, y) = (arg(&args, 0)?, arg(&args, 1)?);
    if x.is_infinite() || y == 0.0 {
        return domain();
    }
    if y.is_infinite() || x.is_nan() || y.is_nan() {
        return Ok(Val::Float(if y.is_infinite() { x } else { x + y }));
    }
    let (ax, ay) = (x.abs(), y.abs());
    let m = ax % ay;
    let c = ay - m;
    let r = if m < c {
        m
    } else if m > c {
        -c
    } else {
        m - 2.0 * ((0.5 * (ax - m)) % ay)
    };
    Ok(Val::Float(1f64.copysign(x) * r))
}
pub fn nextafter(args: Args) -> R {
    let (x, y) = (arg(&args, 0)?, arg(&args, 1)?);
    let steps = args.kw.first().map_or(Ok(1), |(_, v)| index_of(v))?;
    let mut x = x;
    for _ in 0..steps {
        if x.is_nan() || y.is_nan() {
            return Ok(Val::Float(f64::NAN));
        }
        if x == y {
            return Ok(Val::Float(y));
        }
        x = if y > x { x.next_up() } else { x.next_down() };
    }
    Ok(Val::Float(x))
}
pub fn ulp(args: Args) -> R {
    let x = arg(&args, 0)?.abs();
    Ok(Val::Float(if x.is_finite() { if x == f64::MAX { x - x.next_down() } else { x.next_up() - x } } else { x }))
}

/// `a * b` as a sum of two floats without error.
fn two_mul(x: f64, y: f64) -> (f64, f64) {
    let z = x * y;
    (z, x.mul_add(y, -z))
}

/// The length of a vector as CPython computes it since 3.10: scaled, summed
/// with the lost parts and corrected once.
pub fn norm(v: &mut [f64]) -> f64 {
    let (mut max, mut nan) = (0f64, false);
    for x in v.iter_mut() {
        *x = x.abs();
        nan |= x.is_nan();
        if *x > max {
            max = *x;
        }
    }
    norm_of(v, max, nan)
}

fn norm_of(v: &mut [f64], max: f64, nan: bool) -> f64 {
    if max.is_infinite() {
        return max;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 || v.len() <= 1 {
        return max;
    }
    let (_, e) = hash::frexp(max);
    if e < -1023 {
        v.iter_mut().for_each(|x| *x /= f64::MIN_POSITIVE);
        return f64::MIN_POSITIVE * norm_of(v, max / f64::MIN_POSITIVE, nan);
    }
    let scale = if e > 1022 { 2f64.powi(-1000) * 2f64.powi(1000 - e) } else { 2f64.powi(-e) };
    let (mut sum, mut lost1, mut lost2) = (1f64, 0f64, 0f64);
    let mut take = |hi: f64, lo: f64| {
        let s = sum + hi;
        let rest = hi - (s - sum);
        sum = s;
        lost1 += lo;
        lost2 += rest;
        sum - 1.0 + (lost1 + lost2)
    };
    let mut total = 0.0;
    for x in v.iter() {
        let x = x * scale;
        let (hi, lo) = two_mul(x, x);
        total = take(hi, lo);
    }
    let mut h = total.sqrt();
    let (hi, lo) = two_mul(-h, h);
    let x = take(hi, lo);
    h += x / (2.0 * h);
    h / scale
}

pub fn hypot(args: Args) -> R {
    let mut v = args.pos.iter().map(builtins::to_f64).collect::<R<Vec<_>>>()?;
    Ok(Val::Float(norm(&mut v)))
}
pub fn dist(args: Args) -> R {
    let (p, q) = (to_vec(&args.pos[0])?, to_vec(&args.pos[1])?);
    if p.len() != q.len() {
        return raise(T::ValueError, "both points must have the same number of dimensions");
    }
    let mut v =
        p.iter().zip(&q).map(|(a, b)| Ok(builtins::to_f64(a)? - builtins::to_f64(b)?)).collect::<R<Vec<_>>>()?;
    Ok(Val::Float(norm(&mut v)))
}

/// The exactly rounded sum of floats.
pub fn exact_sum(items: impl Iterator<Item = f64>) -> R<f64> {
    let mut parts: Vec<f64> = vec![];
    let mut special = 0f64;
    let mut odd = false;
    for x0 in items {
        if !x0.is_finite() {
            if special.is_infinite() && x0.is_infinite() && special != x0 {
                return raise(T::ValueError, "-inf + inf in fsum");
            }
            special += x0;
            odd = true;
            continue;
        }
        let (mut x, mut n) = (x0, 0);
        for j in 0..parts.len() {
            let mut y = parts[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                parts[n] = lo;
                n += 1;
            }
            x = hi;
        }
        parts.truncate(n);
        if x != 0.0 {
            if !x.is_finite() {
                return raise(T::OverflowError, "intermediate overflow in fsum");
            }
            parts.push(x);
        }
    }
    if odd {
        return Ok(special);
    }
    let Some(mut hi) = parts.pop() else { return Ok(0.0) };
    let mut lo = 0.0;
    while let Some(y) = parts.pop() {
        let x = hi;
        hi = x + y;
        lo = y - (hi - x);
        if lo != 0.0 {
            break;
        }
    }
    if let Some(next) = parts.last()
        && (lo < 0.0 && *next < 0.0 || lo > 0.0 && *next > 0.0)
    {
        let y = lo * 2.0;
        let x = hi + y;
        if y == x - hi {
            hi = x;
        }
    }
    Ok(hi)
}

pub fn fsum(args: Args) -> R {
    let v = to_vec(&args.pos[0])?.iter().map(builtins::to_f64).collect::<R<Vec<_>>>()?;
    exact_sum(v.into_iter()).map(Val::Float)
}
pub fn prod(args: Args) -> R {
    let [items, start] = args.bind("prod", ["iterable", "start"], 1)?;
    let mut acc = if matches!(start, Val::Unbound) { Val::Int(1) } else { start };
    let mut it = iter(&items)?;
    while let Some(v) = it.next()? {
        acc = mul(&acc, &v)?;
    }
    Ok(acc)
}
pub fn isclose(args: Args) -> R {
    let [a, b, rel, abs] = args.bind("isclose", ["a", "b", "rel_tol", "abs_tol"], 2)?;
    let or = |v: &Val, d: f64| if matches!(v, Val::Unbound) { Ok(d) } else { builtins::to_f64(v) };
    let (a, b, rel, abs) = (builtins::to_f64(&a)?, builtins::to_f64(&b)?, or(&rel, 1e-9)?, or(&abs, 0.0)?);
    if rel < 0.0 || abs < 0.0 {
        return raise(T::ValueError, "tolerances must be non-negative");
    }
    if a == b {
        return Ok(Val::Bool(true));
    }
    if a.is_infinite() || b.is_infinite() {
        return Ok(Val::Bool(false));
    }
    let diff = (b - a).abs();
    Ok(Val::Bool(diff <= (rel * b).abs() || diff <= (rel * a).abs() || diff <= abs))
}

fn whole_big(v: &Val) -> R<BigInt> {
    match v {
        Val::Big(b) => Ok((**b).clone()),
        v => index_of(v).map(Into::into),
    }
}
pub fn gcd(args: Args) -> R {
    let mut a = BigInt::from(0);
    for v in &args.pos {
        let mut b = whole_big(v)?.abs();
        while b != BigInt::from(0) {
            (a, b) = (b.clone(), a % b);
        }
    }
    Ok(big(a.abs()))
}
pub fn lcm(args: Args) -> R {
    let mut a = BigInt::from(1);
    for v in &args.pos {
        let b = whole_big(v)?.abs();
        let g = match gcd(Args::from([big(a.clone()), big(b.clone())]))? {
            Val::Int(0) => return Ok(Val::Int(0)),
            g => whole_big(&g)?,
        };
        a = a / g * b;
    }
    Ok(big(a))
}
pub fn isqrt(args: Args) -> R {
    let n = whole_big(&args.pos[0])?;
    if n.is_negative() { raise(T::ValueError, "isqrt() argument must be nonnegative") } else { Ok(big(n.sqrt())) }
}
pub fn factorial(args: Args) -> R {
    let n = index_of(&args.pos[0])?;
    if n < 0 {
        return raise(T::ValueError, "factorial() not defined for negative values");
    }
    Ok(big((1..=n).fold(BigInt::from(1), |a, i| a * i)))
}
pub fn comb(args: Args) -> R {
    let (n, k) = (index_of(&args.pos[0])?, index_of(&args.pos[1])?);
    if k > n {
        return Ok(Val::Int(0));
    }
    Ok(big((0..k).fold(BigInt::from(1), |a, i| a * (n - i) / (i + 1))))
}

native_module!("math"; isfinite, isnan, isinf, sqrt, cos, sin, ceil, floor, tan, atan, asin, acos, fabs, tanh, sinh, cosh, degrees, radians, exp, log, log2, log10, log1p, atan2, copysign, fmod, pow, trunc, modf, frexp, ldexp, remainder, nextafter, ulp, hypot, dist, fsum, prod, isclose, gcd, lcm, isqrt, factorial, comb;
    pi = Val::Float(std::f64::consts::PI), e = Val::Float(std::f64::consts::E), tau = Val::Float(std::f64::consts::TAU), inf = Val::Float(f64::INFINITY), nan = Val::Float(f64::NAN));

pub mod statistics {
    use crate::*;
    use num_bigint::BigInt;

    fn data(args: Args) -> R<Vec<Val>> {
        to_vec(&args.pos[0])
    }

    fn empty<V>(what: &str) -> R<V> {
        raise(T::StatisticsError, what)
    }

    fn sorted(args: Args) -> R<Vec<Val>> {
        let mut v = data(args)?;
        builtins::sort(&mut v, None, false)?;
        if v.is_empty() { empty("no median for empty data") } else { Ok(v) }
    }

    pub fn median(args: Args) -> R {
        let v = sorted(args)?;
        let n = v.len();
        if n % 2 == 1 { Ok(v[n / 2].clone()) } else { div(&add(&v[n / 2 - 1], &v[n / 2])?, 2) }
    }
    pub fn median_low(args: Args) -> R {
        let v = sorted(args)?;
        Ok(v[(v.len() - 1) / 2].clone())
    }
    pub fn median_high(args: Args) -> R {
        let v = sorted(args)?;
        Ok(v[v.len() / 2].clone())
    }

    pub fn fmean(args: Args) -> R {
        let [items, weights] = args.bind("fmean", ["data", "weights"], 1)?;
        let v = to_vec(&items)?.iter().map(builtins::to_f64).collect::<R<Vec<_>>>()?;
        if matches!(weights, Val::Unbound | Val::None) {
            if v.is_empty() {
                return empty("fmean requires at least one data point");
            }
            return Ok(Val::Float(super::exact_sum(v.iter().copied())? / v.len() as f64));
        }
        let w = to_vec(&weights)?.iter().map(builtins::to_f64).collect::<R<Vec<_>>>()?;
        if v.len() != w.len() {
            return empty("data and weights must be the same length");
        }
        let top = Val::list(v.iter().zip(&w).map(|(a, b)| Val::Float(a * b)).collect());
        let (num, den) = (super::fsum(Args::from([top]))?, super::exact_sum(w.into_iter())?);
        if den == 0.0 { empty("sum of weights must be non-zero") } else { div(&num, den) }
    }

    /// The exact sum as a fraction.
    fn fraction(v: &[Val]) -> R<(BigInt, BigInt)> {
        let (mut n, mut d) = (BigInt::from(0), BigInt::from(1));
        for x in v {
            let pair = match x {
                Val::Float(f) => builtins::integer_ratio(*f)?,
                x => Val::tuple([builtins::to_int(x)?, Val::Int(1)]),
            };
            let part = |i: i64| -> R<BigInt> {
                Ok(match at(&pair, i)? {
                    Val::Big(b) => (*b).clone(),
                    v => index_of(&v)?.into(),
                })
            };
            let (a, b) = (part(0)?, part(1)?);
            // Denominators are powers of two, so the larger one serves both.
            if b > d {
                n *= &b / &d;
                d = b;
                n += a;
            } else {
                n += a * (&d / b);
            }
        }
        Ok((n, d))
    }

    pub fn mean(args: Args) -> R {
        let v = data(args)?;
        if v.is_empty() {
            return empty("mean requires at least one data point");
        }
        let floats = v.iter().any(|x| matches!(x, Val::Float(_)));
        if v.iter().any(|x| matches!(x, Val::Float(f) if !f.is_finite())) {
            let total = v.iter().map(builtins::to_f64).collect::<R<Vec<_>>>()?.iter().sum::<f64>();
            return Ok(Val::Float(total / v.len() as f64));
        }
        let (n, d) = fraction(&v)?;
        let d = d * v.len();
        if !floats && (&n % &d) == BigInt::from(0) {
            return Ok(big(n / d));
        }
        div(&big(n), &big(d))
    }

    /// `statistics.quantiles`
    pub fn quantiles(args: Args) -> R {
        let mut args = args;
        let n = args.take(S::n).map_or(Ok(4), |v| index_of(&v))?;
        let inclusive = args.take(S::method).map_or(Ok(false), |v| eq_str(&v, "inclusive"))?;
        let mut v = to_vec(&args.pos[0])?;
        builtins::sort(&mut v, None, false)?;
        let count = v.len() as i64;
        if count < 2 {
            return empty("must have at least two data points");
        }
        let mut out = vec![];
        for i in 1..n {
            let (j, delta) = if inclusive {
                let m = count - 1;
                (i * m / n, i * m % n)
            } else {
                let m = count + 1;
                let j = (i * m / n).clamp(1, count - 1);
                (j, i * m - j * n)
            };
            let (a, b) = if inclusive { (j, j + 1) } else { (j - 1, j) };
            let left = mul(&v[a as usize], n - delta)?;
            let right = if delta == 0 && b >= count { Val::Int(0) } else { mul(&v[b as usize], delta)? };
            out.push(div(&add(&left, &right)?, n)?);
        }
        Ok(Val::list(out))
    }

    fn squares(v: &[Val]) -> R<(BigInt, BigInt)> {
        // n * sum(x^2) - sum(x)^2 over n * d^2, all exact.
        let (s, d) = fraction(v)?;
        let mut total = BigInt::from(0);
        for x in v {
            let (a, b) = fraction(std::slice::from_ref(x))?;
            let a = a * (&d / b);
            total += &a * &a;
        }
        let n = BigInt::from(v.len());
        Ok((&n * total - &s * &s, n * &d * &d))
    }

    pub fn pvariance(args: Args) -> R {
        let v = data(args)?;
        if v.is_empty() {
            return empty("pvariance requires at least one data point");
        }
        let (n, d) = squares(&v)?;
        div(&big(n), &big(d * v.len()))
    }
    pub fn variance(args: Args) -> R {
        let v = data(args)?;
        if v.len() < 2 {
            return empty("variance requires at least two data points");
        }
        let (n, d) = squares(&v)?;
        div(&big(n), &big(d * (v.len() - 1)))
    }
    pub fn pstdev(args: Args) -> R {
        super::sqrt(Args::from([pvariance(args)?]))
    }
    pub fn stdev(args: Args) -> R {
        super::sqrt(Args::from([variance(args)?]))
    }

    native_module!("statistics"; median, median_low, median_high, fmean, mean, quantiles, pvariance, variance, pstdev, stdev; StatisticsError = tval(T::StatisticsError));
}

pub mod bisect {
    use crate::*;

    fn find(args: Args, right: bool) -> R<usize> {
        let [a, x, lo, hi, key] = args.bind("bisect", ["a", "x", "lo", "hi", "key"], 2)?;
        let mut lo = if matches!(lo, Val::Unbound) { 0 } else { index_of(&lo)? };
        if lo < 0 {
            return raise(T::ValueError, "lo must be non-negative");
        }
        let mut hi = if matches!(hi, Val::Unbound | Val::None) { len(&a)? } else { index_of(&hi)? };
        let key = Some(key).filter(|k| !matches!(k, Val::Unbound | Val::None));
        while lo < hi {
            let mid = (lo + hi) / 2;
            let mut v = at(&a, mid)?;
            if let Some(k) = &key {
                v = call1(k, v)?;
            }
            if right {
                if lt(&x, &v)? { hi = mid } else { lo = mid + 1 }
            } else if lt(&v, &x)? {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        Ok(lo as usize)
    }

    pub fn bisect_left(args: Args) -> R {
        find(args, false).map(Into::into)
    }
    pub fn bisect_right(args: Args) -> R {
        find(args, true).map(Into::into)
    }
    fn insert(mut args: Args, right: bool) -> R {
        let (list, x) = (args.pos[0].clone(), args.pos[1].clone());
        if let Some((_, k)) = args.kw.iter().find(|(n, _)| *n == S::key) {
            args.pos[1] = call1(k, x.clone())?;
        }
        let i = find(args, right)?;
        call_method(&list, S::insert, Args::from([i.into(), x]))
    }
    pub fn insort(args: Args) -> R {
        insert(args, true)
    }
    pub fn insort_left(args: Args) -> R {
        insert(args, false)
    }

    native_module!("bisect"; bisect_left, bisect_right, bisect_right as bisect, insort, insort as insort_right, insort_left);
}

pub mod heapq {
    use crate::*;

    fn down(h: &mut [Val], start: usize, mut at: usize) -> R<()> {
        let new = h[at].clone();
        while at > start {
            let up = (at - 1) >> 1;
            if !lt(&new, &h[up])? {
                break;
            }
            h[at] = h[up].clone();
            at = up;
        }
        h[at] = new;
        Ok(())
    }

    fn up(h: &mut [Val], mut at: usize) -> R<()> {
        let (end, start, new) = (h.len(), at, h[at].clone());
        let mut child = 2 * at + 1;
        while child < end {
            if child + 1 < end && !lt(&h[child], &h[child + 1])? {
                child += 1;
            }
            h[at] = h[child].clone();
            at = child;
            child = 2 * at + 1;
        }
        h[at] = new;
        down(h, start, at)
    }

    fn with<X>(v: &Val, f: impl FnOnce(&mut Vec<Val>) -> R<X>) -> R<X> {
        let Val::List(l) = v else { return raise(T::TypeError, "heap argument must be a list") };
        let mut h = l.take();
        let r = f(&mut h);
        *l.borrow_mut() = h;
        r
    }

    pub fn heappush(args: Args) -> R {
        with(&args.pos[0], |h| {
            h.push(args.pos[1].clone());
            let n = h.len() - 1;
            down(h, 0, n)
        })
        .map(Into::into)
    }
    pub fn heappop(args: Args) -> R {
        with(&args.pos[0], |h| {
            let Some(last) = h.pop() else { return raise(T::IndexError, "index out of range") };
            if h.is_empty() {
                return Ok(last);
            }
            let top = std::mem::replace(&mut h[0], last);
            up(h, 0)?;
            Ok(top)
        })
    }
    pub fn heapify(args: Args) -> R {
        with(&args.pos[0], |h| (0..h.len() / 2).rev().try_for_each(|i| up(h, i))).map(Into::into)
    }
    fn best(mut args: Args, reverse: bool) -> R {
        let n = index_of(&args.pos.remove(0))?.max(0) as usize;
        let mut v = to_vec(&args.pos[0])?;
        let key = args.take(S::key).or(args.pos.get(1).cloned());
        builtins::sort(&mut v, key.as_ref(), reverse)?;
        v.truncate(n);
        Ok(Val::list(v))
    }
    pub fn nsmallest(args: Args) -> R {
        best(args, false)
    }
    pub fn nlargest(args: Args) -> R {
        best(args, true)
    }

    native_module!("heapq"; heappush, heappop, heapify, nsmallest, nlargest);
}
