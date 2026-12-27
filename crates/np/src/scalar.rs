//! `numpy.float32(3)` and the like: single numbers that keep their type.

use crate::array::{Array, asarray, dtype_val, given, number};
use crate::dtype::{Dt, N, class_dt, dt_of};
use crate::{ops, typed};
use py::{Args, Class, Cmp, Native, Op, R, Sym, T, Val, raise};
use std::rc::Rc;

#[derive(Clone, Copy)]
pub struct Scalar {
    pub dt: Dt,
    pub v: N,
}

/// `numpy.float32(v)`
pub fn make(class: &Rc<Class>, args: Args) -> R {
    let Some(dt) = class_dt(class) else {
        return raise(T::TypeError, format!("cannot create '{}' instances", class.full_name()));
    };
    let Some(v) = args.pos.first() else { return Ok(Scalar { dt, v: N::I(0) }.cast(dt).val()) };
    if matches!(v, Val::List(_) | Val::Tuple(_)) || v.as_native::<Array>().is_some() {
        return Ok(asarray(v, Some(dt))?.result());
    }
    let (n, from) = number(v)?;
    if let (true, Val::Int(i)) = (dt.is_int(), v) {
        ops::fits(*i as i128, dt)?;
    }
    Ok(Scalar { dt: from, v: n }.cast(dt).val())
}

impl Scalar {
    pub fn cast(self, dt: Dt) -> Scalar {
        use crate::dtype::Elem;
        typed!(dt, X => Scalar { dt, v: self.v.to::<X>().val() })
    }

    pub fn val(self) -> Val {
        Val::native(self)
    }

    pub fn array(&self) -> Array {
        typed!(self.dt, X => Array::from_vec(vec![self.v.to::<X>()], vec![]))
    }

    pub fn f(&self) -> f64 {
        self.v.to::<f64>()
    }
}

/// The shortest text that reads back as the same number of this type.
pub fn float_text(v: f64, dt: Dt) -> String {
    if dt == Dt::F64 || !v.is_finite() {
        return py::format::float_repr(v);
    }
    let digits = if dt == Dt::F32 {
        format!("{:e}", v as f32)
    } else {
        // The fewest digits that round to the same half.
        let h = half::f16::from_f64(v);
        (0..8)
            .map(|p| format!("{v:.p$e}"))
            .find(|t| t.parse::<f64>().is_ok_and(|x| half::f16::from_f64(x) == h))
            .unwrap_or_default()
    };
    let limit = if dt == Dt::F32 { 1e6 } else { 1e3 };
    if v != 0.0 && (v.abs() >= limit || v.abs() < 1e-4) {
        let (m, e) = digits.split_once('e').unwrap_or((&digits, "0"));
        let e: i32 = e.parse().unwrap_or(0);
        return format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs());
    }
    py::format::float_repr(digits.parse().unwrap_or(v))
}

impl Native for Scalar {
    fn class(&self) -> Rc<Class> {
        self.dt.class()
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(Some(match &*name.name() {
            "dtype" => dtype_val(self.dt),
            "shape" => Val::tuple(vec![]),
            "ndim" => 0i64.into(),
            "size" => 1i64.into(),
            "itemsize" | "nbytes" => self.dt.size().into(),
            "real" | "T" => (*self).val(),
            _ => return Ok(None),
        }))
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(Some(match &*name.name() {
            "item" | "tolist" => self.v.plain(),
            "__float__" => Val::Float(self.f()),
            "__int__" => py::builtins::to_int(&self.v.plain())?,
            "__index__" => match self.v {
                N::F(_) | N::B(_) => {
                    return raise(
                        T::TypeError,
                        format!("'{}' object cannot be interpreted as an integer", self.dt.class().full_name()),
                    );
                }
                v => v.plain(),
            },
            "__round__" | "round" => {
                let digits = args.pos.first().cloned().unwrap_or(Val::None);
                if digits.is_none() && &*name.name() == "__round__" {
                    return py::builtins::round(&self.v.plain(), &Val::None).map(Some);
                }
                let d = given(&digits).map_or(Ok(0), py::index_of)?;
                crate::funcs::round_to(&self.array(), d)?.result()
            }
            "__format__" => {
                let spec = py::str(&args.pos[0])?;
                Val::str(py::format::format(&self.v.plain(), &spec)?)
            }
            "astype" => self.cast(dt_of(&args.pos[0])?).val(),
            "is_integer" => Val::Bool(self.f().fract() == 0.0),
            "copy" | "__copy__" | "__deepcopy__" => this.clone(),
            "tobytes" => Val::bytes(self.array().bytes()),
            "sum" | "max" | "min" | "mean" | "any" | "all" | "ravel" | "reshape" | "flatten" | "squeeze" | "clip"
            | "std" | "prod" => {
                return self
                    .array()
                    .val()
                    .as_native::<Array>()
                    .map(|a| crate::methods::call(&a.clone().val(), a, name, args))
                    .unwrap_or(Ok(None));
            }
            _ => return Ok(None),
        }))
    }
    fn methods(&self) -> &'static [&'static str] {
        &["item", "tolist", "astype", "round", "copy", "__float__", "__int__", "__round__", "__format__"]
    }
    fn truthy(&self) -> R<bool> {
        Ok(self.v.to::<bool>())
    }
    fn getitem(&self, key: &Val) -> R {
        match key {
            Val::Tuple(t) if t.is_empty() => Ok((*self).val()),
            Val::Ellipsis | Val::None => crate::index::get(&self.array(), key),
            _ => raise(T::IndexError, "invalid index to scalar variable."),
        }
    }
    fn eq(&self, this: &Val, other: &Val) -> R<Option<Val>> {
        self.compare(this, Cmp::Eq, other)
    }
    fn compare(&self, this: &Val, op: Cmp, other: &Val) -> R<Option<Val>> {
        ops::compare(op, this, other)
    }
    fn hash(&self) -> R<Option<i64>> {
        py::hash_of(&self.v.plain()).map(Some)
    }
    fn binary(&self, this: &Val, op: Op, other: &Val, reflected: bool) -> R<Option<Val>> {
        let (a, b) = if reflected { (other, this) } else { (this, other) };
        ops::operator(op, a, b)
    }
    fn unary(&self, this: &Val, op: char) -> R<Option<Val>> {
        ops::unary_operator(op, this).map(Some)
    }
    fn repr(&self) -> R<String> {
        Ok(match self.v {
            N::B(b) => format!("np.{}", if b { "True_" } else { "False_" }),
            _ => format!("np.{}({})", self.dt.name(), self.str()?),
        })
    }
    fn str(&self) -> R<String> {
        Ok(match self.v {
            N::F(f) => float_text(f, self.dt),
            v => py::repr(&v.plain())?.to_string(),
        })
    }
}

pub fn is_scalar(v: &Val) -> bool {
    v.as_native::<Scalar>().is_some()
        || matches!(v, Val::Int(_) | Val::Float(_) | Val::Bool(_) | Val::Big(_) | Val::Str(_) | Val::Bytes(_))
}
