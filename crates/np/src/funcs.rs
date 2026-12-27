//! The functions of the module `numpy`.

use crate::array::*;
use crate::dtype::{Dt, Elem, abstract_class, class_dt, dt_of, dtype_class};
use crate::index;
use crate::ops::{One, Two, call_one, compared, in_type, one, two, ufunc};
use crate::reduce::{self, Fold};
use crate::typed;
use py::{Args, Cmp, Native, R, Sym, T, Val, raise};
use std::cmp::Ordering;
use std::rc::Rc;

fn int(v: &Val, default: i64) -> R<i64> {
    given(v).map_or(Ok(default), py::index_of)
}

fn dt_arg(v: &Val) -> R<Option<Dt>> {
    given(v).map(dt_of).transpose()
}

pub fn array(args: Args) -> R {
    let [v, dt, copy, ..] = args.bind("array", ["object", "dtype", "copy", "order", "subok", "ndmin"], 1)?;
    let a = asarray(&v, dt_arg(&dt)?)?;
    let own = v.as_native::<Array>().is_some_and(|x| Rc::ptr_eq(&x.store, &a.store)) || a.base.is_some();
    Ok(if own && !matches!(copy, Val::Bool(false)) { a.copy() } else { a }.val())
}

pub fn asarray_(args: Args) -> R {
    let [v, dt, order] = args.bind("asarray", ["a", "dtype", "order"], 1)?;
    let dt = dt_arg(&dt)?;
    if let Some(a) = v.as_native::<Array>()
        && dt.is_none_or(|d| d == a.dt)
        && (given(&order).is_none() || a.is_contiguous())
    {
        return Ok(v);
    }
    Ok(asarray(&v, dt)?.val())
}

pub fn ascontiguousarray(args: Args) -> R {
    let [v, dt] = args.bind("ascontiguousarray", ["a", "dtype"], 1)?;
    let a = asarray(&v, dt_arg(&dt)?)?;
    if let Some(x) = v.as_native::<Array>()
        && x.dt == a.dt
        && x.is_contiguous()
        && x.ndim() > 0
    {
        return Ok(v);
    }
    let a = a.contiguous();
    Ok(if a.ndim() == 0 { a.reshape(&[1])? } else { a }.val())
}

fn filled(args: Args, name: &str, value: f64) -> R {
    let [shape, dt, ..] = args.bind(name, ["shape", "dtype", "order"], 1)?;
    let a = Array::zeros(dt_arg(&dt)?.unwrap_or(Dt::F64), sizes(&shape)?);
    if value != 0.0 {
        a.put(&[value]);
    }
    Ok(a.val())
}

pub fn zeros(args: Args) -> R {
    filled(args, "zeros", 0.0)
}
pub fn empty(args: Args) -> R {
    filled(args, "empty", 0.0)
}
pub fn ones(args: Args) -> R {
    filled(args, "ones", 1.0)
}

pub fn full(args: Args) -> R {
    let [shape, v, dt] = args.bind("full", ["shape", "fill_value", "dtype"], 2)?;
    let v = asarray(&v, dt_arg(&dt)?)?;
    let a = Array::zeros(v.dt, sizes(&shape)?);
    a.assign(&v)?;
    Ok(a.val())
}

fn filled_like(args: Args, name: &str, value: f64) -> R {
    let [a, dt, _, _, shape] = args.bind(name, ["a", "dtype", "order", "subok", "shape"], 1)?;
    let a = arr(&a)?;
    let shape = given(&shape).map_or(Ok(a.shape.clone()), sizes)?;
    let out = Array::zeros(dt_arg(&dt)?.unwrap_or(a.dt), shape);
    if value != 0.0 {
        out.put(&[value]);
    }
    Ok(out.val())
}

pub fn zeros_like(args: Args) -> R {
    filled_like(args, "zeros_like", 0.0)
}
pub fn empty_like(args: Args) -> R {
    filled_like(args, "empty_like", 0.0)
}
pub fn ones_like(args: Args) -> R {
    filled_like(args, "ones_like", 1.0)
}

pub fn full_like(args: Args) -> R {
    let [a, v, dt] = args.bind("full_like", ["a", "fill_value", "dtype"], 2)?;
    let a = arr(&a)?;
    let out = Array::zeros(dt_arg(&dt)?.unwrap_or(a.dt), a.shape.clone());
    out.assign(&arr(&v)?)?;
    Ok(out.val())
}

pub fn arange(args: Args) -> R {
    let [a, b, step, dt] = args.bind("arange", ["start", "stop", "step", "dtype"], 1)?;
    let (from, to) = if given(&b).is_none() { (Val::Int(0), a) } else { (a, b) };
    let step = given(&step).cloned().unwrap_or(Val::Int(1));
    let all = [&from, &to, &step].map(number);
    let mut own = Dt::Bool;
    let mut nums = vec![];
    for n in all {
        let (n, d) = n?;
        own = own.with(d);
        nums.push(n);
    }
    let dt = dt_arg(&dt)?.unwrap_or(if own.is_float() { own } else { Dt::I64 });
    if !own.is_float() {
        let [a, b, s] = [0, 1, 2].map(|i| nums[i].to::<i64>());
        if s == 0 {
            return raise(T::ZeroDivisionError, "division by zero");
        }
        let n = if s > 0 { (b - a + s - 1).div_euclid(s) } else { (b - a + s + 1).div_euclid(s) }.max(0);
        return Ok(Array::from_vec((0..n).map(|i| a + i * s).collect::<Vec<_>>(), vec![n as usize]).as_dt(dt).val());
    }
    let [a, b, s] = [0, 1, 2].map(|i| nums[i].to::<f64>());
    let n = ((b - a) / s).ceil().max(0.0) as usize;
    // NumPy fills from the first two values.
    let delta = (a + s) - a;
    let v: Vec<f64> = (0..n)
        .map(|i| {
            if i == 0 {
                a
            } else if i == 1 {
                a + s
            } else {
                a + i as f64 * delta
            }
        })
        .collect();
    Ok(Array::from_vec(v, vec![n]).as_dt(dt).val())
}

pub fn linspace(args: Args) -> R {
    let [a, b, n, end, _, dt] = args.bind("linspace", ["start", "stop", "num", "endpoint", "retstep", "dtype"], 2)?;
    let n = int(&n, 50)? as usize;
    let end = !matches!(end, Val::Bool(false));
    let div = if end { n.saturating_sub(1) } else { n };
    let (a, b) = (arr(&a)?, arr(&b)?);
    // The result has at least the precision of its ends.
    let float = a.dt.with(b.dt);
    let float = if float.is_float() { float } else { Dt::F64 };
    let (a, b) = (a.as_dt(float), b.as_dt(float));
    let delta = two(Two::Sub, &b, Weak::No, &a, Weak::No)?;
    let mut shape = vec![n];
    shape.extend(&delta.shape);
    let m = delta.size();
    let (start, stop) = (a.broadcast(&delta.shape, false)?, b.broadcast(&delta.shape, false)?);
    macro_rules! fill {
        ($t:ident) => {{
            let (d, s, e) = (delta.get::<$t>(), start.get::<$t>(), stop.get::<$t>());
            let step: Vec<$t> = d.iter().map(|d| *d / div as $t).collect();
            let zero = step.iter().any(|s| *s == 0.0);
            let mut out: Vec<$t> = Vec::with_capacity(n * m);
            for i in 0..n {
                for k in 0..m {
                    let y = i as $t;
                    let y = if div == 0 {
                        y * d[k]
                    } else if zero {
                        y / div as $t * d[k]
                    } else {
                        y * step[k]
                    };
                    out.push(y + s[k]);
                }
            }
            if end && n > 1 {
                out[(n - 1) * m..].copy_from_slice(&e);
            }
            Array::from_vec(out, shape)
        }};
    }
    let made = if float == Dt::F64 { fill!(f64) } else { fill!(f32) };
    let dt = dt_arg(&dt)?.unwrap_or(float);
    Ok(if dt.is_float() { made } else { one(One::Floor, &made)? }.as_dt(dt).val())
}

pub fn eye(args: Args) -> R {
    let [n, m, _, dt] = args.bind("eye", ["N", "M", "k", "dtype"], 1)?;
    let n = py::index_of(&n)? as usize;
    let m = int(&m, n as i64)? as usize;
    let mut v = vec![0.0; n * m];
    (0..n.min(m)).for_each(|i| v[i * m + i] = 1.0);
    Ok(Array::from_vec(v, vec![n, m]).as_dt(dt_arg(&dt)?.unwrap_or(Dt::F64)).val())
}

pub fn diag(args: Args) -> R {
    let a = arr(&args.pos[0])?;
    if a.ndim() == 2 {
        let n = a.shape[0].min(a.shape[1]);
        return Ok(a.view(vec![n], vec![a.strides[0] + a.strides[1]], a.at).val());
    }
    let n = a.size();
    let out = Array::zeros(a.dt, vec![n, n]);
    out.view(vec![n], vec![out.strides[0] + out.strides[1]], 0).assign(&a)?;
    Ok(out.val())
}

pub fn fill_diagonal(args: Args) -> R {
    let Some(a) = args.pos[0].as_native::<Array>() else { return raise(T::TypeError, "not an array") };
    let n = a.shape[0].min(a.shape[1]);
    a.view(vec![n], vec![a.strides[0] + a.strides[1]], a.at).assign(&arr(&args.pos[1])?)?;
    Ok(Val::None)
}

fn arrays(v: &Val) -> R<Vec<Array>> {
    py::to_vec(v)?.iter().map(arr).collect()
}

pub fn join(all: &[Array], axis: usize) -> R<Array> {
    let Some(first) = all.first() else { return raise(T::ValueError, "need at least one array to concatenate") };
    if first.ndim() == 0 {
        return raise(T::ValueError, "zero-dimensional arrays cannot be concatenated");
    }
    let dt = all.iter().skip(1).fold(first.dt, |d, a| d.with(a.dt));
    let mut shape = first.shape.clone();
    shape[axis] = 0;
    for (i, a) in all.iter().enumerate() {
        if a.ndim() != first.ndim() {
            return raise(
                T::ValueError,
                format!(
                    "all the input arrays must have same number of dimensions, but the array at index 0 has {} dimension(s) and the array at index {i} has {} dimension(s)",
                    first.ndim(),
                    a.ndim()
                ),
            );
        }
        for d in 0..a.ndim() {
            if d != axis && a.shape[d] != first.shape[d] {
                return raise(
                    T::ValueError,
                    format!(
                        "all the input array dimensions except for the concatenation axis must match exactly, but along dimension {d}, the array at index 0 has size {} and the array at index {i} has size {}",
                        first.shape[d], a.shape[d]
                    ),
                );
            }
        }
        shape[axis] += a.shape[axis];
    }
    let out = Array::zeros(dt, shape);
    let mut at = 0;
    for a in all {
        if a.size() > 0 {
            out.cut(axis, at, at + a.shape[axis]).assign(a)?;
        }
        at += a.shape[axis];
    }
    Ok(out)
}

pub fn concatenate(args: Args) -> R {
    let [all, axis, ..] = args.bind("concatenate", ["arrays", "axis", "out", "dtype"], 1)?;
    let mut all = arrays(&all)?;
    let axis = if axis.is_none() {
        all = all.iter().map(|a| a.reshape(&[-1])).collect::<R<_>>()?;
        0
    } else {
        axis_of(int(&axis, 0)?, all.first().map_or(1, |a| a.ndim()))?
    };
    Ok(join(&all, axis)?.val())
}

fn expanded(a: &Array, axis: usize) -> Array {
    let (mut shape, mut strides) = (a.shape.clone(), a.strides.clone());
    shape.insert(axis, 1);
    strides.insert(axis, 0);
    a.view(shape, strides, a.at)
}

pub fn stack(args: Args) -> R {
    let [all, axis, ..] = args.bind("stack", ["arrays", "axis", "out"], 1)?;
    let all = arrays(&all)?;
    let Some(first) = all.first() else { return raise(T::ValueError, "need at least one array to stack") };
    if all.iter().any(|a| a.shape != first.shape) {
        return raise(T::ValueError, "all input arrays must have the same shape");
    }
    let axis = axis_of(int(&axis, 0)?, first.ndim() + 1)?;
    Ok(join(&all.iter().map(|a| expanded(a, axis)).collect::<Vec<_>>(), axis)?.val())
}

pub fn vstack(args: Args) -> R {
    let all = arrays(&args.pos[0])?;
    let rows =
        all.iter().map(|a| if a.ndim() < 2 { a.reshape(&[1, -1]) } else { Ok(a.clone()) }).collect::<R<Vec<_>>>()?;
    Ok(join(&rows, 0)?.val())
}

pub fn hstack(args: Args) -> R {
    let all = arrays(&args.pos[0])?
        .iter()
        .map(|a| if a.ndim() == 0 { a.reshape(&[1]) } else { Ok(a.clone()) })
        .collect::<R<Vec<_>>>()?;
    let axis = (all.first().map_or(1, |a| a.ndim()) > 1) as usize;
    Ok(join(&all, axis)?.val())
}

pub fn column_stack(args: Args) -> R {
    let all = arrays(&args.pos[0])?
        .iter()
        .map(|a| if a.ndim() < 2 { a.reshape(&[-1, 1]) } else { Ok(a.clone()) })
        .collect::<R<Vec<_>>>()?;
    Ok(join(&all, 1)?.val())
}

pub fn append(args: Args) -> R {
    let [a, b, axis] = args.bind("append", ["arr", "values", "axis"], 2)?;
    let (a, b) = (arr(&a)?, arr(&b)?);
    match given(&axis) {
        None => Ok(join(&[a.reshape(&[-1])?, b.reshape(&[-1])?], 0)?.val()),
        Some(x) => {
            let axis = axis_of(py::index_of(x)?, a.ndim())?;
            Ok(join(&[a, b], axis)?.val())
        }
    }
}

fn pieces(args: Args, equal: bool) -> R {
    let [a, parts, axis] = args.bind("split", ["ary", "indices_or_sections", "axis"], 2)?;
    let a = arr(&a)?;
    let axis = axis_of(int(&axis, 0)?, a.ndim())?;
    let n = a.shape[axis];
    let mut cuts = vec![0];
    if let Ok(k) = py::index_of(&parts) {
        if k <= 0 {
            return raise(T::ValueError, "number sections must be larger than 0.");
        }
        let k = k as usize;
        if equal && !n.is_multiple_of(k) {
            return raise(T::ValueError, "array split does not result in an equal division");
        }
        let (each, extra) = (n / k, n % k);
        for i in 0..k {
            cuts.push(cuts[i] + each + (i < extra) as usize);
        }
    } else {
        let at = arr(&parts)?;
        for i in at.get::<i64>().iter() {
            cuts.push(if *i < 0 { (*i + n as i64).max(0) as usize } else { (*i as usize).min(n) });
        }
        cuts.push(n);
    }
    Ok(Val::list(cuts.windows(2).map(|w| a.cut(axis, w[0], w[1].max(w[0])).val()).collect()))
}

pub fn split(args: Args) -> R {
    pieces(args, true)
}
pub fn array_split(args: Args) -> R {
    pieces(args, false)
}

/// `a[..., positions, ...]`
pub fn take_along(a: &Array, positions: &[i64], axis: usize) -> R<Array> {
    let mut key = vec![Val::Slice(Rc::new([Val::None, Val::None, Val::None])); axis];
    key.push(Array::from_vec(positions.to_vec(), vec![positions.len()]).val());
    let v = index::get(a, &Val::tuple(key))?;
    arr(&v)
}

pub fn repeat(args: Args) -> R {
    let [a, n, axis] = args.bind("repeat", ["a", "repeats", "axis"], 2)?;
    let mut a = arr(&a)?;
    let axis = match given(&axis) {
        None => {
            a = a.reshape(&[-1])?;
            0
        }
        Some(x) => axis_of(py::index_of(x)?, a.ndim())?,
    };
    let len = a.shape[axis];
    let n = arr(&n)?;
    let n = n.get::<i64>();
    if n.len() != 1 && n.len() != len {
        return raise(
            T::ValueError,
            format!("operands could not be broadcast together with shape ({len},) ({},)", n.len()),
        );
    }
    let at: Vec<i64> = (0..len)
        .flat_map(|i| std::iter::repeat_n(i as i64, n[if n.len() == 1 { 0 } else { i }].max(0) as usize))
        .collect();
    Ok(take_along(&a, &at, axis)?.val())
}

pub fn tile(args: Args) -> R {
    let [a, reps] = args.bind("tile", ["A", "reps"], 2)?;
    let mut a = arr(&a)?;
    let mut reps = sizes(&reps)?;
    while reps.len() < a.ndim() {
        reps.insert(0, 1);
    }
    while a.ndim() < reps.len() {
        a = expanded(&a, 0);
    }
    for (d, r) in reps.iter().enumerate() {
        if *r != 1 {
            let n = a.shape[d] as i64;
            let at: Vec<i64> = (0..*r).flat_map(|_| 0..n).collect();
            a = take_along(&a, &at, d)?;
        }
    }
    Ok(a.copy().val())
}

pub fn roll(args: Args) -> R {
    let [a, by, axis] = args.bind("roll", ["a", "shift", "axis"], 2)?;
    let a = arr(&a)?;
    let shift = |a: &Array, by: i64, d: usize| -> R<Array> {
        let n = a.shape[d] as i64;
        if n == 0 {
            return Ok(a.clone());
        }
        take_along(a, &(0..n).map(|i| (i - by).rem_euclid(n)).collect::<Vec<_>>(), d)
    };
    match given(&axis) {
        None => {
            let shape: Vec<i64> = a.shape.iter().map(|n| *n as i64).collect();
            Ok(shift(&a.reshape(&[-1])?, py::index_of(&by)?, 0)?.reshape(&shape)?.val())
        }
        Some(x) => {
            let (axes, by) = (shape_arg(x)?, shape_arg(&by)?);
            let mut a = a;
            for (i, x) in axes.iter().enumerate() {
                let d = axis_of(*x, a.ndim())?;
                a = shift(&a, by[if by.len() == 1 { 0 } else { i }], d)?;
            }
            Ok(a.val())
        }
    }
}

fn flipped(a: &Array, axis: usize) -> Array {
    let mut out = a.clone();
    if a.shape[axis] > 0 {
        out.at = (a.at as isize + a.strides[axis] * (a.shape[axis] as isize - 1)) as usize;
    }
    out.strides[axis] = -a.strides[axis];
    out
}

pub fn flip(args: Args) -> R {
    let [a, axis] = args.bind("flip", ["m", "axis"], 1)?;
    let a = arr(&a)?;
    let axes = axes_arg(&axis, a.ndim())?.unwrap_or((0..a.ndim()).collect());
    Ok(axes.iter().fold(a, |a, d| flipped(&a, *d)).val())
}

pub fn rot90(args: Args) -> R {
    let [a, k, axes] = args.bind("rot90", ["m", "k", "axes"], 1)?;
    let a = arr(&a)?;
    if a.ndim() < 2 {
        return raise(T::ValueError, "Axes=(0, 1) out of range for array of ndim=1.");
    }
    let (x, y) = match given(&axes) {
        None => (0, 1),
        Some(v) => {
            let v = shape_arg(v)?;
            (axis_of(v[0], a.ndim())?, axis_of(v[1], a.ndim())?)
        }
    };
    let mut order: Vec<usize> = (0..a.ndim()).collect();
    order.swap(x, y);
    Ok(match int(&k, 1)?.rem_euclid(4) {
        0 => a,
        2 => flipped(&flipped(&a, x), y),
        1 => flipped(&a, y).permuted(&order),
        _ => flipped(&a.permuted(&order), y),
    }
    .val())
}

pub fn pad(args: Args) -> R {
    let [a, width, mode, value] = args.bind("pad", ["array", "pad_width", "mode", "constant_values"], 2)?;
    let a = arr(&a)?;
    let mode = given(&mode).map_or(Ok("constant".into()), |m| py::str(m).map(|s| s.to_string()))?;
    let w = arr(&width)?.broadcast(&[a.ndim(), 2], true)?;
    let w = w.get::<i64>();
    if mode != "constant" && mode != "edge" {
        return raise(T::NotImplementedError, format!("pad with mode {mode}"));
    }
    if mode == "edge" {
        let mut out = a.clone();
        for d in 0..a.ndim() {
            let n = a.shape[d] as i64;
            out = take_along(&out, &(-w[d * 2]..n + w[d * 2 + 1]).map(|i| i.clamp(0, n - 1)).collect::<Vec<_>>(), d)?;
        }
        return Ok(out.val());
    }
    let shape: Vec<usize> =
        a.shape.iter().enumerate().map(|(d, n)| (*n as i64 + w[d * 2] + w[d * 2 + 1]) as usize).collect();
    let out = Array::zeros(a.dt, shape);
    if let Some(v) = given(&value) {
        out.assign(&arr(v)?)?;
    }
    let inner = (0..a.ndim()).fold(out.clone(), |o, d| o.cut(d, w[d * 2] as usize, w[d * 2] as usize + a.shape[d]));
    inner.assign(&a)?;
    Ok(out.val())
}

pub fn moveaxis(args: Args) -> R {
    let [a, from, to] = args.bind("moveaxis", ["a", "source", "destination"], 3)?;
    let a = arr(&a)?;
    let of = |v: &Val| shape_arg(v)?.into_iter().map(|x| axis_of(x, a.ndim())).collect::<R<Vec<usize>>>();
    let (from, to) = (of(&from)?, of(&to)?);
    let mut order: Vec<usize> = (0..a.ndim()).filter(|d| !from.contains(d)).collect();
    let mut pairs: Vec<_> = to.into_iter().zip(from).collect();
    pairs.sort();
    for (t, f) in pairs {
        order.insert(t, f);
    }
    Ok(a.permuted(&order).val())
}

pub fn expand_dims(args: Args) -> R {
    let [a, axis] = args.bind("expand_dims", ["a", "axis"], 2)?;
    let a = arr(&a)?;
    let mut axes = shape_arg(&axis)?;
    let n = a.ndim() + axes.len();
    axes = axes.into_iter().map(|x| axis_of(x, n).map(|d| d as i64)).collect::<R<_>>()?;
    axes.sort();
    Ok(axes.iter().fold(a, |a, d| expanded(&a, *d as usize)).val())
}

/// A function that is a method of its first argument.
macro_rules! as_method {
    ($($f:ident $(as $name:literal)?),* $(,)?) => {$(
        pub fn $f(mut args: Args) -> R {
            let name = as_method!(@name $f $($name)?);
            if args.pos.is_empty() {
                return raise(T::TypeError, format!("{name}() missing 1 required positional argument: 'a'"));
            }
            let a = arr(&args.pos.remove(0))?;
            match crate::methods::call(&a.clone().val(), &a, Sym::new(name), &mut args)? {
                Some(v) => Ok(v),
                None => raise(T::TypeError, name),
            }
        }
    )*};
    (@name $f:ident $name:literal) => { $name };
    (@name $f:ident) => { stringify!($f) };
}
as_method!(
    reshape, ravel, squeeze, transpose, swapaxes, sum, prod, mean, std, var, max, amax as "max", min, amin as "min", all, any, argmax, argmin, clip, cumsum, round, around as "round", ptp, copy, take, nonzero, argsort,
    searchsorted, diagonal,
);

pub fn broadcast_to(args: Args) -> R {
    let a = arr(&args.pos[0])?.broadcast(&sizes(&args.pos[1])?, false)?;
    a.writeable.set(false);
    Ok(a.val())
}

pub fn where_(args: Args) -> R {
    let c = arr(&args.pos[0])?;
    if args.pos.len() == 1 {
        return Ok(Val::tuple(index::positions(&c).into_iter().map(Array::val).collect::<Vec<_>>()));
    }
    let ((x, wx), (y, wy)) = (operand(&args.pos[1])?, operand(&args.pos[2])?);
    let dt = match (wx, wy) {
        (Weak::No, Weak::Int) if x.dt != Dt::Bool => x.dt,
        (Weak::Int, Weak::No) if y.dt != Dt::Bool => y.dt,
        (Weak::No, Weak::Float) if x.dt.is_float() => x.dt,
        (Weak::Float, Weak::No) if y.dt.is_float() => y.dt,
        _ => x.dt.with(y.dt),
    };
    let shape = broadcast_shapes(&broadcast_shapes(&c.shape, &x.shape)?, &y.shape)?;
    let c = typed!(c.dt, X => Array::from_vec(c.get::<X>().iter().map(|v| *v != X::default()).collect::<Vec<bool>>(), c.shape.clone()));
    let (c, x, y) =
        (c.broadcast(&shape, false)?, x.broadcast(&shape, false)?.as_dt(dt), y.broadcast(&shape, false)?.as_dt(dt));
    Ok(typed!(dt, X => {
        let (x, y) = (x.get::<X>(), y.get::<X>());
        Array::from_vec(c.get::<bool>().iter().zip(x.iter().zip(y.iter())).map(|(c, (x, y))| if *c { *x } else { *y }).collect(), shape)
    })
    .result_or_array())
}

impl Array {
    /// `where` and some others give arrays also without axes.
    fn result_or_array(self) -> Val {
        self.val()
    }
}

pub fn flatnonzero(args: Args) -> R {
    let a = arr(&args.pos[0])?.reshape(&[-1])?;
    Ok(index::positions(&a).remove(0).val())
}

pub fn argwhere(args: Args) -> R {
    let a = arr(&args.pos[0])?;
    let all = index::positions(&a);
    let n = all.first().map_or(0, |p| p.size());
    let out = Array::zeros(Dt::I64, vec![n, a.ndim()]);
    for (d, p) in all.iter().enumerate() {
        if n > 0 {
            let column = out.cut(1, d, d + 1);
            column.assign(&p.reshape(&[-1, 1])?)?;
        }
    }
    Ok(out.val())
}

/// The order of sorting: numbers first, then what is not a number.
pub fn order<X: Elem>(a: &X, b: &X) -> Ordering {
    a.partial_cmp(b).unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
}

/// Applies `f` to each run along an axis; runs keep their length.
pub fn along<X: Elem, Y: Elem>(a: &Array, axis: usize, f: impl Fn(&[X]) -> Vec<Y>) -> Array {
    let n = a.shape[axis];
    let mut perm: Vec<usize> = (0..a.ndim()).filter(|d| *d != axis).collect();
    perm.push(axis);
    let moved = a.permuted(&perm);
    let all = moved.get::<X>();
    let out: Vec<Y> = if n == 0 { vec![] } else { all.chunks(n).flat_map(f).collect() };
    let made = Array::from_vec(out, moved.shape.clone());
    let mut back = vec![0; a.ndim()];
    perm.iter().enumerate().for_each(|(i, p)| back[*p] = i);
    made.permuted(&back)
}

pub fn sort(args: Args) -> R {
    let [a, axis, ..] = args.bind("sort", ["a", "axis", "kind"], 1)?;
    let mut a = arr(&a)?;
    let axis = if axis.is_none() {
        a = a.reshape(&[-1])?;
        0
    } else {
        axis_of(int(&axis, -1)?, a.ndim())?
    };
    Ok(sorted(&a, axis).val())
}

pub fn sorted(a: &Array, axis: usize) -> Array {
    typed!(a.dt, X => along::<X, X>(a, axis, |run| {
        let mut v = run.to_vec();
        v.sort_by(order);
        v
    }))
}

pub fn partition(args: Args) -> R {
    // Fully sorted is also partitioned, but in another order than NumPy's.
    let [a, _, axis] = args.bind("partition", ["a", "kth", "axis"], 2)?;
    sort(Args::from([a, given(&axis).cloned().unwrap_or(Val::Int(-1))]))
}

pub fn unique(args: Args) -> R {
    let [a, first, inverse, counts, axis] =
        args.bind("unique", ["ar", "return_index", "return_inverse", "return_counts", "axis"], 1)?;
    let a = arr(&a)?;
    let want = |v: &Val| matches!(v, Val::Bool(true));
    if let Some(x) = given(&axis) {
        let axis = axis_of(py::index_of(x)?, a.ndim())?;
        if axis != 0 || want(&first) || want(&inverse) || want(&counts) {
            return raise(T::NotImplementedError, "unique along another axis");
        }
        let n = a.shape[0];
        return Ok(typed!(a.dt, X => {
            let all = a.get::<X>();
            let w = all.len() / n.max(1);
            let mut rows: Vec<&[X]> = all.chunks(w.max(1)).collect();
            rows.sort_by(|x, y| x.iter().zip(*y).map(|(p, q)| order(p, q)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal));
            rows.dedup();
            let mut shape = a.shape.clone();
            shape[0] = rows.len();
            Array::from_vec(rows.concat(), shape)
        })
        .val());
    }
    typed!(a.dt, X => {
        let all = a.get::<X>();
        let mut at: Vec<usize> = (0..all.len()).collect();
        at.sort_by(|i, j| order(&all[*i], &all[*j]));
        let (mut values, mut firsts, mut inv, mut n): (Vec<X>, Vec<i64>, Vec<i64>, Vec<i64>) = (vec![], vec![], vec![0; all.len()], vec![]);
        for i in at {
            let v = all[i];
            if !values.last().is_some_and(|l| *l == v || l.is_nan() && v.is_nan()) {
                values.push(v);
                firsts.push(i as i64);
                n.push(0);
            }
            inv[i] = values.len() as i64 - 1;
            *n.last_mut().unwrap_or(&mut 0) += 1;
        }
        let k = values.len();
        let mut out = vec![Array::from_vec(values, vec![k]).val()];
        if want(&first) {
            out.push(Array::from_vec(firsts, vec![k]).val());
        }
        if want(&inverse) {
            out.push(Array::from_vec(inv, a.shape.clone()).val());
        }
        if want(&counts) {
            out.push(Array::from_vec(n, vec![k]).val());
        }
        Ok(if out.len() == 1 { out.remove(0) } else { Val::tuple(out) })
    })
}

pub fn bincount(args: Args) -> R {
    let [a, _, least] = args.bind("bincount", ["x", "weights", "minlength"], 1)?;
    let a = arr(&a)?;
    let v = a.get::<i64>();
    if v.iter().any(|v| *v < 0) {
        return raise(T::ValueError, "'list' argument must have no negative elements");
    }
    let mut out = vec![0i64; (v.iter().max().map_or(0, |m| m + 1)).max(int(&least, 0)?) as usize];
    v.iter().for_each(|v| out[*v as usize] += 1);
    let n = out.len();
    Ok(Array::from_vec(out, vec![n]).val())
}

pub fn diff(args: Args) -> R {
    let [a, n, axis, before, after] = args.bind("diff", ["a", "n", "axis", "prepend", "append"], 1)?;
    let mut a = arr(&a)?;
    let axis = axis_of(int(&axis, -1)?, a.ndim())?;
    let mut parts = vec![];
    let one_wide = |v: &Val, a: &Array| -> R<Array> {
        let v = arr(v)?;
        if v.ndim() > 0 {
            return Ok(v);
        }
        let mut shape = a.shape.clone();
        shape[axis] = 1;
        v.broadcast(&shape, false)
    };
    if let Some(v) = given(&before) {
        parts.push(one_wide(v, &a)?);
    }
    parts.push(a.clone());
    if let Some(v) = given(&after) {
        parts.push(one_wide(v, &a)?);
    }
    if parts.len() > 1 {
        a = join(&parts, axis)?;
    }
    for _ in 0..int(&n, 1)? {
        let len = a.shape[axis];
        let (hi, lo) = (a.cut(axis, 1.min(len), len), a.cut(axis, 0, len.saturating_sub(1)));
        a = if a.dt == Dt::Bool {
            compared(Cmp::Ne, &hi, Weak::No, &lo, Weak::No)?
        } else {
            in_type(Two::Sub, &hi, &lo, a.dt)?
        };
    }
    Ok(a.val())
}

fn quantiles(a: &Array, q: &Val, axis: &Val, percent: bool) -> R {
    let q = arr(q)?;
    let folded: Vec<bool> = {
        let axes = axes_arg(axis, a.ndim())?;
        (0..a.ndim()).map(|d| axes.as_ref().is_none_or(|x| x.contains(&d))).collect()
    };
    let (moved, run) = reduce::grouped(a, &folded);
    let rest: Vec<usize> = (0..a.ndim()).filter(|d| !folded[*d]).map(|d| a.shape[d]).collect();
    let dt = if a.dt.is_float() { a.dt } else { Dt::F64 };
    let mut out = vec![];
    let qs = q.get::<f64>();
    for q in qs.iter() {
        let q = if percent { q / 100.0 } else { *q };
        if !(0.0..=1.0).contains(&q) {
            return raise(
                T::ValueError,
                if percent {
                    "Percentiles must be in the range [0, 100]"
                } else {
                    "Quantiles must be in the range [0, 1]"
                },
            );
        }
        for part in moved.get::<f64>().chunks(run.max(1)) {
            let mut v = part.to_vec();
            v.sort_by(order);
            let n = v.len();
            if v[n - 1].is_nan() {
                out.push(f64::NAN);
                continue;
            }
            let at = (n - 1) as f64 * q;
            let (lo, t) = (at.floor(), at - at.floor());
            let (x, y) = (v[lo as usize], v[(lo as usize + 1).min(n - 1)]);
            if dt == Dt::F32 {
                let (x, y, t) = (x as f32, y as f32, t as f32);
                let d = y - x;
                out.push(if t >= 0.5 { y - d * (1.0 - t) } else { x + d * t } as f64);
            } else {
                let d = y - x;
                out.push(if t >= 0.5 { y - d * (1.0 - t) } else { x + d * t });
            }
        }
    }
    let shape = [q.shape.clone(), rest].concat();
    Ok(Array::from_vec(out, shape).as_dt(dt).result())
}

pub fn quantile(args: Args) -> R {
    let [a, q, axis] = args.bind("quantile", ["a", "q", "axis"], 2)?;
    quantiles(&arr(&a)?, &q, &axis, false)
}

pub fn percentile(args: Args) -> R {
    let [a, q, axis] = args.bind("percentile", ["a", "q", "axis"], 2)?;
    quantiles(&arr(&a)?, &q, &axis, true)
}

pub fn median(args: Args) -> R {
    let [a, axis] = args.bind("median", ["a", "axis"], 1)?;
    let a = arr(&a)?;
    let axes = axes_arg(&axis, a.ndim())?;
    let folded: Vec<bool> = (0..a.ndim()).map(|d| axes.as_ref().is_none_or(|x| x.contains(&d))).collect();
    let (moved, run) = reduce::grouped(&a, &folded);
    let rest: Vec<usize> = (0..a.ndim()).filter(|d| !folded[*d]).map(|d| a.shape[d]).collect();
    let dt = if a.dt.is_float() { a.dt } else { Dt::F64 };
    if run == 0 {
        return Ok(Array::from_vec(vec![f64::NAN; product(&rest)], rest).as_dt(dt).result());
    }
    let out: Vec<f64> = moved
        .get::<f64>()
        .chunks(run)
        .map(|part| {
            let mut v = part.to_vec();
            v.sort_by(order);
            let n = v.len();
            if v[n - 1].is_nan() {
                f64::NAN
            } else if n % 2 == 1 {
                v[n / 2]
            } else if dt == Dt::F32 {
                ((v[n / 2 - 1] as f32 + v[n / 2] as f32) / 2.0) as f64
            } else {
                (v[n / 2 - 1] + v[n / 2]) / 2.0
            }
        })
        .collect();
    Ok(Array::from_vec(out, rest).as_dt(dt).result())
}

pub fn average(args: Args) -> R {
    let [a, axis, w] = args.bind("average", ["a", "axis", "weights"], 1)?;
    let a = arr(&a)?;
    let Some(w) = given(&w) else { return reduce::mean_v(&a, &axis, &Val::None, &Val::None) };
    if given(&axis).is_some() {
        return raise(T::NotImplementedError, "average with weights along an axis");
    }
    let w = arr(w)?;
    let dt = if a.dt.is_float() { a.dt.with(w.dt) } else { a.dt.with(w.dt).with(Dt::F64) };
    let all = vec![true; a.ndim()];
    let scale = reduce::fold_axes(Fold::Sum, &w, &vec![true; w.ndim()], Some(dt), false, None)?;
    if scale.first().to::<f64>() == 0.0 {
        return raise(T::ZeroDivisionError, "Weights sum to zero, can't be normalized");
    }
    let s = reduce::fold_axes(Fold::Sum, &in_type(Two::Mul, &a, &w, dt)?, &all, None, false, None)?;
    Ok(in_type(Two::Div, &s, &scale, dt)?.result())
}

/// `round(a, digits)` with NumPy's way through a power of ten.
pub fn round_to(a: &Array, digits: i64) -> R<Array> {
    if !a.dt.is_float() {
        if digits >= 0 {
            return Ok(a.copy());
        }
        let p = Array::from_vec(vec![10f64.powi(-digits as i32)], vec![]);
        let q = one(One::Rint, &in_type(Two::Div, a, &p, Dt::F64)?)?;
        return Ok(in_type(Two::Mul, &q, &p, Dt::F64)?.astype(a.dt));
    }
    if digits == 0 {
        return one(One::Rint, a);
    }
    let p = Array::from_vec(vec![10f64.powi(digits.unsigned_abs() as i32)], vec![]);
    let (first, then) = if digits > 0 { (Two::Mul, Two::Div) } else { (Two::Div, Two::Mul) };
    in_type(then, &one(One::Rint, &in_type(first, a, &p, a.dt)?)?, &p, a.dt)
}

macro_rules! tests {
    ($($f:ident $e:expr),*) => {$(
        pub fn $f(args: Args) -> R {
            let (a, _) = operand(&args.pos[0])?;
            let test: fn(f64) -> bool = $e;
            Ok(typed!(a.dt, X => Array::from_vec(a.get::<X>().iter().map(|v| test(v.f())).collect::<Vec<bool>>(), a.shape.clone())).result())
        }
    )*};
}
tests!(isfinite | v | v.is_finite(), isnan | v | v.is_nan(), isinf | v | v.is_infinite(), logical_not | v | v == 0.0);

pub fn isin(args: Args) -> R {
    let [a, b, _, invert] = args.bind("isin", ["element", "test_elements", "assume_unique", "invert"], 2)?;
    let b = if matches!(b, Val::Set(_)) { return raise(T::NotImplementedError, "isin with a set") } else { arr(&b)? };
    let a = arr(&a)?;
    let dt = a.dt.with(b.dt);
    let not = matches!(invert, Val::Bool(true));
    Ok(typed!(dt, X => {
        let (x, y) = (a.get::<X>(), b.get::<X>());
        let mut y = y.into_owned();
        y.sort_by(order);
        Array::from_vec(x.iter().map(|v| y.binary_search_by(|p| order(p, v)).is_ok_and(|_| !v.is_nan()) != not).collect::<Vec<bool>>(), a.shape.clone())
    })
    .val())
}

pub fn array_equal(args: Args) -> R {
    let (a, b) = (arr(&args.pos[0])?, arr(&args.pos[1])?);
    if a.shape != b.shape {
        return Ok(Val::Bool(false));
    }
    let same = compared(Cmp::Eq, &a, Weak::No, &b, Weak::No)?;
    Ok(Val::Bool(same.get::<bool>().iter().all(|v| *v)))
}

pub fn isclose(args: Args) -> R {
    let [a, b, rel, abs] = args.bind("isclose", ["a", "b", "rtol", "atol"], 2)?;
    let f = |v: &Val, d: f64| given(v).map_or(Ok(d), py::builtins::to_f64);
    let (rel, abs) = (f(&rel, 1e-5)?, f(&abs, 1e-8)?);
    let (a, b) = (arr(&a)?, arr(&b)?);
    let shape = broadcast_shapes(&a.shape, &b.shape)?;
    let (x, y) = (a.broadcast(&shape, false)?, b.broadcast(&shape, false)?);
    let out: Vec<bool> = x
        .get::<f64>()
        .iter()
        .zip(y.get::<f64>().iter())
        .map(|(x, y)| if y.is_finite() { (x - y).abs() <= abs + rel * y.abs() } else { x == y })
        .collect();
    Ok(Array::from_vec(out, shape).result())
}

pub fn allclose(args: Args) -> R {
    let near = arr(&isclose(args)?)?;
    Ok(Val::Bool(near.get::<bool>().iter().all(|v| *v)))
}

pub fn sinc(args: Args) -> R {
    let a = arr(&args.pos[0])?;
    let dt = if a.dt.is_float() { a.dt } else { Dt::F64 };
    macro_rules! at {
        ($t:ident) => {
            Array::from_vec(
                a.get::<$t>()
                    .iter()
                    .map(|x| {
                        let y = std::f64::consts::PI as $t * if *x == 0.0 { 1.0e-20 } else { *x };
                        if *x == 0.0 { 1.0 } else { y.sin() / y }
                    })
                    .collect(),
                a.shape.clone(),
            )
        };
    }
    Ok(if dt == Dt::F64 { at!(f64) } else { at!(f32) }.result())
}

pub fn copyto(args: Args) -> R {
    let Some(a) = args.pos[0].as_native::<Array>() else {
        return raise(T::TypeError, "copyto() argument 1 must be numpy.ndarray");
    };
    a.assign(&arr(&args.pos[1])?)?;
    Ok(Val::None)
}

pub fn outer(args: Args) -> R {
    let (a, b) = (arr(&args.pos[0])?.reshape(&[-1, 1])?, arr(&args.pos[1])?.reshape(&[1, -1])?);
    Ok(two(Two::Mul, &a, Weak::No, &b, Weak::No)?.val())
}

pub fn ix_(args: Args) -> R {
    let n = args.pos.len();
    let mut out = vec![];
    for (d, v) in args.pos.iter().enumerate() {
        let a = arr(v)?;
        let a = if a.dt == Dt::Bool { index::positions(&a).remove(0) } else { a };
        let mut shape = vec![1i64; n];
        shape[d] = -1;
        out.push(a.reshape(&shape)?.val());
    }
    Ok(Val::tuple(out))
}

pub fn unravel_index(args: Args) -> R {
    let (at, shape) = (arr(&args.pos[0])?, sizes(&args.pos[1])?);
    let mut step = product(&shape) as i64;
    let mut out = vec![];
    for n in &shape {
        step /= *n as i64;
        let v: Vec<i64> = at.get::<i64>().iter().map(|i| i / step % *n as i64).collect();
        out.push(Array::from_vec(v, at.shape.clone()).result());
    }
    Ok(Val::tuple(out))
}

pub fn frombuffer(args: Args) -> R {
    let [data, dt, count, offset] = args.bind("frombuffer", ["buffer", "dtype", "count", "offset"], 1)?;
    let dt = dt_arg(&dt)?.unwrap_or(Dt::F64);
    let (count, offset) = (int(&count, -1)?, int(&offset, 0)? as usize);
    let of = |ptr: *const u8, len: usize, write: bool| -> R<Array> {
        if offset > len {
            return raise(
                T::ValueError,
                format!("offset must be non-negative and no greater than buffer length ({len})"),
            );
        }
        let n = if count < 0 {
            if !(len - offset).is_multiple_of(dt.size()) {
                return raise(T::ValueError, "buffer size must be a multiple of element size");
            }
            (len - offset) / dt.size()
        } else {
            count as usize
        };
        if n * dt.size() > len - offset {
            return raise(T::ValueError, "buffer is smaller than requested size");
        }
        Ok(Array::borrow(ptr, len, data.clone(), dt, vec![n], vec![dt.size() as isize], offset, write))
    };
    match &data {
        Val::Bytes(b) => Ok(of(b.as_ptr(), b.len(), false)?.val()),
        // Python forbids that a borrowed bytearray changes its size.
        Val::ByteArray(b) => {
            let (p, n) = (b.borrow().as_ptr(), b.borrow().len());
            Ok(of(p, n, true)?.val())
        }
        v => {
            if let Some(a) = v.as_native::<Array>()
                && a.is_contiguous()
            {
                let mut b = of(a.ptr(), a.size() * a.dt.size(), a.writeable.get())?;
                b.base = Some(data.clone());
                return Ok(b.val());
            }
            let Some(b) = py::buffer(v) else {
                return raise(T::TypeError, format!("a bytes-like object is required, not '{}'", py::type_name(v)));
            };
            let held = Val::bytes(b.into_owned());
            let Val::Bytes(b) = &held else { unreachable!() };
            let mut a = of(b.as_ptr(), b.len(), false)?;
            a.store = Array::borrow(b.as_ptr(), b.len(), held.clone(), dt, vec![], vec![], 0, false).store;
            Ok(a.val())
        }
    }
}

/// `numpy.iinfo`, `numpy.finfo`
struct Info(Dt);

impl Native for Info {
    fn class(&self) -> Rc<py::Class> {
        py::thread_class!("iinfo", "numpy")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        let bits = self.0.size() as u32 * 8;
        Ok(Some(match (&*name.name(), self.0) {
            ("bits", _) => (bits as i64).into(),
            ("dtype", d) => dtype_val(d),
            ("max", Dt::F64) => Val::Float(f64::MAX),
            ("max", Dt::F32) => Val::Float(f32::MAX as f64),
            ("min", Dt::F64) => Val::Float(f64::MIN),
            ("min", Dt::F32) => Val::Float(f32::MIN as f64),
            ("eps", Dt::F64) => crate::scalar::Scalar { dt: Dt::F64, v: f64::EPSILON.val() }.val(),
            ("eps", Dt::F32) => crate::scalar::Scalar { dt: Dt::F32, v: f32::EPSILON.val() }.val(),
            ("max", d) if d.kind() == 'u' => py::big(((1u128 << bits) - 1).into()),
            ("min", d) if d.kind() == 'u' => Val::Int(0),
            ("max", _) => Val::Int(((1i128 << (bits - 1)) - 1) as i64),
            ("min", _) => Val::Int((-(1i128 << (bits - 1))) as i64),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("iinfo({})", self.0.name()))
    }
}

pub fn iinfo(args: Args) -> R {
    let v = &args.pos[0];
    let d = if let Some(a) = v.as_native::<Array>() {
        a.dt
    } else if let Some(s) = v.as_native::<crate::scalar::Scalar>() {
        s.dt
    } else {
        dt_of(v)?
    };
    Ok(Val::native(Info(d)))
}

pub fn issubdtype(args: Args) -> R {
    let class = |v: &Val| -> R<Val> {
        if let Val::Class(c) = v
            && class_dt(c).is_none()
            && &*c.module == "numpy"
        {
            return Ok(v.clone());
        }
        Ok(Val::Class(dt_of(v)?.class()))
    };
    py::issubclass(&class(&args.pos[0])?, &class(&args.pos[1])?).map(Val::Bool)
}

/// `numpy.errstate`: errors of floats never warn here.
struct ErrState;

impl Native for ErrState {
    fn class(&self) -> Rc<py::Class> {
        py::thread_class!("errstate", "numpy")
    }
    fn repr(&self) -> R<String> {
        Ok("<numpy.errstate object at 0x7f0000000000>".into())
    }
}

pub fn errstate(_: Args) -> R {
    Ok(Val::native(ErrState))
}

/// `numpy.ndarray(shape, dtype, buffer)`
pub fn ndarray(args: Args) -> R {
    let [shape, dt, buffer, offset] = args.bind("ndarray", ["shape", "dtype", "buffer", "offset"], 1)?;
    let shape = sizes(&shape)?;
    let dt = dt_arg(&dt)?.unwrap_or(Dt::F64);
    let Some(b) = given(&buffer) else { return Ok(Array::zeros(dt, shape).val()) };
    let n = product(&shape);
    let flat = frombuffer(Args {
        pos: vec![b.clone(), dtype_val(dt), n.into(), int(&offset, 0)?.into()].into(),
        kw: Default::default(),
    });
    let flat = match flat {
        Err(e) if e.is(T::ValueError) => return raise(T::TypeError, "buffer is too small for requested array"),
        f => f?,
    };
    Ok(arr(&flat)?.reshape(&shape.iter().map(|n| *n as i64).collect::<Vec<_>>())?.val())
}

/// `numpy.r_[...]`
struct Rows;

impl Native for Rows {
    fn class(&self) -> Rc<py::Class> {
        py::thread_class!("RClass", "numpy")
    }
    fn getitem(&self, key: &Val) -> R {
        let parts = match key {
            Val::Tuple(t) => t.to_vec(),
            v => vec![v.clone()],
        };
        let all = parts
            .iter()
            .map(|v| match v {
                Val::Slice(s) => arr(&arange(Args::from([
                    given(&s[0]).cloned().unwrap_or(Val::Int(0)),
                    s[1].clone(),
                    given(&s[2]).cloned().unwrap_or(Val::Int(1)),
                ]))?),
                v => {
                    let a = arr(v)?;
                    if a.ndim() == 0 { a.reshape(&[1]) } else { Ok(a) }
                }
            })
            .collect::<R<Vec<_>>>()?;
        Ok(join(&all, 0)?.val())
    }
    fn repr(&self) -> R<String> {
        Ok("<numpy.r_>".into())
    }
}

fn find(name: Sym) -> Option<Val> {
    let n = name.name();
    let scalar = match &*n {
        "bool_" => "bool",
        "float_" | "double" => "float64",
        "single" => "float32",
        "half" => "float16",
        "int_" | "intp" => "int64",
        "uint" => "uint64",
        n => n,
    };
    if let Some(d) = crate::dtype::ALL.iter().find(|d| d.name() == scalar) {
        return Some(Val::Class(d.class()));
    }
    if let Some(u) = ufunc(&n).or_else(|| abstract_class(&n)) {
        return Some(u);
    }
    let op = match &*n {
        "negative" => One::Neg,
        "abs" | "absolute" | "fabs" => One::Abs,
        "invert" | "bitwise_not" => One::Not,
        "sqrt" => One::Sqrt,
        "exp" => One::Exp,
        "log" => One::Log,
        "sin" => One::Sin,
        "cos" => One::Cos,
        "tan" => One::Tan,
        "arcsin" => One::ArcSin,
        "arccos" => One::ArcCos,
        "arctan" => One::ArcTan,
        "floor" => One::Floor,
        "ceil" => One::Ceil,
        "rint" => One::Rint,
        "square" => One::Square,
        "tanh" => One::Tanh,
        _ => return None,
    };
    Some(py::Func::raw(&n, move |args| call_one(op, args)))
}

pub fn array_class() -> Rc<py::Class> {
    thread_local! {
        static CLASS: Rc<py::Class> = {
            let c = py::Class::native("ndarray", "numpy", vec![]);
            c.make.set(Some(|_, args| ndarray(args)));
            c
        };
    }
    CLASS.with(Rc::clone)
}

pub fn count_nonzero(args: Args) -> R {
    let [a, axis] = args.bind("count_nonzero", ["a", "axis"], 1)?;
    reduce::count_nonzero(&arr(&a)?, &axis)
}

pub use crate::linalg::dot;

py::native_module!("numpy"; array, asarray_ as asarray, asarray_ as asanyarray, ascontiguousarray, zeros, empty, ones, full, zeros_like, empty_like, ones_like, full_like, arange, linspace, eye,
    eye as identity, diag, fill_diagonal, concatenate, stack, vstack, hstack, column_stack, append, split, array_split, repeat, tile, roll, flip, rot90, pad, moveaxis, expand_dims, reshape, ravel, squeeze,
    transpose, swapaxes, sum, prod, mean, std, var, max, amax, min, amin, all, any, argmax, argmin, clip, cumsum, round, around, ptp, copy, take, nonzero, argsort, searchsorted, broadcast_to, where_ as where,
    flatnonzero, argwhere, sort, partition, unique, bincount, diff, quantile, percentile, median, average, isfinite, isnan, isinf, logical_not, isin, array_equal, isclose, allclose, sinc, copyto, outer, ix_,
    unravel_index, frombuffer, iinfo, iinfo as finfo, issubdtype, errstate, count_nonzero, dot, diagonal;
    ndarray = Val::Class(array_class()), dtype = Val::Class(dtype_class()), newaxis = Val::None, pi = Val::Float(std::f64::consts::PI), e = Val::Float(std::f64::consts::E), inf = Val::Float(f64::INFINITY),
    nan = Val::Float(f64::NAN), r_ = Val::native(Rows), linalg = crate::linalg::module(), __version__ = "2.5.5".into(),
    => find);
