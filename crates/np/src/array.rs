//! `ndarray`: a view of elements that views may share.

use crate::dtype::{Dt, Dtype, Elem, N, cast};
use crate::scalar::Scalar;
use crate::typed;
use py::{Args, It, R, T, Val, raise};
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

/// Memory with an owner. Arrays write through the pointer, as NumPy's do.
pub struct Store {
    ptr: *mut u8,
    len: usize,
    _owner: Box<dyn std::any::Any>,
}

#[derive(Clone)]
pub struct Array {
    pub store: Rc<Store>,
    pub dt: Dt,
    pub shape: Vec<usize>,
    /// In bytes.
    pub strides: Vec<isize>,
    pub at: usize,
    pub writeable: Cell<bool>,
    /// What the memory was borrowed from.
    pub base: Option<Val>,
}

pub fn contiguous_strides(shape: &[usize], size: usize) -> Vec<isize> {
    let mut out = vec![0; shape.len()];
    let mut step = size as isize;
    for (s, n) in out.iter_mut().zip(shape).rev() {
        *s = step;
        step *= *n as isize;
    }
    out
}

pub fn product(shape: &[usize]) -> usize {
    shape.iter().product()
}

impl Array {
    pub fn from_vec<X: Elem>(mut v: Vec<X>, shape: Vec<usize>) -> Array {
        debug_assert_eq!(v.len(), product(&shape));
        let (ptr, len) = (v.as_mut_ptr() as *mut u8, v.len() * size_of::<X>());
        let strides = contiguous_strides(&shape, X::DT.size());
        Array {
            store: Rc::new(Store { ptr, len, _owner: Box::new(v) }),
            dt: X::DT,
            shape,
            strides,
            at: 0,
            writeable: Cell::new(true),
            base: None,
        }
    }

    pub fn zeros(dt: Dt, shape: Vec<usize>) -> Array {
        let n = product(&shape);
        typed!(dt, X => Array::from_vec(vec![X::default(); n], shape))
    }

    /// Elements in the memory of a buffer, which is not copied.
    pub fn borrow(
        ptr: *const u8,
        len: usize,
        owner: Val,
        dt: Dt,
        shape: Vec<usize>,
        strides: Vec<isize>,
        at: usize,
        writeable: bool,
    ) -> Array {
        let store = Rc::new(Store { ptr: ptr as *mut u8, len, _owner: Box::new(owner.clone()) });
        Array { store, dt, shape, strides, at, writeable: Cell::new(writeable), base: Some(owner) }
    }

    pub fn ndim(&self) -> usize {
        self.shape.len()
    }

    pub fn size(&self) -> usize {
        product(&self.shape)
    }

    pub fn ptr(&self) -> *mut u8 {
        unsafe { self.store.ptr.add(self.at) }
    }

    pub fn is_contiguous(&self) -> bool {
        let mut step = self.dt.size() as isize;
        if self.size() == 0 {
            return true;
        }
        for (s, n) in self.strides.iter().zip(&self.shape).rev() {
            if *n != 1 {
                if *s != step {
                    return false;
                }
                step *= *n as isize;
            }
        }
        true
    }

    pub fn is_f_contiguous(&self) -> bool {
        self.transposed().is_contiguous()
    }

    pub fn view(&self, shape: Vec<usize>, strides: Vec<isize>, at: usize) -> Array {
        Array {
            store: self.store.clone(),
            dt: self.dt,
            shape,
            strides,
            at,
            writeable: self.writeable.clone(),
            base: self.base.clone(),
        }
    }

    pub fn transposed(&self) -> Array {
        self.view(self.shape.iter().rev().copied().collect(), self.strides.iter().rev().copied().collect(), self.at)
    }

    pub fn permuted(&self, axes: &[usize]) -> Array {
        self.view(
            axes.iter().map(|a| self.shape[*a]).collect(),
            axes.iter().map(|a| self.strides[*a]).collect(),
            self.at,
        )
    }

    /// Calls `f` with the byte offset of each run along the last axis, its
    /// length and its stride, in C order.
    pub fn runs(&self, mut f: impl FnMut(isize, usize, isize)) {
        if self.size() == 0 {
            return;
        }
        let Some((n, outer)) = self.shape.split_last() else { return f(self.at as isize, 1, 0) };
        let stride = self.strides[outer.len()];
        let mut index = vec![0; outer.len()];
        let mut at = self.at as isize;
        loop {
            f(at, *n, stride);
            let mut d = outer.len();
            loop {
                if d == 0 {
                    return;
                }
                d -= 1;
                index[d] += 1;
                at += self.strides[d];
                if index[d] < outer[d] {
                    break;
                }
                at -= self.strides[d] * outer[d] as isize;
                index[d] = 0;
            }
        }
    }

    fn check(&self) {
        // Views are made within their store, so this holds by construction.
        debug_assert!(self.size() == 0 || self.at + self.dt.size() <= self.store.len);
    }

    /// The elements as they are stored, in C order.
    fn gather<X: Elem>(&self) -> Vec<X> {
        self.check();
        let mut out = Vec::with_capacity(self.size());
        let base = self.store.ptr;
        self.runs(|at, n, stride| unsafe {
            let p = base.offset(at);
            if stride == size_of::<X>() as isize && p as usize % align_of::<X>() == 0 {
                out.extend_from_slice(std::slice::from_raw_parts(p as *const X, n));
            } else {
                out.extend((0..n as isize).map(|i| (p.offset(i * stride) as *const X).read_unaligned()));
            }
        });
        out
    }

    /// The elements in C order as `X`, without a copy where possible.
    pub fn get<X: Elem>(&self) -> Cow<'_, [X]> {
        if X::DT == self.dt {
            let p = self.ptr();
            if self.is_contiguous() && p as usize % align_of::<X>() == 0 {
                self.check();
                let n = self.size();
                return Cow::Borrowed(if n == 0 {
                    &[]
                } else {
                    unsafe { std::slice::from_raw_parts(p as *const X, n) }
                });
            }
            return Cow::Owned(self.gather());
        }
        Cow::Owned(typed!(self.dt, Y => self.get::<Y>().iter().map(|v| cast(*v)).collect()))
    }

    /// Writes elements in C order; one element fills the array.
    pub fn put<X: Elem>(&self, values: &[X]) {
        self.check();
        let base = self.store.ptr;
        typed!(self.dt, Y => {
            let mut k = 0;
            let one = values.len() == 1;
            self.runs(|at, n, stride| unsafe {
                let p = base.offset(at);
                for i in 0..n {
                    let v: Y = cast(values[if one { 0 } else { k + i }]);
                    (p.offset(i as isize * stride) as *mut Y).write_unaligned(v);
                }
                k += n;
            });
        })
    }

    pub fn assign(&self, value: &Array) -> R<()> {
        if !self.writeable.get() {
            return raise(T::ValueError, "assignment destination is read-only");
        }
        let v = if value.size() == 1 && value.ndim() <= self.ndim() {
            value.clone()
        } else {
            value.broadcast(&self.shape, true)?
        };
        // The source may be the same memory.
        let v = if Rc::ptr_eq(&v.store, &self.store) { v.copy() } else { v };
        typed!(v.dt, X => self.put::<X>(&v.get::<X>()));
        Ok(())
    }

    pub fn copy(&self) -> Array {
        typed!(self.dt, X => Array::from_vec(self.get::<X>().into_owned(), self.shape.clone()))
    }

    pub fn copy_f(&self) -> Array {
        self.transposed().copy().transposed()
    }

    pub fn astype(&self, dt: Dt) -> Array {
        typed!(dt, X => Array::from_vec(self.get::<X>().into_owned(), self.shape.clone()))
    }

    pub fn as_dt(&self, dt: Dt) -> Array {
        if dt == self.dt { self.clone() } else { self.astype(dt) }
    }

    /// A view with C order, or a copy.
    pub fn contiguous(&self) -> Array {
        if self.is_contiguous() { self.clone() } else { self.copy() }
    }

    pub fn broadcast(&self, shape: &[usize], assign: bool) -> R<Array> {
        let fail = || {
            let (a, b) = (shape_str(&self.shape), shape_str(shape));
            if assign {
                raise(T::ValueError, format!("could not broadcast input array from shape {a} into shape {b}"))
            } else {
                raise(T::ValueError, format!("operands could not be broadcast together with shapes {a} {b} "))
            }
        };
        let mut own = (&self.shape[..], &self.strides[..]);
        // Leading ones may be dropped in assignments.
        while assign && own.0.len() > shape.len() && own.0[0] == 1 {
            own = (&own.0[1..], &own.1[1..]);
        }
        if own.0.len() > shape.len() {
            return fail();
        }
        let skip = shape.len() - own.0.len();
        let mut strides = vec![0; shape.len()];
        for (i, (n, s)) in own.0.iter().zip(own.1).enumerate() {
            if *n == shape[skip + i] {
                strides[skip + i] = *s;
            } else if *n != 1 {
                return fail();
            }
        }
        Ok(self.view(shape.to_vec(), strides, self.at))
    }

    pub fn reshape(&self, shape: &[i64]) -> R<Array> {
        let n = self.size();
        let known: i64 = shape.iter().filter(|s| **s >= 0).product();
        let bad = || {
            raise(T::ValueError, {
                // The message leaves out unknown lengths at the front.
                let known: Vec<String> = shape
                    .iter()
                    .skip_while(|s| **s < 0)
                    .map(|s| if *s < 0 { "newaxis".into() } else { s.to_string() })
                    .collect();
                let comma = if shape.len() == 1 && known.len() == 1 { "," } else { "" };
                format!("cannot reshape array of size {n} into shape ({}{comma})", known.join(","))
            })
        };
        let unknown = shape.iter().filter(|s| **s < 0).count();
        if unknown > 1 {
            return raise(T::ValueError, "can only specify one unknown dimension");
        }
        if unknown == 1 && (known == 0 || n as i64 % known != 0) || unknown == 0 && known != n as i64 {
            return bad();
        }
        let shape: Vec<usize> = shape.iter().map(|s| if *s < 0 { n / known as usize } else { *s as usize }).collect();
        if let Some(strides) = self.reshaped_strides(&shape) {
            return Ok(self.view(shape, strides, self.at));
        }
        let c = self.copy();
        let strides = contiguous_strides(&shape, self.dt.size());
        Ok(c.view(shape, strides, 0))
    }

    /// The strides of a view with another shape, if one is possible.
    fn reshaped_strides(&self, shape: &[usize]) -> Option<Vec<isize>> {
        if self.is_contiguous() {
            return Some(contiguous_strides(shape, self.dt.size()));
        }
        let old: Vec<(usize, isize)> =
            self.shape.iter().copied().zip(self.strides.iter().copied()).filter(|d| d.0 != 1).collect();
        let mut out = vec![0; shape.len()];
        let (mut i, mut j) = (0, 0);
        while i < old.len() {
            let (mut from, mut to) = (old[i].0, 1);
            let (i0, j0) = (i, j);
            i += 1;
            while j < shape.len() && to < from || j == j0 {
                to *= *shape.get(j)?;
                j += 1;
            }
            while from < to {
                from *= old.get(i)?.0;
                i += 1;
            }
            if from != to {
                return None;
            }
            for k in i0..i - 1 {
                if old[k].1 != old[k + 1].1 * old[k + 1].0 as isize {
                    return None;
                }
            }
            let mut step = old[i - 1].1;
            for k in (j0..j).rev() {
                out[k] = step;
                step *= shape[k] as isize;
            }
        }
        Some(out)
    }

    pub fn item(&self, at: isize) -> N {
        typed!(self.dt, X => unsafe { (self.store.ptr.offset(at) as *const X).read_unaligned() }.val())
    }

    pub fn first(&self) -> N {
        self.item(self.at as isize)
    }

    /// The value an operation gives: a scalar where no axis is left.
    pub fn result(self) -> Val {
        if self.shape.is_empty() { Scalar { dt: self.dt, v: self.first() }.val() } else { Val::native(self) }
    }

    pub fn val(self) -> Val {
        Val::native(self)
    }

    pub fn tolist(&self) -> Val {
        fn level(a: &Array, all: &mut std::vec::IntoIter<Val>, d: usize) -> Val {
            if d == a.ndim() {
                return all.next().unwrap_or_default();
            }
            Val::list((0..a.shape[d]).map(|_| level(a, all, d + 1)).collect())
        }
        let all: Vec<Val> = typed!(self.dt, X => self.get::<X>().iter().map(|v| v.val().plain()).collect());
        level(self, &mut all.into_iter(), 0)
    }

    pub fn bytes(&self) -> Vec<u8> {
        typed!(self.dt, X => {
            let v = self.get::<X>();
            unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, size_of_val(&*v)) }.to_vec()
        })
    }

    pub fn iter(&self) -> R<It> {
        if self.ndim() == 0 {
            return raise(T::TypeError, "iteration over a 0-d array");
        }
        let (a, mut i) = (self.clone(), 0);
        Ok(It::Fn(Box::new(move || {
            if i >= a.shape[0] {
                return Ok(None);
            }
            i += 1;
            Ok(Some(a.at_first(i - 1).result()))
        })))
    }

    /// `a[i]` along the first axis.
    pub fn at_first(&self, i: usize) -> Array {
        self.view(
            self.shape[1..].to_vec(),
            self.strides[1..].to_vec(),
            (self.at as isize + self.strides[0] * i as isize) as usize,
        )
    }

    /// `a[..., from:to, ...]`
    pub fn cut(&self, axis: usize, from: usize, to: usize) -> Array {
        let mut a = self.clone();
        a.at = (a.at as isize + a.strides[axis] * from as isize) as usize;
        a.shape[axis] = to - from;
        if a.size() == 0 {
            a.at = self.at;
        }
        a
    }
}

pub fn shape_str<X: std::fmt::Display>(shape: &[X]) -> String {
    match shape {
        [n] => format!("({n},)"),
        all => format!("({})", all.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")),
    }
}

/// The shape that both can be broadcast to.
pub fn broadcast_shapes(a: &[usize], b: &[usize]) -> R<Vec<usize>> {
    let n = a.len().max(b.len());
    let at = |s: &[usize], i: usize| if i + s.len() >= n { s[i + s.len() - n] } else { 1 };
    (0..n)
        .map(|i| match (at(a, i), at(b, i)) {
            (x, y) if x == y || y == 1 => Ok(x),
            (1, y) => Ok(y),
            _ => raise(
                T::ValueError,
                format!("operands could not be broadcast together with shapes {} {} ", shape_str(a), shape_str(b)),
            ),
        })
        .collect()
}

/// Whether a plain Python number takes the type of what it meets.
#[derive(Clone, Copy, PartialEq)]
pub enum Weak {
    No,
    Int,
    Float,
}

/// Any operand as an array.
pub fn operand(v: &Val) -> R<(Array, Weak)> {
    if let Some(a) = v.as_native::<Array>() {
        return Ok((a.clone(), Weak::No));
    }
    if let Some(s) = v.as_native::<Scalar>() {
        return Ok((s.array(), Weak::No));
    }
    Ok(match v {
        Val::Int(i) => (Array::from_vec(vec![*i], vec![]), Weak::Int),
        Val::Float(f) => (Array::from_vec(vec![*f], vec![]), Weak::Float),
        Val::Bool(b) => (Array::from_vec(vec![*b], vec![]), Weak::No),
        v => (asarray(v, None)?, Weak::No),
    })
}

pub fn arr(v: &Val) -> R<Array> {
    match v.as_native::<Array>() {
        Some(a) => Ok(a.clone()),
        None => asarray(v, None),
    }
}

/// `asarray`: arrays stay as they are if the type fits.
pub fn asarray(v: &Val, dt: Option<Dt>) -> R<Array> {
    if let Some(a) = v.as_native::<Array>() {
        return Ok(a.as_dt(dt.unwrap_or(a.dt)));
    }
    if let Some(s) = v.as_native::<Scalar>() {
        return Ok(s.array().as_dt(dt.unwrap_or(s.dt)));
    }
    let deep = matches!(v, Val::List(_) | Val::Tuple(_));
    if !deep && let Some(a) = from_interface(v)? {
        return Ok(a.as_dt(dt.unwrap_or(a.dt)));
    }
    if let Val::Native(n) = v
        && let Some((data, 'B')) = n.buffer()
    {
        let a = Array::from_vec(data.into_owned(), vec![n.len().transpose()?.unwrap_or(0)]);
        return Ok(a.as_dt(dt.unwrap_or(a.dt)));
    }
    let mut shape = vec![];
    measure(v, 0, &mut shape)?;
    let mut leaves = vec![];
    let mut kind = None;
    collect(v, 0, &shape, &mut leaves, &mut kind)?;
    let found = kind.unwrap_or(Dt::F64);
    let dt = dt.unwrap_or(found);
    let n = product(&shape);
    if leaves.len() != n {
        return raise(
            T::ValueError,
            "setting an array element with a sequence. The requested array has an inhomogeneous shape",
        );
    }
    // Text can be read as numbers, but only on request.
    Ok(typed!(dt, X => Array::from_vec(leaves.iter().map(|v| v.to::<X>()).collect(), shape)))
}

/// Images and the like describe their memory in `__array_interface__`.
fn from_interface(v: &Val) -> R<Option<Array>> {
    if !matches!(v, Val::Native(_) | Val::Obj(_)) {
        return Ok(None);
    }
    let name = py::Sym::new("__array_interface__");
    if !py::has_attr(v, name)? {
        return Ok(None);
    }
    let d = py::attr(v, name)?;
    let shape: Vec<usize> = py::to_vec(&py::getitem(&d, &"shape".into())?)?
        .iter()
        .map(|n| Ok(py::index_of(n)? as usize))
        .collect::<R<_>>()?;
    let dt = crate::dtype::dt_of(&py::getitem(&d, &"typestr".into())?)?;
    let data = py::getitem(&d, &"data".into())?;
    let Val::Bytes(b) = &data else { return raise(T::TypeError, "the array interface gives no bytes") };
    let strides = contiguous_strides(&shape, dt.size());
    let (ptr, len) = (b.as_ptr(), b.len());
    if len < product(&shape) * dt.size() {
        return raise(T::ValueError, "buffer is smaller than requested size");
    }
    Ok(Some(Array::borrow(ptr, len, data.clone(), dt, shape, strides, 0, false)))
}

fn items(v: &Val) -> R<Option<Vec<Val>>> {
    Ok(match v {
        Val::List(_) | Val::Tuple(_) | Val::Range(_) => Some(py::to_vec(v)?),
        Val::Obj(o) if o.cls.payload.get() == Some(T::Tuple) || o.cls.payload.get() == Some(T::List) => {
            Some(py::to_vec(&v.plain())?)
        }
        Val::Native(n)
            if v.as_native::<Scalar>().is_none() && v.as_native::<Array>().is_none() && n.len().is_some() =>
        {
            Some(py::to_vec(v)?)
        }
        _ => None,
    })
}

fn measure(v: &Val, d: usize, shape: &mut Vec<usize>) -> R<()> {
    if let Some(a) = v.as_native::<Array>() {
        shape.extend(&a.shape);
        return Ok(());
    }
    if d > 60 {
        return raise(
            T::ValueError,
            "setting an array element with a sequence. The requested array would exceed the maximum number of dimension of 64.",
        );
    }
    if let Some(all) = items(v)? {
        shape.push(all.len());
        if let Some(first) = all.first() {
            measure(first, d + 1, shape)?;
        }
    }
    Ok(())
}

fn collect(v: &Val, d: usize, shape: &[usize], out: &mut Vec<N>, kind: &mut Option<Dt>) -> R<()> {
    let ragged = |d: usize| {
        raise(
            T::ValueError,
            format!(
                "setting an array element with a sequence. The requested array has an inhomogeneous shape after {d} dimensions. The detected shape was {} + inhomogeneous part.",
                shape_str(&shape[..d]).replace(',', ", ").replace(", )", ",)")
            ),
        )
    };
    let mut meet = |dt: Dt| *kind = Some(kind.map_or(dt, |k| k.with(dt)));
    if let Some(a) = v.as_native::<Array>() {
        if a.shape != shape[d..] {
            return ragged(d);
        }
        meet(a.dt);
        typed!(a.dt, X => out.extend(a.get::<X>().iter().map(|v| v.val())));
        return Ok(());
    }
    if let Some(all) = items(v)? {
        if d >= shape.len() || all.len() != shape[d] {
            return ragged(d.min(shape.len()));
        }
        for x in &all {
            collect(x, d + 1, shape, out, kind)?;
        }
        return Ok(());
    }
    if d != shape.len() {
        return ragged(d);
    }
    let (n, dt) = number(v)?;
    meet(dt);
    out.push(n);
    Ok(())
}

/// One number and the type NumPy gives it.
pub fn number(v: &Val) -> R<(N, Dt)> {
    if let Some(s) = v.as_native::<Scalar>() {
        return Ok((s.v, s.dt));
    }
    if let Some(a) = v.as_native::<Array>()
        && a.size() == 1
    {
        return Ok((a.first(), a.dt));
    }
    Ok(match v {
        Val::Int(i) => (N::I(*i), Dt::I64),
        Val::Float(f) => (N::F(*f), Dt::F64),
        Val::Bool(b) => (N::B(*b), Dt::Bool),
        Val::Big(b) => match u64::try_from(&**b) {
            Ok(u) => (N::U(u), Dt::U64),
            Err(_) => return raise(T::OverflowError, "Python int too large to convert to C long"),
        },
        Val::Obj(o) if o.cls.payload.get().is_some() => number(&v.plain())?,
        Val::None => return raise(T::TypeError, "float() argument must be a string or a real number, not 'NoneType'"),
        v => (N::F(py::builtins::to_f64(&py::builtins::float(v)?)?), Dt::F64),
    })
}

pub fn dtype_val(dt: Dt) -> Val {
    Val::native(Dtype(dt))
}

pub fn shape_val(shape: &[usize]) -> Val {
    Val::tuple(shape.iter().map(|n| Val::from(*n)).collect::<Vec<_>>())
}

/// The shape in an argument: a number or a sequence.
pub fn shape_arg(v: &Val) -> R<Vec<i64>> {
    match v {
        Val::List(_) | Val::Tuple(_) => py::to_vec(v)?.iter().map(py::index_of).collect(),
        v => Ok(vec![py::index_of(v)?]),
    }
}

pub fn sizes(v: &Val) -> R<Vec<usize>> {
    shape_arg(v)?
        .into_iter()
        .map(|n| usize::try_from(n).or_else(|_| raise(T::ValueError, "negative dimensions are not allowed")))
        .collect()
}

pub fn given(v: &Val) -> Option<&Val> {
    (!matches!(v, Val::Unbound | Val::None)).then_some(v)
}

pub fn axis_of(axis: i64, ndim: usize) -> R<usize> {
    let a = if axis < 0 { axis + ndim as i64 } else { axis };
    if a < 0 || a >= ndim as i64 {
        return Err(py::exc(T::ValueError, format!("axis {axis} is out of bounds for array of dimension {ndim}")));
    }
    Ok(a as usize)
}

/// The axes in an argument, `None` for all.
pub fn axes_arg(v: &Val, ndim: usize) -> R<Option<Vec<usize>>> {
    match given(v) {
        None => Ok(None),
        Some(Val::Tuple(t)) => t.iter().map(|a| axis_of(py::index_of(a)?, ndim)).collect::<R<Vec<_>>>().map(Some),
        Some(v) => Ok(Some(vec![axis_of(py::index_of(v)?, ndim)?])),
    }
}

pub fn args_of(args: &Args) -> &[Val] {
    &args.pos
}
