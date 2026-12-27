//! `a[...]`: views where only slices and numbers are given, copies where
//! arrays choose the elements.

use crate::array::{Array, arr, asarray, broadcast_shapes, product, shape_str};
use crate::dtype::Dt;
use crate::typed;
use py::{R, T, Val, raise};

/// What an index leaves: a view, and for some of its axes the positions.
struct Selected {
    view: Array,
    /// Axis of the view and the positions along it.
    chosen: Vec<(usize, Array)>,
    /// Whether the chosen axes were given next to each other.
    adjacent: bool,
}

fn is_index_array(v: &Val) -> bool {
    matches!(v, Val::List(_))
        || v.as_native::<Array>().is_some_and(|a| a.ndim() > 0 || a.dt == Dt::Bool)
        || matches!(v, Val::Tuple(_) | Val::Range(_))
}

fn select(a: &Array, key: &Val) -> R<Selected> {
    let keys: Vec<Val> = match key {
        Val::Tuple(t) => t.to_vec(),
        k => vec![k.clone()],
    };
    // How many axes each part takes.
    let mut parts: Vec<(Val, Option<Array>)> = vec![];
    let mut used = 0;
    for k in &keys {
        if is_index_array(k) {
            let i = asarray(k, None)?;
            let i = if i.size() == 0 && i.dt == Dt::F64 { i.astype(Dt::I64) } else { i };
            if i.dt.is_float() {
                return raise(T::IndexError, "arrays used as indices must be of integer (or boolean) type");
            }
            used += if i.dt == Dt::Bool { i.ndim() } else { 1 };
            parts.push((Val::Unbound, Some(i)));
        } else {
            used += !matches!(k, Val::None | Val::Ellipsis) as usize;
            parts.push((k.clone(), None));
        }
    }
    if used > a.ndim() {
        return raise(
            T::IndexError,
            format!("too many indices for array: array is {}-dimensional, but {used} were indexed", a.ndim()),
        );
    }
    if !keys.iter().any(|k| matches!(k, Val::Ellipsis)) {
        parts.push((Val::Ellipsis, None));
    }
    let (mut shape, mut strides, mut at) = (vec![], vec![], a.at as isize);
    let mut chosen: Vec<(usize, Array)> = vec![];
    let (mut axis, mut places) = (0, vec![]);
    for (place, (k, i)) in parts.into_iter().enumerate() {
        if let Some(i) = i {
            places.push(place);
            let all = if i.dt == Dt::Bool { nonzero(&i, a, axis)? } else { vec![i] };
            for i in all {
                let n = a.shape[axis];
                let i = i.as_dt(Dt::I64);
                let fixed = i.get::<i64>().iter().map(|v| wrap(*v, n, axis)).collect::<R<Vec<i64>>>()?;
                chosen.push((shape.len(), Array::from_vec(fixed, i.shape.clone())));
                shape.push(n);
                strides.push(a.strides[axis]);
                axis += 1;
            }
            continue;
        }
        match &k {
            Val::None => {
                shape.push(1);
                strides.push(0);
            }
            Val::Ellipsis => {
                for _ in 0..a.ndim() - used {
                    shape.push(a.shape[axis]);
                    strides.push(a.strides[axis]);
                    axis += 1;
                }
            }
            Val::Slice(s) => {
                let (from, n, step) = slice_of(s, a.shape[axis])?;
                if n > 0 {
                    at += from as isize * a.strides[axis];
                }
                shape.push(n);
                strides.push(a.strides[axis] * step as isize);
                axis += 1;
            }
            k => {
                let i = match py::index_of(k) {
                    Ok(i) => i,
                    Err(_) => {
                        return raise(
                            T::IndexError,
                            "only integers, slices (`:`), ellipsis (`...`), numpy.newaxis (`None`) and integer or boolean arrays are valid indices",
                        );
                    }
                };
                at += wrap(i, a.shape[axis], axis)? as isize * a.strides[axis];
                axis += 1;
                // A number beside arrays belongs to them.
                places.push(place);
            }
        }
    }
    let adjacent = places.windows(2).all(|w| w[1] == w[0] + 1);
    let view = a.view(shape, strides, at as usize);
    Ok(Selected { view, chosen, adjacent })
}

/// The first element of a slice, how many there are and the step.
fn slice_of(s: &[Val; 3], n: usize) -> R<(usize, usize, i64)> {
    let (from, to, step) = py::slice_bounds(&s[0], &s[1], &s[2], n)?;
    let count =
        if step > 0 { (to - from + step - 1).div_euclid(step) } else { (from - to - step - 1).div_euclid(-step) }
            .max(0);
    Ok((if count > 0 { from as usize } else { 0 }, count as usize, step))
}

fn wrap(i: i64, n: usize, axis: usize) -> R<i64> {
    let j = if i < 0 { i + n as i64 } else { i };
    if j < 0 || j >= n as i64 {
        return raise(T::IndexError, format!("index {i} is out of bounds for axis {axis} with size {n}"));
    }
    Ok(j)
}

/// The positions of the true elements, one array for each axis of `mask`.
fn nonzero(mask: &Array, a: &Array, axis: usize) -> R<Vec<Array>> {
    for (d, n) in mask.shape.iter().enumerate() {
        if *n != a.shape[axis + d] {
            return raise(
                T::IndexError,
                format!(
                    "boolean index did not match indexed array along axis {}; size of axis is {} but size of corresponding boolean axis is {n}",
                    axis + d,
                    a.shape[axis + d]
                ),
            );
        }
    }
    Ok(positions(mask))
}

/// `nonzero(a)`
pub fn positions(a: &Array) -> Vec<Array> {
    let flat: Vec<usize> = typed!(a.dt, X => a.get::<X>().iter().enumerate().filter(|(_, v)| **v != X::default()).map(|(i, _)| i).collect());
    let mut out = vec![];
    let mut step = product(&a.shape).max(1);
    for n in &a.shape {
        step /= (*n).max(1);
        out.push(Array::from_vec(flat.iter().map(|i| (i / step % n) as i64).collect::<Vec<_>>(), vec![flat.len()]));
    }
    out
}

/// The byte offsets of the elements that an index with arrays chooses, and
/// the shape of the result.
fn offsets(s: &Selected) -> R<(Vec<isize>, Vec<usize>)> {
    let mut shape = vec![];
    for (_, i) in &s.chosen {
        shape = match broadcast_shapes(&shape, &i.shape) {
            Ok(s) => s,
            Err(_) => {
                let all: Vec<_> = s.chosen.iter().map(|c| shape_str(&c.1.shape)).collect();
                return raise(
                    T::IndexError,
                    format!(
                        "shape mismatch: indexing arrays could not be broadcast together with shapes {} ",
                        all.join(" ")
                    ),
                );
            }
        };
    }
    let mut moved = vec![0isize; product(&shape)];
    for (axis, i) in &s.chosen {
        let i = i.broadcast(&shape, false)?;
        for (m, v) in moved.iter_mut().zip(i.get::<i64>().iter()) {
            *m += *v as isize * s.view.strides[*axis];
        }
    }
    let rest: Vec<usize> = (0..s.view.ndim()).filter(|d| !s.chosen.iter().any(|c| c.0 == *d)).collect();
    // The chosen elements come first unless their axes were together.
    let before = if s.adjacent { rest.iter().filter(|d| **d < s.chosen[0].0).count() } else { 0 };
    let (front, back) = rest.split_at(before);
    let walk = |axes: &[usize]| -> Vec<isize> {
        let mut out = vec![0isize];
        for d in axes {
            out = out
                .iter()
                .flat_map(|o| (0..s.view.shape[*d] as isize).map(move |i| o + i * s.view.strides[*d]))
                .collect();
        }
        out
    };
    let (front_at, back_at) = (walk(front), walk(back));
    let mut out = Vec::with_capacity(front_at.len() * moved.len() * back_at.len());
    for f in &front_at {
        for m in &moved {
            out.extend(back_at.iter().map(|b| s.view.at as isize + f + m + b));
        }
    }
    let of = |axes: &[usize]| axes.iter().map(|d| s.view.shape[*d]).collect::<Vec<_>>();
    Ok((out, [of(front), shape, of(back)].concat()))
}

pub fn get(a: &Array, key: &Val) -> R {
    if let Val::Int(i) = key
        && a.ndim() > 0
    {
        return Ok(a.at_first(wrap(*i, a.shape[0], 0)? as usize).result());
    }
    let s = select(a, key)?;
    if s.chosen.is_empty() {
        // `a[...]` stays an array also without axes.
        let whole = matches!(key, Val::Ellipsis)
            || matches!(key, Val::Tuple(t) if t.iter().any(|k| matches!(k, Val::Ellipsis)));
        return Ok(if whole { s.view.val() } else { s.view.result() });
    }
    // One mask for the whole array is the usual case.
    let (at, shape) = offsets(&s)?;
    Ok(typed!(a.dt, X => {
        let base = s.view.ptr() as *const u8;
        let origin = s.view.at as isize;
        Array::from_vec(at.iter().map(|o| unsafe { (base.offset(o - origin) as *const X).read_unaligned() }).collect::<Vec<X>>(), shape)
    })
    .val())
}

pub fn set(a: &Array, key: &Val, value: &Val) -> R<()> {
    let v = match value.as_native::<Array>() {
        Some(v) => v.clone(),
        None => {
            if let (Val::Int(i), true) = (value, a.dt.is_int()) {
                crate::ops::fits(*i as i128, a.dt)?;
            }
            arr(value)?
        }
    };
    let s = select(a, key)?;
    if s.chosen.is_empty() {
        return s.view.assign(&v);
    }
    if !a.writeable.get() {
        return raise(T::ValueError, "assignment destination is read-only");
    }
    let (at, shape) = offsets(&s)?;
    let v = if v.size() == 1 {
        v
    } else {
        match v.broadcast(&shape, true) {
            Ok(v) => v,
            Err(_) if a.ndim() == 1 && matches!(key.as_native::<Array>(), Some(k) if k.dt == Dt::Bool) => {
                return raise(
                    T::ValueError,
                    format!(
                        "NumPy boolean array indexing assignment cannot assign {} input values to the {} output values where the mask is true",
                        v.size(),
                        at.len()
                    ),
                );
            }
            Err(_) => {
                return raise(
                    T::ValueError,
                    format!(
                        "shape mismatch: value array of shape {} could not be broadcast to indexing result of shape {}",
                        shape_str(&v.shape),
                        shape_str(&shape)
                    ),
                );
            }
        }
    };
    typed!(a.dt, X => {
        let values = v.as_dt(a.dt);
        let values = values.get::<X>();
        let base = s.view.ptr();
        let origin = s.view.at as isize;
        for (k, o) in at.iter().enumerate() {
            unsafe { (base.offset(o - origin) as *mut X).write_unaligned(values[if values.len() == 1 { 0 } else { k }]) };
        }
    });
    Ok(())
}
