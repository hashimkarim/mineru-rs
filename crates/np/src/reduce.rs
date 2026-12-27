//! Sums and other folds along axes. Floats are added in NumPy's order, so
//! that rounding is the same.

use crate::array::{Array, axes_arg, given, product};
use crate::dtype::{Dt, Elem, cast, dt_of, f16};
use crate::ops::{Arith, Two};
use crate::typed;
use py::{R, T, Val, raise};

#[derive(Clone, Copy, PartialEq)]
pub enum Fold {
    Sum,
    Prod,
    Max,
    Min,
    Any,
    All,
}

/// Floats that can be added in pairs.
trait Sums: Elem {
    fn add(self, o: Self) -> Self;
}
macro_rules! sums {
    ($($t:ident)*) => {$(
        impl Sums for $t {
            #[inline(always)]
            fn add(self, o: $t) -> $t {
                self + o
            }
        }
    )*};
}
sums!(f32 f64);

fn pairwise<X: Sums>(a: &[X]) -> X {
    let n = a.len();
    if n < 8 {
        return a.iter().fold(X::from_f(-0.0), |s, v| s.add(*v));
    }
    if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let whole = n - n % 8;
        for c in a[8..whole].chunks_exact(8) {
            for (r, v) in r.iter_mut().zip(c) {
                *r = r.add(*v);
            }
        }
        let s = r[0].add(r[1]).add(r[2].add(r[3])).add(r[4].add(r[5]).add(r[6].add(r[7])));
        return a[whole..].iter().fold(s, |s, v| s.add(*v));
    }
    let half = n / 2 - n / 2 % 8;
    pairwise(&a[..half]).add(pairwise(&a[half..]))
}

/// The axes of a fold in the order in which NumPy walks through memory: the
/// longest strides first, neighbours joined where they are contiguous.
/// Each has its length, its stride and whether it is folded.
fn walk(a: &Array, fold: &[bool]) -> Vec<(usize, isize, Option<isize>)> {
    // The stride in the result, `None` for folded axes.
    let mut to = vec![None; a.ndim()];
    let mut step = 1;
    for d in (0..a.ndim()).rev() {
        if !fold[d] {
            to[d] = Some(step);
            step *= a.shape[d] as isize;
        }
    }
    let mut axes: Vec<(usize, isize, Option<isize>)> =
        (0..a.ndim()).filter(|d| a.shape[*d] != 1).map(|d| (a.shape[d], a.strides[d], to[d])).collect();
    axes.sort_by_key(|x| std::cmp::Reverse(x.1.unsigned_abs()));
    let mut out: Vec<(usize, isize, Option<isize>)> = vec![];
    for x in axes {
        if let Some(last) = out.last_mut()
            && last.1 == x.1 * x.0 as isize
            && match (last.2, x.2) {
                (None, None) => true,
                (Some(p), Some(q)) => p == q * x.0 as isize,
                _ => false,
            }
        {
            *last = (last.0 * x.0, x.1, x.2);
            continue;
        }
        out.push(x);
    }
    out
}

type Axis = (usize, isize, Option<isize>);

/// How many of the inner axes NumPy's iterator adds up in one call, and the
/// most elements in a call: `npyiter_find_buffering_setup` for a sum. The
/// innermost axis is the last one and is folded.
fn calls(axes: &[Axis], converts: bool) -> (usize, usize) {
    const BUFFER: usize = 8192;
    let mut cost = 1 + converts as usize;
    let mut size = axes[axes.len() - 1].0;
    let (mut best, mut best_cost, mut best_size) = (0, cost, size);
    let (mut line, mut reduce) = (true, None);
    for d in 1..axes.len() {
        if reduce.is_some() || size >= BUFFER && cost > 1 {
            break;
        }
        let (inner, here) = (axes[axes.len() - d], axes[axes.len() - 1 - d]);
        if here.2.is_some() {
            reduce = Some(d);
            // The strides of the result go from none to some.
            cost += 1;
        }
        if line && inner.1 * inner.0 as isize != here.1 {
            line = false;
            cost += !converts as usize;
        }
        size *= here.0;
        let room = if cost > 1 { size.min(BUFFER) } else { size };
        if cost * best_size <= best_cost * room {
            (best, best_cost, best_size) = (d, cost, size);
        }
    }
    if best > 0 && reduce == Some(best) {
        return (best, usize::MAX);
    }
    let joined =
        (1..=best).all(|d| axes[axes.len() - d].1 * axes[axes.len() - d].0 as isize == axes[axes.len() - 1 - d].1);
    (best + 1, if converts || !joined { BUFFER } else { usize::MAX })
}

/// Moves an index over the axes on by one, and tells the caller by how much
/// the places in memory and in the result change; `None` at the end.
fn advance(axes: &[Axis], index: &mut [usize]) -> Option<(isize, isize)> {
    let (mut at, mut to) = (0, 0);
    for d in (0..axes.len()).rev() {
        let (n, step, out) = axes[d];
        index[d] += 1;
        at += step;
        to += out.unwrap_or(0);
        if index[d] < n {
            return Some((at, to));
        }
        index[d] = 0;
        at -= step * n as isize;
        to -= out.unwrap_or(0) * n as isize;
    }
    None
}

/// Sums of floats as stored, folded over some axes.
fn float_sum<X: Sums>(a: &Array, fold: &[bool], n: usize, from: Dt) -> Vec<X> {
    let mut out = vec![X::from_f(-0.0); n];
    if a.size() == 0 {
        return out;
    }
    let axes = walk(a, fold);
    let Some(inner) = axes.last() else {
        out[0] = a.get::<X>()[0];
        return out;
    };
    let base = a.store_ptr();
    let (depth, most) = if inner.2.is_none() { calls(&axes, from != X::DT) } else { (1, 0) };
    let (outer, group) = axes.split_at(axes.len() - depth);
    let between = &group[..depth - 1];
    let mut index = vec![0; outer.len()];
    let mut place = vec![0; between.len()];
    let (mut at, mut to) = (a.at as isize, 0isize);
    let mut line: Vec<X> = vec![];
    loop {
        line.clear();
        let mut p = at;
        loop {
            unsafe {
                let p = base.offset(p);
                typed!(from, Y => line.extend((0..inner.0 as isize).map(|i| cast::<Y, X>((p.offset(i * inner.1) as *const Y).read_unaligned()))));
            }
            let Some((step, _)) = advance(between, &mut place) else { break };
            p += step;
        }
        match inner.2 {
            None => {
                for part in line.chunks(most) {
                    out[to as usize] = out[to as usize].add(pairwise(part));
                }
            }
            Some(s) => {
                for (i, v) in line.iter().enumerate() {
                    let o = &mut out[(to + i as isize * s) as usize];
                    *o = o.add(*v);
                }
            }
        }
        let Some((step, out_step)) = advance(outer, &mut index) else { return out };
        at += step;
        to += out_step;
    }
}

/// The folded axes moved to the end, each group in one piece.
pub fn grouped(a: &Array, fold: &[bool]) -> (Array, usize) {
    let mut order: Vec<usize> = (0..a.ndim()).filter(|d| !fold[*d]).collect();
    let run = (0..a.ndim()).filter(|d| fold[*d]).map(|d| a.shape[d]).product();
    order.extend((0..a.ndim()).filter(|d| fold[*d]));
    (a.permuted(&order), run)
}

fn kept_shape(a: &Array, fold: &[bool], keep: bool) -> Vec<usize> {
    a.shape.iter().zip(fold).filter(|(_, f)| keep || !**f).map(|(n, f)| if *f { 1 } else { *n }).collect()
}

fn chosen(a: &Array, axis: &Val) -> R<Vec<bool>> {
    let axes = axes_arg(axis, a.ndim())?;
    Ok((0..a.ndim()).map(|d| axes.as_ref().is_none_or(|x| x.contains(&d))).collect())
}

fn best<X: Elem>(run: &[X], more: bool) -> X {
    let mut b = run[0];
    for v in run {
        if v.is_nan() {
            return *v;
        }
        if more && *v > b || !more && *v < b {
            b = *v;
        }
    }
    b
}

pub fn fold(how: Fold, a: &Array, axis: &Val, dt: &Val, keep: &Val, initial: &Val) -> R {
    let folded = chosen(a, axis)?;
    let keep = given(keep).is_some_and(|k| matches!(k, Val::Bool(true)));
    let dt = given(dt).map(dt_of).transpose()?;
    let made = fold_axes(how, a, &folded, dt, keep, given(initial))?;
    Ok(made.result())
}

pub fn fold_axes(how: Fold, a: &Array, folded: &[bool], dt: Option<Dt>, keep: bool, initial: Option<&Val>) -> R<Array> {
    let shape = kept_shape(a, folded, keep);
    let n = product(&shape);
    let (moved, run) = grouped(a, folded);
    Ok(match how {
        Fold::Sum | Fold::Prod => {
            let dt = dt.unwrap_or(match a.dt {
                Dt::Bool | Dt::I8 | Dt::I16 | Dt::I32 => Dt::I64,
                Dt::U8 | Dt::U16 | Dt::U32 => Dt::U64,
                d => d,
            });
            if dt.is_float() && how == Fold::Sum {
                return Ok(match dt {
                    Dt::F64 => Array::from_vec(float_sum::<f64>(a, folded, n, a.dt), shape),
                    // Halves are added as singles.
                    Dt::F16 => Array::from_vec(float_sum::<f32>(a, folded, n, a.dt), shape).astype(Dt::F16),
                    _ => Array::from_vec(float_sum::<f32>(a, folded, n, a.dt), shape),
                }
                .positive_zero(a.size() == 0 || run == 0));
            }
            let op = if how == Fold::Sum { Two::Add } else { Two::Mul };
            let start = if how == Fold::Sum { 0 } else { 1 };
            typed!(dt, X => {
                let all = moved.get::<X>();
                let out = (0..n).map(|i| all[i * run..(i + 1) * run].iter().fold(X::from_i(start), |s, v| X::two(op, s, *v))).collect::<Vec<X>>();
                Array::from_vec(out, shape)
            })
        }
        Fold::Max | Fold::Min => {
            let first = initial.map(|v| crate::array::number(v)).transpose()?;
            if run == 0 && first.is_none() && n > 0 {
                let name = if how == Fold::Max { "maximum" } else { "minimum" };
                return raise(
                    T::ValueError,
                    format!("zero-size array to reduction operation {name} which has no identity"),
                );
            }
            typed!(a.dt, X => {
                let all = moved.get::<X>();
                let more = how == Fold::Max;
                let out = (0..n).map(|i| {
                    let run = &all[i * run..(i + 1) * run];
                    match &first {
                        Some((f, _)) if run.is_empty() => f.to::<X>(),
                        Some((f, _)) => best(&[f.to::<X>(), best(run, more)], more),
                        None => best(run, more),
                    }
                }).collect::<Vec<X>>();
                Array::from_vec(out, shape)
            })
        }
        Fold::Any | Fold::All => typed!(a.dt, X => {
            let all = moved.get::<X>();
            let out = (0..n).map(|i| {
                let run = &all[i * run..(i + 1) * run];
                if how == Fold::Any { run.iter().any(|v| *v != X::default()) } else { run.iter().all(|v| *v != X::default()) }
            }).collect::<Vec<bool>>();
            Array::from_vec(out, shape)
        }),
    })
}

impl Array {
    fn store_ptr(&self) -> *const u8 {
        unsafe { self.ptr().sub(self.at) }
    }

    /// The sum of nothing is a plain zero.
    fn positive_zero(self, empty: bool) -> Array {
        if empty {
            return Array::zeros(self.dt, self.shape);
        }
        self
    }
}

/// `cumsum` and the like.
pub fn accumulate(op: Two, a: &Array, axis: usize, dt: Dt) -> R<Array> {
    let out = a.astype(dt);
    let n = a.shape[axis];
    let (before, after): (usize, usize) = (a.shape[..axis].iter().product(), a.shape[axis + 1..].iter().product());
    typed!(dt, X => {
        let mut all = out.get::<X>().into_owned();
        for b in 0..before {
            for i in 1..n {
                for k in 0..after {
                    let at = (b * n + i) * after + k;
                    all[at] = X::two(op, all[at - after], all[at]);
                }
            }
        }
        out.put(&all);
    });
    Ok(out)
}

/// The mean over some axes, as `numpy.mean` has it.
pub fn mean(a: &Array, folded: &[bool], dt: Option<Dt>, keep: bool) -> R<Array> {
    let n: usize = a.shape.iter().zip(folded).filter(|(_, f)| **f).map(|(n, _)| n).product();
    let (sum_in, out) = match (dt, a.dt) {
        (Some(d), _) => (d, d),
        (None, Dt::F16) => (Dt::F32, Dt::F16),
        (None, d) if d.is_float() => (d, d),
        _ => (Dt::F64, Dt::F64),
    };
    let s = fold_axes(Fold::Sum, a, folded, Some(sum_in), keep, None)?;
    let made = match s.dt {
        Dt::F64 => Array::from_vec(s.get::<f64>().iter().map(|v| v / n as f64).collect(), s.shape.clone()),
        Dt::F16 => Array::from_vec(
            s.get::<f16>().iter().map(|v| f16::from_f32(v.to_f32() / n as f32)).collect(),
            s.shape.clone(),
        ),
        _ => Array::from_vec(s.get::<f32>().iter().map(|v| v / n as f32).collect(), s.shape.clone()),
    };
    Ok(made.as_dt(out))
}

pub fn mean_v(a: &Array, axis: &Val, dt: &Val, keep: &Val) -> R {
    let folded = chosen(a, axis)?;
    Ok(mean(a, &folded, given(dt).map(dt_of).transpose()?, matches!(keep, Val::Bool(true)))?.result())
}

/// `std` and `var` with `ddof` 0.
pub fn variance(a: &Array, axis: &Val, root: bool) -> R {
    let folded = chosen(a, axis)?;
    let a = if a.dt.is_float() { a.clone() } else { a.astype(Dt::F64) };
    let m = mean(&a, &folded, None, true)?;
    let d = crate::ops::in_type(Two::Sub, &a, &m, a.dt)?;
    let q = crate::ops::in_type(Two::Mul, &d, &d, a.dt)?;
    let v = mean(&q, &folded, None, false)?;
    Ok(if root { crate::ops::one(crate::ops::One::Sqrt, &v)? } else { v }.result())
}

/// The place of the greatest or least element.
pub fn arg_best(a: &Array, axis: &Val, more: bool) -> R {
    let find = |run: usize, n: usize, a: &Array, shape: Vec<usize>| -> R<Array> {
        if run == 0 {
            return raise(
                T::ValueError,
                format!("attempt to get {} of an empty sequence", if more { "argmax" } else { "argmin" }),
            );
        }
        Ok(typed!(a.dt, X => {
            let all = a.get::<X>();
            let out = (0..n).map(|i| {
                let run = &all[i * run..(i + 1) * run];
                let mut b = 0;
                for (k, v) in run.iter().enumerate() {
                    if v.is_nan() {
                        b = k;
                        break;
                    }
                    if more && *v > run[b] || !more && *v < run[b] {
                        b = k;
                    }
                }
                b as i64
            }).collect::<Vec<i64>>();
            Array::from_vec(out, shape)
        }))
    };
    match given(axis) {
        None => Ok(find(a.size(), 1, a, vec![])?.result()),
        Some(_) => {
            let folded = chosen(a, axis)?;
            let shape = kept_shape(a, &folded, false);
            let (moved, run) = grouped(a, &folded);
            Ok(find(run, product(&shape), &moved, shape)?.result())
        }
    }
}

pub fn count_nonzero(a: &Array, axis: &Val) -> R {
    let b = typed!(a.dt, X => Array::from_vec(a.get::<X>().iter().map(|v| *v != X::default()).collect::<Vec<bool>>(), a.shape.clone()));
    if given(axis).is_none() {
        return Ok(Array::from_vec(vec![b.get::<bool>().iter().filter(|v| **v).count() as i64], vec![]).result());
    }
    fold(Fold::Sum, &b, axis, &Val::None, &Val::None, &Val::Unbound)
}
