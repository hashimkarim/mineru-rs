//! What arrays can do: attributes, methods and operators.

use crate::array::*;
use crate::dtype::{Dt, Elem, dt_of};
use crate::funcs::{along, array_class, order, round_to};
use crate::index;
use crate::ops::{self, Two};
use crate::reduce::{self, Fold};
use crate::typed;
use py::{Args, Class, Cmp, It, Native, Op, R, Sym, T, Val, raise};
use std::rc::Rc;

/// `a.flags`
struct Flags(Array);

impl Native for Flags {
    fn class(&self) -> Rc<Class> {
        py::thread_class!("flagsobj", "numpy")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(Some(Val::Bool(match &*name.name() {
            "c_contiguous" | "contiguous" => self.0.is_contiguous(),
            "f_contiguous" => self.0.is_f_contiguous(),
            "writeable" => self.0.writeable.get(),
            "owndata" => self.0.base.is_none(),
            "aligned" => true,
            _ => return Ok(None),
        })))
    }
    fn getitem(&self, key: &Val) -> R {
        let k = py::str(key)?.to_lowercase();
        self.getattr(key, Sym::new(&k))?.ok_or_else(|| py::exc(T::KeyError, "Unknown flag"))
    }
    fn repr(&self) -> R<String> {
        Ok("<flags>".into())
    }
}

impl Native for Array {
    fn class(&self) -> Rc<Class> {
        array_class()
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(Some(match &*name.name() {
            "shape" => shape_val(&self.shape),
            "dtype" => dtype_val(self.dt),
            "ndim" => self.ndim().into(),
            "size" => self.size().into(),
            "itemsize" => self.dt.size().into(),
            "nbytes" => (self.size() * self.dt.size()).into(),
            "T" => self.transposed().val(),
            "real" => self.clone().val(),
            "strides" => Val::tuple(self.strides.iter().map(|s| Val::Int(*s as i64)).collect::<Vec<_>>()),
            "flags" => Val::native(Flags(self.clone())),
            "base" => self.base.clone().unwrap_or(Val::None),
            "flat" => self.reshape(&[-1])?.val(),
            "data" => py::io::memoryview(&Val::bytes(self.bytes()))?,
            "__array_interface__" => {
                let mut d = py::Dict::new();
                d.insert("shape".into(), shape_val(&self.shape))?;
                d.insert("typestr".into(), self.dt.typestr().into())?;
                d.insert("data".into(), Val::bytes(self.bytes()))?;
                d.insert("version".into(), Val::Int(3))?;
                Val::dict(d)
            }
            _ => return Ok(None),
        }))
    }
    fn setattr(&self, name: Sym, value: Val) -> R<bool> {
        if &*name.name() == "shape" {
            return raise(T::NotImplementedError, format!("setting the shape to {}", &*py::repr(&value)?));
        }
        Ok(false)
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        call(this, self, name, args)
    }
    fn methods(&self) -> &'static [&'static str] {
        &[
            "all",
            "any",
            "argmax",
            "argmin",
            "argsort",
            "astype",
            "clip",
            "copy",
            "cumsum",
            "diagonal",
            "dot",
            "fill",
            "flatten",
            "item",
            "max",
            "mean",
            "min",
            "nonzero",
            "prod",
            "ptp",
            "ravel",
            "repeat",
            "reshape",
            "round",
            "searchsorted",
            "setflags",
            "sort",
            "squeeze",
            "std",
            "sum",
            "swapaxes",
            "take",
            "tobytes",
            "tolist",
            "transpose",
            "var",
            "view",
        ]
    }
    fn len(&self) -> Option<R<usize>> {
        Some(match self.shape.first() {
            Some(n) => Ok(*n),
            None => raise(T::TypeError, "len() of unsized object"),
        })
    }
    fn buffer(&self) -> Option<(std::borrow::Cow<'_, [u8]>, char)> {
        let c = self.dt.char();
        if self.is_contiguous() {
            let n = self.size() * self.dt.size();
            return Some((
                if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(self.ptr(), n) } }.into(),
                c,
            ));
        }
        Some((self.bytes().into(), c))
    }
    fn truthy(&self) -> R<bool> {
        match self.size() {
            1 => Ok(self.first().to::<bool>()),
            0 => raise(
                T::ValueError,
                "The truth value of an empty array is ambiguous. Use `array.size > 0` to check that an array is not empty.",
            ),
            _ => raise(
                T::ValueError,
                "The truth value of an array with more than one element is ambiguous. Use a.any() or a.all()",
            ),
        }
    }
    fn getitem(&self, key: &Val) -> R {
        index::get(self, key)
    }
    fn setitem(&self, key: &Val, value: Val) -> R<()> {
        index::set(self, key, &value)
    }
    fn contains(&self, _: &Val, item: &Val) -> R<bool> {
        let (b, w) = operand(item)?;
        Ok(ops::compared(Cmp::Eq, self, Weak::No, &b, w)?.get::<bool>().iter().any(|v| *v))
    }
    fn iter(&self, _: &Val) -> R<It> {
        Array::iter(self)
    }
    fn eq(&self, this: &Val, other: &Val) -> R<Option<Val>> {
        ops::compare(Cmp::Eq, this, other)
    }
    fn compare(&self, this: &Val, op: Cmp, other: &Val) -> R<Option<Val>> {
        ops::compare(op, this, other)
    }
    fn hash(&self) -> R<Option<i64>> {
        raise(T::TypeError, "unhashable type: 'numpy.ndarray'")
    }
    fn binary(&self, this: &Val, op: Op, other: &Val, reflected: bool) -> R<Option<Val>> {
        let (a, b) = if reflected { (other, this) } else { (this, other) };
        ops::operator(op, a, b)
    }
    fn unary(&self, this: &Val, op: char) -> R<Option<Val>> {
        ops::unary_operator(op, this).map(Some)
    }
    fn repr(&self) -> R<String> {
        crate::print::repr(self)
    }
    fn str(&self) -> R<String> {
        crate::print::text(self)
    }
}

/// The shape given as one tuple or as several numbers.
fn shape_args(pos: &[Val]) -> R<Vec<i64>> {
    match pos {
        [v @ (Val::Tuple(_) | Val::List(_))] => shape_arg(v),
        all => all.iter().map(py::index_of).collect(),
    }
}

fn inplace_of(name: &str) -> Option<Op> {
    Some(match name {
        "__iadd__" => Op::Add,
        "__isub__" => Op::Sub,
        "__imul__" => Op::Mul,
        "__itruediv__" => Op::Div,
        "__ifloordiv__" => Op::FloorDiv,
        "__imod__" => Op::Mod,
        "__ipow__" => Op::Pow,
        "__iand__" => Op::And,
        "__ior__" => Op::Or,
        "__ixor__" => Op::Xor,
        "__ilshift__" => Op::Shl,
        "__irshift__" => Op::Shr,
        _ => return None,
    })
}

/// `numpy.argsort` for one run.
pub fn arg_sorted<X: Elem>(run: &[X]) -> Vec<i64> {
    let mut at: Vec<i64> = (0..run.len() as i64).collect();
    at.sort_by(|i, j| order(&run[*i as usize], &run[*j as usize]));
    at
}

pub fn call(this: &Val, a: &Array, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let n = name.name();
    if let Some(op) = inplace_of(&n) {
        ops::inplace(op, a, &args.pos[0])?;
        return Ok(Some(this.clone()));
    }
    let args = std::mem::take(args);
    let fold = |how: Fold, args: Args| -> R {
        let [axis, dt, _, keep, initial, _] = args.bind(
            &n,
            if matches!(how, Fold::Sum | Fold::Prod) {
                ["axis", "dtype", "out", "keepdims", "initial", "where"]
            } else {
                ["axis", "out", "dtype", "keepdims", "initial", "where"]
            },
            0,
        )?;
        reduce::fold(
            how,
            a,
            &axis,
            if matches!(how, Fold::Sum | Fold::Prod) { &dt } else { &Val::None },
            &keep,
            &initial,
        )
    };
    Ok(Some(match &*n {
        "astype" => {
            let [dt, _, _, _, copy] = args.bind("astype", ["dtype", "order", "casting", "subok", "copy"], 1)?;
            let dt = dt_of(&dt)?;
            if dt == a.dt && matches!(copy, Val::Bool(false)) { this.clone() } else { a.astype(dt).val() }
        }
        "reshape" => {
            let shape = match args.pos.first() {
                None => shape_arg(&args.clone().take(Sym::new("shape")).unwrap_or_default())?,
                Some(_) => shape_args(&args.pos)?,
            };
            a.reshape(&shape)?.val()
        }
        "__getitem__" => index::get(a, &args.pos[0])?,
        "__setitem__" => {
            index::set(a, &args.pos[0], &args.pos[1])?;
            Val::None
        }
        "__len__" => py::len(this)?.into(),
        "ravel" => a.reshape(&[-1])?.contiguous().val(),
        "flatten" => a.copy().reshape(&[-1])?.val(),
        "copy" | "__copy__" | "__deepcopy__" => {
            let order = args.pos.first().cloned().or_else(|| args.clone().take(Sym::new("order"))).unwrap_or_default();
            // Copies of arrays in the order of Fortran keep it only on request.
            if matches!(&order, Val::Str(s) if &**s == "F" || (&**s == "K" || &**s == "A") && a.is_f_contiguous() && !a.is_contiguous())
            {
                a.copy_f().val()
            } else {
                a.copy().val()
            }
        }
        "tolist" => {
            if a.ndim() == 0 {
                a.first().plain()
            } else {
                a.tolist()
            }
        }
        "item" => {
            if args.pos.is_empty() {
                if a.size() != 1 {
                    return raise(T::ValueError, "can only convert an array of size 1 to a Python scalar");
                }
                a.first().plain()
            } else if args.pos.len() == 1 && !matches!(args.pos[0], Val::Tuple(_)) {
                let v = index::get(&a.reshape(&[-1])?, &args.pos[0])?;
                arr(&v)?.first().plain()
            } else {
                let v = index::get(
                    a,
                    &if args.pos.len() == 1 { args.pos[0].clone() } else { Val::tuple(args.pos.to_vec()) },
                )?;
                arr(&v)?.first().plain()
            }
        }
        "tobytes" => Val::bytes(a.bytes()),
        "sum" => fold(Fold::Sum, args)?,
        "prod" => fold(Fold::Prod, args)?,
        "max" => fold(Fold::Max, args)?,
        "min" => fold(Fold::Min, args)?,
        "any" => fold(Fold::Any, args)?,
        "all" => fold(Fold::All, args)?,
        "mean" => {
            let [axis, dt, _, keep] = args.bind("mean", ["axis", "dtype", "out", "keepdims"], 0)?;
            reduce::mean_v(a, &axis, &dt, &keep)?
        }
        "std" | "var" => {
            let [axis, ..] = args.bind("std", ["axis", "dtype", "out", "ddof"], 0)?;
            reduce::variance(a, &axis, &*n == "std")?
        }
        "ptp" => {
            let [axis] = args.bind("ptp", ["axis"], 0)?;
            let (hi, lo) = (
                reduce::fold(Fold::Max, a, &axis, &Val::None, &Val::None, &Val::Unbound)?,
                reduce::fold(Fold::Min, a, &axis, &Val::None, &Val::None, &Val::Unbound)?,
            );
            ops::in_type(Two::Sub, &arr(&hi)?, &arr(&lo)?, a.dt)?.result()
        }
        "argmax" | "argmin" => {
            let [axis, ..] = args.bind(&n, ["axis", "out", "keepdims"], 0)?;
            reduce::arg_best(a, &axis, &*n == "argmax")?
        }
        "cumsum" => {
            let [axis, dt, out] = args.bind("cumsum", ["axis", "dtype", "out"], 0)?;
            let dt = match given(&dt) {
                Some(d) => dt_of(d)?,
                None => match a.dt {
                    Dt::Bool | Dt::I8 | Dt::I16 | Dt::I32 => Dt::I64,
                    Dt::U8 | Dt::U16 | Dt::U32 => Dt::U64,
                    d => d,
                },
            };
            let r = match given(&axis) {
                None => reduce::accumulate(Two::Add, &a.reshape(&[-1])?, 0, dt)?,
                Some(x) => reduce::accumulate(Two::Add, a, axis_of(py::index_of(x)?, a.ndim())?, dt)?,
            };
            match given(&out) {
                Some(o) => {
                    arr(o)?.assign(&r)?;
                    o.clone()
                }
                None => r.val(),
            }
        }
        "clip" => {
            let [lo, hi, low, high, out] = args.bind("clip", ["a_min", "a_max", "min", "max", "out"], 0)?;
            let mut r = (a.clone(), Weak::No);
            // `clip(max=...)` binds other names than `clip(a, lo, hi)`.
            let lo = given(&lo).or(given(&low));
            let hi = given(&hi).or(given(&high));
            for (v, op) in [(lo, Two::Max), (hi, Two::Min)] {
                if let Some(v) = v {
                    let (b, w) = operand(v)?;
                    r.0 = ops::two(op, &r.0, Weak::No, &b, w)?;
                }
            }
            match given(&out) {
                Some(o) => {
                    arr(o)?.assign(&r.0)?;
                    o.clone()
                }
                None if lo.is_none() && hi.is_none() => a.copy().val(),
                None => r.0.result(),
            }
        }
        "round" => {
            let [d, ..] = args.bind("round", ["decimals", "out"], 0)?;
            round_to(a, given(&d).map_or(Ok(0), py::index_of)?)?.result()
        }
        "transpose" => {
            let axes = match &args.pos[..] {
                [] | [Val::None] => None,
                p => Some(shape_args(p)?),
            };
            match axes.or(args
                .clone()
                .take(Sym::new("axes"))
                .filter(|v| !v.is_none())
                .map(|v| shape_arg(&v))
                .transpose()?)
            {
                None => a.transposed().val(),
                Some(x) => {
                    let x = x.into_iter().map(|d| axis_of(d, a.ndim())).collect::<R<Vec<_>>>()?;
                    if x.len() != a.ndim() {
                        return raise(T::ValueError, "axes don't match array");
                    }
                    a.permuted(&x).val()
                }
            }
        }
        "swapaxes" => {
            let mut x: Vec<usize> = (0..a.ndim()).collect();
            x.swap(axis_of(py::index_of(&args.pos[0])?, a.ndim())?, axis_of(py::index_of(&args.pos[1])?, a.ndim())?);
            a.permuted(&x).val()
        }
        "squeeze" => {
            let [axis] = args.bind("squeeze", ["axis"], 0)?;
            let axes = axes_arg(&axis, a.ndim())?;
            if axes.as_ref().is_some_and(|x| x.iter().any(|d| a.shape[*d] != 1)) {
                return raise(T::ValueError, "cannot select an axis to squeeze out which has size not equal to one");
            }
            let keep: Vec<usize> =
                (0..a.ndim()).filter(|d| a.shape[*d] != 1 || axes.as_ref().is_some_and(|x| !x.contains(d))).collect();
            a.permuted(&keep).val()
        }
        "nonzero" => Val::tuple(index::positions(a).into_iter().map(Array::val).collect::<Vec<_>>()),
        "fill" => {
            a.assign(&arr(&args.pos[0])?)?;
            Val::None
        }
        "setflags" => {
            let [w, ..] = args.bind("setflags", ["write", "align", "uic"], 0)?;
            if let Some(w) = given(&w) {
                a.writeable.set(py::truthy(w)?);
            }
            Val::None
        }
        "sort" => {
            let [axis, ..] = args.bind("sort", ["axis", "kind"], 0)?;
            let axis = axis_of(given(&axis).map_or(Ok(-1), py::index_of)?, a.ndim())?;
            a.assign(&crate::funcs::sorted(a, axis))?;
            Val::None
        }
        "argsort" => {
            let [axis, ..] = args.bind("argsort", ["axis", "kind"], 0)?;
            let axis = axis_of(given(&axis).map_or(Ok(-1), py::index_of)?, a.ndim())?;
            typed!(a.dt, X => along::<X, i64>(a, axis, arg_sorted)).val()
        }
        "searchsorted" => {
            let [v, side] = args.bind("searchsorted", ["v", "side"], 1)?;
            let right = matches!(&side, Val::Str(s) if &**s == "right");
            let v = operand(&v)?.0;
            let dt = a.dt.with(v.dt);
            typed!(dt, X => {
                let all = a.get::<X>();
                let out: Vec<i64> = v.get::<X>().iter().map(|x| all.partition_point(|y| if right { order(y, x).is_le() } else { order(y, x).is_lt() }) as i64).collect();
                Array::from_vec(out, v.shape.clone())
            })
            .result()
        }
        "take" => {
            let [i, axis] = args.bind("take", ["indices", "axis"], 1)?;
            match given(&axis) {
                None => index::get(&a.reshape(&[-1])?, &i)?,
                Some(x) => {
                    let mut key = vec![
                        Val::Slice(Rc::new([Val::None, Val::None, Val::None]));
                        axis_of(py::index_of(x)?, a.ndim())?
                    ];
                    key.push(i);
                    index::get(a, &Val::tuple(key))?
                }
            }
        }
        "repeat" => {
            let mut all = args;
            all.pos.insert(0, this.clone());
            crate::funcs::repeat(all)?
        }
        "dot" => crate::linalg::dot(Args::from([this.clone(), args.pos[0].clone()]))?,
        "diagonal" => {
            let n = a.shape[0].min(a.shape[1]);
            a.view(vec![n], vec![a.strides[0] + a.strides[1]], a.at).val()
        }
        "view" => {
            let dt = args.pos.first().map(dt_of).transpose()?.unwrap_or(a.dt);
            if dt.size() != a.dt.size() {
                let c = a.contiguous();
                let Some(last) = c.shape.last().copied() else {
                    return raise(
                        T::ValueError,
                        "Changing the dtype of a 0d array is only supported if the itemsize is unchanged",
                    );
                };
                let bytes = last * a.dt.size();
                if !bytes.is_multiple_of(dt.size()) {
                    return raise(
                        T::ValueError,
                        "When changing to a larger dtype, its size must be a divisor of the total size in bytes of the last axis of the array.",
                    );
                }
                let mut shape = c.shape.clone();
                *shape.last_mut().unwrap_or(&mut 0) = bytes / dt.size();
                let mut v = c.view(shape.clone(), contiguous_strides(&shape, dt.size()), c.at);
                v.dt = dt;
                return Ok(Some(v.val()));
            }
            let mut v = a.clone();
            v.dt = dt;
            v.val()
        }
        "__float__" => {
            if a.size() != 1 {
                return raise(T::TypeError, "only 0-dimensional arrays can be converted to Python scalars");
            }
            Val::Float(a.first().to::<f64>())
        }
        "__int__" => {
            if a.size() != 1 {
                return raise(T::TypeError, "only 0-dimensional arrays can be converted to Python scalars");
            }
            py::builtins::to_int(&a.first().plain())?
        }
        "__index__" => {
            if a.ndim() != 0 || a.dt.is_float() {
                return raise(T::TypeError, "only integer scalar arrays can be converted to a scalar index");
            }
            a.first().plain()
        }
        _ => return Ok(None),
    }))
}
