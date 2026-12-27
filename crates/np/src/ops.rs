//! Elementwise operations with NumPy's rules for the types of the results.

use crate::array::{Array, Weak, arr, broadcast_shapes, given, operand};
use crate::dtype::{Dt, Elem, N, dt_of, f16};
use crate::typed;
use py::{Args, Class, Cmp, Native, Op, R, Sym, T, Val, raise};
use std::borrow::Cow;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Two {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    Max,
    Min,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    ArcTan2,
    NextAfter,
    Hypot,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum One {
    Neg,
    Abs,
    Not,
    Sqrt,
    Exp,
    Log,
    Sin,
    Cos,
    Tan,
    ArcSin,
    ArcCos,
    ArcTan,
    Floor,
    Ceil,
    Rint,
    Square,
    Tanh,
}

/// A Python integer must fit the type that it takes on.
pub fn fits(i: i128, dt: Dt) -> R<()> {
    let bits = dt.size() as u32 * 8;
    let (lo, hi) = match dt.kind() {
        'i' => (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1),
        'u' => (0, (1i128 << bits) - 1),
        _ => return Ok(()),
    };
    if i < lo || i > hi {
        return raise(T::OverflowError, format!("Python integer {i} out of bounds for {}", dt.name()));
    }
    Ok(())
}

/// The common type of two operands.
fn common(a: &Array, wa: Weak, b: &Array, wb: Weak, divide: bool) -> R<Dt> {
    let one_weak = |dt: Dt, n: &Array, w: Weak| -> R<Dt> {
        Ok(match w {
            Weak::Int if dt == Dt::Bool => Dt::I64,
            Weak::Int => {
                if let (N::I(i), true) = (n.first(), dt.is_int() && !divide) {
                    fits(i as i128, dt)?;
                }
                dt
            }
            _ if dt.is_float() => dt,
            _ => Dt::F64,
        })
    };
    match (wa, wb) {
        (Weak::No, Weak::No) => Ok(a.dt.with(b.dt)),
        (Weak::No, w) => one_weak(a.dt, b, w),
        (w, Weak::No) => one_weak(b.dt, a, w),
        _ => Ok(a.dt.with(b.dt)),
    }
}

/// Numbers with arithmetic; integers wrap.
pub trait Arith: Elem {
    fn two(op: Two, a: Self, b: Self) -> Self;
}

macro_rules! int_arith {
    ($($t:ident)*) => {$(
        impl Arith for $t {
            #[inline(always)]
            fn two(op: Two, a: $t, b: $t) -> $t {
                match op {
                    Two::Add => a.wrapping_add(b),
                    Two::Sub => a.wrapping_sub(b),
                    Two::Mul => a.wrapping_mul(b),
                    Two::FloorDiv => {
                        if b == 0 {
                            0
                        } else {
                            let q = a.wrapping_div(b);
                            #[allow(unused_comparisons)]
                            if a.wrapping_rem(b) != 0 && (a < 0) != (b < 0) { q.wrapping_sub(1) } else { q }
                        }
                    }
                    Two::Mod => {
                        if b == 0 {
                            0
                        } else {
                            let r = a.wrapping_rem(b);
                            #[allow(unused_comparisons)]
                            if r != 0 && (r < 0) != (b < 0) { r.wrapping_add(b) } else { r }
                        }
                    }
                    Two::Pow => {
                        let (mut base, mut n, mut out) = (a, b, 1 as $t);
                        while n > 0 {
                            if n & 1 == 1 {
                                out = out.wrapping_mul(base);
                            }
                            base = base.wrapping_mul(base);
                            n >>= 1;
                        }
                        out
                    }
                    Two::Max => a.max(b),
                    Two::Min => a.min(b),
                    Two::And => a & b,
                    Two::Or => a | b,
                    Two::Xor => a ^ b,
                    Two::Shl => a.checked_shl(b as u32).unwrap_or(0),
                    Two::Shr => a.checked_shr(b as u32).unwrap_or(0),
                    _ => unreachable!(),
                }
            }
        }
    )*};
}
int_arith!(i8 u8 i16 u16 i32 u32 i64 u64);

macro_rules! float_arith {
    ($($t:ident $bits:ident)*) => {$(
        impl Arith for $t {
            #[inline(always)]
            fn two(op: Two, a: $t, b: $t) -> $t {
                match op {
                    Two::Add => a + b,
                    Two::Sub => a - b,
                    Two::Mul => a * b,
                    Two::Div => a / b,
                    Two::FloorDiv | Two::Mod => {
                        if b == 0.0 {
                            return if op == Two::Mod { a % b } else { a / b };
                        }
                        let mut m = a % b;
                        let mut d = (a - m) / b;
                        if m != 0.0 {
                            if (b < 0.0) != (m < 0.0) {
                                m += b;
                                d -= 1.0;
                            }
                        } else {
                            m = (0.0 as $t).copysign(b);
                        }
                        if op == Two::Mod {
                            return m;
                        }
                        if d != 0.0 {
                            let f = d.floor();
                            if d - f > 0.5 { f + 1.0 } else { f }
                        } else {
                            (0.0 as $t).copysign(a / b)
                        }
                    }
                    Two::Pow => a.powf(b),
                    Two::Max => if a >= b || a != a { a } else { b },
                    Two::Min => if a <= b || a != a { a } else { b },
                    Two::ArcTan2 => a.atan2(b),
                    Two::Hypot => a.hypot(b),
                    Two::NextAfter => {
                        if a != a || b != b {
                            return a + b;
                        }
                        if a == b {
                            return b;
                        }
                        if a == 0.0 {
                            return $t::from_bits(1).copysign(b);
                        }
                        let up = (b > a) == (a > 0.0);
                        $t::from_bits(if up { a.to_bits() + 1 } else { a.to_bits() - 1 })
                    }
                    _ => unreachable!(),
                }
            }
        }
    )*};
}
float_arith!(f32 u32 f64 u64);

impl Arith for f16 {
    fn two(op: Two, a: f16, b: f16) -> f16 {
        f16::from_f32(f32::two(op, a.to_f32(), b.to_f32()))
    }
}

impl Arith for bool {
    fn two(op: Two, a: bool, b: bool) -> bool {
        match op {
            Two::Add | Two::Or | Two::Max => a | b,
            Two::Mul | Two::And | Two::Min => a & b,
            _ => a ^ b,
        }
    }
}

#[inline(always)]
fn zip<X: Copy, Y>(a: &[X], b: &[X], n: usize, f: impl Fn(X, X) -> Y) -> Vec<Y> {
    match (a.len() == n, b.len() == n) {
        (true, true) => a.iter().zip(b).map(|(a, b)| f(*a, *b)).collect(),
        (true, false) => a.iter().map(|a| f(*a, b[0])).collect(),
        (false, true) => b.iter().map(|b| f(a[0], *b)).collect(),
        _ => (0..n).map(|_| f(a[0], b[0])).collect(),
    }
}

/// The elements for a result of this shape; one element stands for all.
fn spread<'a, X: Elem>(a: &'a Array, shape: &[usize], hold: &'a mut Option<Array>) -> R<Cow<'a, [X]>> {
    if a.size() == 1 || a.shape == shape {
        return Ok(a.get());
    }
    *hold = Some(a.broadcast(shape, false)?);
    Ok(hold.as_ref().unwrap_or(a).get())
}

/// Applies an operation in a type that both operands are converted to.
pub fn in_type(op: Two, a: &Array, b: &Array, dt: Dt) -> R<Array> {
    let shape = broadcast_shapes(&a.shape, &b.shape)?;
    let n = crate::array::product(&shape);
    let (mut ha, mut hb) = (None, None);
    Ok(typed!(dt, X => {
        let (x, y) = (spread::<X>(a, &shape, &mut ha)?, spread::<X>(b, &shape, &mut hb)?);
        // One loop for each operation, so that each can use vectors.
        macro_rules! each {
            ($($o:ident)*) => {
                match op { $(Two::$o => zip(&x, &y, n, |a, b| X::two(Two::$o, a, b)),)* }
            };
        }
        Array::from_vec(each!(Add Sub Mul Div FloorDiv Mod Pow Max Min And Or Xor Shl Shr ArcTan2 NextAfter Hypot), shape)
    }))
}

pub fn two(op: Two, a: &Array, wa: Weak, b: &Array, wb: Weak) -> R<Array> {
    let mut dt = common(a, wa, b, wb, op == Two::Div)?;
    // `b**2` of truth values is their square.
    if op == Two::Pow && a.dt == Dt::Bool && wb == Weak::Int && b.first().to::<i64>() == 2 {
        return in_type(Two::Mul, a, a, Dt::I8);
    }
    match op {
        Two::Div if !dt.is_float() => dt = Dt::F64,
        Two::ArcTan2 | Two::NextAfter | Two::Hypot => dt = dt.to_float(),
        Two::Sub if dt == Dt::Bool => {
            return raise(
                T::TypeError,
                "numpy boolean subtract, the `-` operator, is not supported, use the bitwise_xor, the `^` operator, or the logical_xor function instead.",
            );
        }
        Two::FloorDiv | Two::Mod | Two::Pow | Two::Shl | Two::Shr if dt == Dt::Bool => dt = Dt::I8,
        Two::And | Two::Or | Two::Xor | Two::Shl | Two::Shr if dt.is_float() => {
            let name = match op {
                Two::And => "bitwise_and",
                Two::Or => "bitwise_or",
                Two::Xor => "bitwise_xor",
                Two::Shl => "left_shift",
                _ => "right_shift",
            };
            return raise(
                T::TypeError,
                format!(
                    "ufunc '{name}' not supported for the input types, and the inputs could not be safely coerced to any supported types according to the casting rule ''safe''"
                ),
            );
        }
        // Powers that NumPy computes in other ways.
        Two::Pow if dt.is_float() && b.ndim() == 0 && wb != Weak::No => {
            let p = b.first().to::<f64>();
            if p == 2.0 {
                return in_type(Two::Mul, a, a, dt);
            } else if p == 1.0 {
                return Ok(a.astype(dt));
            } else if p == 0.5 {
                return one(One::Sqrt, &a.as_dt(dt));
            } else if p == -1.0 {
                return in_type(Two::Div, &Array::from_vec(vec![1.0], vec![]), a, dt);
            }
        }
        Two::Pow if dt.kind() == 'i' => {
            if typed!(b.dt, X => b.get::<X>().iter().any(|v| v.f() < 0.0)) {
                return raise(T::ValueError, "Integers to negative integer powers are not allowed.");
            }
        }
        _ => {}
    }
    in_type(op, a, b, dt)
}

fn two_of(op: Op) -> Option<Two> {
    Some(match op {
        Op::Add => Two::Add,
        Op::Sub => Two::Sub,
        Op::Mul => Two::Mul,
        Op::Div => Two::Div,
        Op::FloorDiv => Two::FloorDiv,
        Op::Mod => Two::Mod,
        Op::Pow => Two::Pow,
        Op::And => Two::And,
        Op::Or => Two::Or,
        Op::Xor => Two::Xor,
        Op::Shl => Two::Shl,
        Op::Shr => Two::Shr,
        Op::MatMul => return None,
    })
}

fn foreign(v: &Val) -> bool {
    match v {
        Val::None | Val::Str(_) | Val::Dict(_) | Val::Set(_) | Val::Class(_) | Val::Func(_) => true,
        Val::Obj(o) => o.cls.payload.get().is_none(),
        _ => false,
    }
}

/// `a op b` in the language, where one side is an array or a scalar.
pub fn operator(op: Op, a: &Val, b: &Val) -> R<Option<Val>> {
    if foreign(a) || foreign(b) {
        return Ok(None);
    }
    let Some(op) = two_of(op) else { return crate::linalg::matmul(&arr(a)?, &arr(b)?).map(|v| Some(v.result())) };
    let ((x, wx), (y, wy)) = (operand(a)?, operand(b)?);
    two(op, &x, wx, &y, wy).map(|v| Some(v.result()))
}

/// `a op= b`: writes into the array.
pub fn inplace(op: Op, a: &Array, b: &Val) -> R<()> {
    let Some(op) = two_of(op) else { return raise(T::TypeError, "matmul in place") };
    let (y, wy) = operand(b)?;
    let r = two(op, a, Weak::No, &y, wy)?;
    if !can_cast_same_kind(r.dt, a.dt) {
        let class = py::thread_class!("UFuncTypeError", "numpy._core._exceptions", T::TypeError);
        return raised_in(
            class,
            format!(
                "Cannot cast ufunc '{}' output from dtype('{}') to dtype('{}') with casting rule 'same_kind'",
                name_of(op),
                r.dt.name(),
                a.dt.name()
            ),
        );
    }
    if r.shape != a.shape {
        return raise(
            T::ValueError,
            format!(
                "non-broadcastable output operand with shape {} doesn't match the broadcast shape {}",
                crate::array::shape_str(&a.shape),
                crate::array::shape_str(&r.shape)
            ),
        );
    }
    a.assign(&r)
}

pub fn can_cast_same_kind(from: Dt, to: Dt) -> bool {
    let rank = |d: Dt| match d.kind() {
        'b' => 0,
        'u' => 1,
        'i' => 2,
        _ => 3,
    };
    rank(from) <= rank(to)
}

fn name_of(op: Two) -> &'static str {
    match op {
        Two::Add => "add",
        Two::Sub => "subtract",
        Two::Mul => "multiply",
        Two::Div => "divide",
        Two::FloorDiv => "floor_divide",
        Two::Mod => "remainder",
        Two::Pow => "power",
        Two::Max => "maximum",
        Two::Min => "minimum",
        Two::And => "bitwise_and",
        Two::Or => "bitwise_or",
        Two::Xor => "bitwise_xor",
        Two::Shl => "left_shift",
        Two::Shr => "right_shift",
        Two::ArcTan2 => "arctan2",
        Two::NextAfter => "nextafter",
        Two::Hypot => "hypot",
    }
}

pub fn compare(op: Cmp, a: &Val, b: &Val) -> R<Option<Val>> {
    if foreign(a) || foreign(b) {
        // Arrays compare their elements also with what is no number.
        let array = [a, b].into_iter().find_map(|v| v.as_native::<Array>());
        return Ok(match (op, array) {
            (Cmp::Eq | Cmp::Ne, Some(x)) if !matches!(a, Val::Obj(_)) && !matches!(b, Val::Obj(_)) => {
                Some(Array::from_vec(vec![op == Cmp::Ne; x.size()], x.shape.clone()).result())
            }
            _ => None,
        });
    }
    let ((x, wx), (y, wy)) = (operand(a)?, operand(b)?);
    compared(op, &x, wx, &y, wy).map(|v| Some(v.result()))
}

pub fn compared(op: Cmp, a: &Array, wa: Weak, b: &Array, wb: Weak) -> R<Array> {
    let shape = match broadcast_shapes(&a.shape, &b.shape) {
        Ok(s) => s,
        Err(e) if matches!(op, Cmp::Eq | Cmp::Ne) => return Err(e),
        Err(e) => return Err(e),
    };
    let n = crate::array::product(&shape);
    let (mut ha, mut hb) = (None, None);
    // Integers compare exactly, whatever their types.
    let dt = if !a.dt.is_float() && !b.dt.is_float() {
        if a.dt == Dt::U64 || b.dt == Dt::U64 {
            let wide = |v: &Array| -> R<Vec<i128>> {
                let s = if v.size() == 1 { v.clone() } else { v.broadcast(&shape, false)? };
                Ok(
                    typed!(s.dt, X => s.get::<X>().iter().map(|v| if X::DT == Dt::U64 { v.i() as u64 as i128 } else { v.i() as i128 }).collect()),
                )
            };
            let (x, y) = (wide(a)?, wide(b)?);
            return Ok(Array::from_vec(by_order(op, &x, &y, n), shape));
        }
        if a.dt == b.dt { a.dt } else { Dt::I64 }
    } else {
        common(a, wa, b, wb, false)?
    };
    Ok(typed!(dt, X => {
        let (x, y) = (spread::<X>(a, &shape, &mut ha)?, spread::<X>(b, &shape, &mut hb)?);
        Array::from_vec(by_order(op, &x, &y, n), shape)
    }))
}

fn by_order<X: Copy + PartialOrd>(op: Cmp, x: &[X], y: &[X], n: usize) -> Vec<bool> {
    match op {
        Cmp::Eq => zip(x, y, n, |a, b| a == b),
        Cmp::Ne => zip(x, y, n, |a, b| a != b),
        Cmp::Lt => zip(x, y, n, |a, b| a < b),
        Cmp::Le => zip(x, y, n, |a, b| a <= b),
        Cmp::Gt => zip(x, y, n, |a, b| a > b),
        Cmp::Ge => zip(x, y, n, |a, b| a >= b),
    }
}

fn float_one<F: num::Real>(op: One, v: &[F]) -> Vec<F> {
    macro_rules! each {
        ($($o:ident $f:ident),*) => {
            match op { $(One::$o => v.iter().map(|v| v.$f()).collect(),)* _ => unreachable!() }
        };
    }
    each!(Neg neg, Abs abs, Sqrt sqrt, Exp exp, Log ln, Sin sin, Cos cos, Tan tan, ArcSin asin, ArcCos acos, ArcTan atan, Floor floor, Ceil ceil, Rint rint, Square square, Tanh tanh)
}

mod num {
    macro_rules! real {
        ($($f:ident)*) => {
            pub trait Real: Copy {
                fn neg(self) -> Self;
                fn rint(self) -> Self;
                fn square(self) -> Self;
                $(fn $f(self) -> Self;)*
            }
            real!(@for f32 $($f)*);
            real!(@for f64 $($f)*);
        };
        (@for $t:ident $($f:ident)*) => {
            impl Real for $t {
                #[inline]
                fn neg(self) -> $t {
                    -self
                }
                #[inline]
                fn rint(self) -> $t {
                    self.round_ties_even()
                }
                #[inline]
                fn square(self) -> $t {
                    self * self
                }
                $(#[inline] fn $f(self) -> $t { $t::$f(self) })*
            }
        };
    }
    real!(abs sqrt exp ln sin cos tan asin acos atan floor ceil tanh);
}

pub fn one(op: One, a: &Array) -> R<Array> {
    let shape = a.shape.clone();
    Ok(match (op, a.dt) {
        (One::Not, Dt::Bool) => Array::from_vec(a.get::<bool>().iter().map(|b| !b).collect(), shape),
        (One::Not, d) if d.is_float() => {
            return raise(
                T::TypeError,
                "ufunc 'invert' not supported for the input types, and the inputs could not be safely coerced to any supported types according to the casting rule ''safe''",
            );
        }
        (One::Not, d) => {
            typed!(d, X => Array::from_vec(a.get::<X>().iter().map(|v| X::from_i(!v.i())).collect(), shape))
        }
        (One::Neg, Dt::Bool) => {
            return raise(
                T::TypeError,
                "The numpy boolean negative, the `-` operator, is not supported, use the `~` operator or the logical_not function instead.",
            );
        }
        (One::Neg, d) if d.is_int() => {
            typed!(d, X => Array::from_vec(a.get::<X>().iter().map(|v| X::from_i(v.i().wrapping_neg())).collect(), shape))
        }
        (One::Abs | One::Floor | One::Ceil, Dt::Bool) => a.copy(),
        (One::Floor | One::Ceil, d) if d.is_int() => a.copy(),
        (One::Abs, d) if d.kind() == 'u' => a.copy(),
        (One::Abs, d) if d.is_int() => {
            typed!(d, X => Array::from_vec(a.get::<X>().iter().map(|v| X::from_i(v.i().wrapping_abs())).collect(), shape))
        }
        (One::Square, d) if !d.is_float() => return in_type(Two::Mul, a, a, d),
        (op, d) => match d.to_float() {
            Dt::F64 => Array::from_vec(float_one(op, &a.get::<f64>()), shape),
            Dt::F16 => Array::from_vec(float_one(op, &a.get::<f32>()), shape).astype(Dt::F16),
            _ => match op {
                // NumPy has its own code for these in single precision.
                One::Exp => Array::from_vec(a.get::<f32>().iter().map(|v| crate::simd::exp(*v)).collect(), shape),
                One::Log => Array::from_vec(a.get::<f32>().iter().map(|v| crate::simd::log(*v)).collect(), shape),
                One::Sin => Array::from_vec(a.get::<f32>().iter().map(|v| crate::simd::sin(*v)).collect(), shape),
                One::Cos => Array::from_vec(a.get::<f32>().iter().map(|v| crate::simd::cos(*v)).collect(), shape),
                op => Array::from_vec(float_one(op, &a.get::<f32>()), shape),
            },
        },
    })
}

pub fn unary_operator(op: char, v: &Val) -> R {
    let (a, _) = operand(v)?;
    Ok(match op {
        '-' => one(One::Neg, &a)?,
        '~' => one(One::Not, &a)?,
        'a' => one(One::Abs, &a)?,
        _ => a.copy(),
    }
    .result())
}

/// Stores a result in `out`, only where `mask` says so.
fn deliver(r: Array, out: &Val, mask: &Val) -> R {
    let mask = given(mask).filter(|m| !matches!(m, Val::Bool(true))).map(arr).transpose()?;
    let out = match given(out) {
        Some(Val::Tuple(t)) if t.len() == 1 => Some(&t[0]),
        o => o,
    };
    match (out, mask) {
        (None, None) => Ok(r.result()),
        (None, Some(_)) => raise(T::NotImplementedError, "`where` without `out`"),
        (Some(o), mask) => {
            let Some(a) = o.as_native::<Array>() else {
                return raise(T::TypeError, "return arrays must be of ArrayType");
            };
            match mask {
                None => a.assign(&r)?,
                Some(m) => {
                    let (m, r) = (m.broadcast(&a.shape, false)?, r.broadcast(&a.shape, false)?);
                    let (m, r, old) = (m.get::<bool>(), r.as_dt(a.dt), a.clone());
                    typed!(a.dt, X => {
                        let new: Vec<X> = m.iter().zip(r.get::<X>().iter()).zip(old.get::<X>().iter()).map(|((m, r), o)| if *m { *r } else { *o }).collect();
                        a.put(&new);
                    });
                }
            }
            Ok(o.clone())
        }
    }
}

/// A function on two arrays, with `reduce` and `accumulate`.
pub struct Ufunc(pub Two);

impl Native for Ufunc {
    fn class(&self) -> Rc<Class> {
        py::thread_class!("ufunc", "numpy")
    }
    fn call(&self, args: Args) -> R {
        let [a, b, out, mask, _, dt, _] =
            args.bind(name_of(self.0), ["x1", "x2", "out", "where", "casting", "dtype", "order"], 2)?;
        let ((x, wx), (y, wy)) = (operand(&a)?, operand(&b)?);
        let r = match given(&dt) {
            Some(d) => in_type(self.0, &x, &y, dt_of(d)?)?,
            None => two(self.0, &x, wx, &y, wy)?,
        };
        deliver(r, &out, &mask)
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let args = std::mem::take(args);
        Ok(Some(match (&*name.name(), self.0) {
            ("reduce", op) => {
                let [a, axis, dt, _, keep] = args.bind("reduce", ["array", "axis", "dtype", "out", "keepdims"], 1)?;
                let axis = if matches!(axis, Val::Unbound) { Val::Int(0) } else { axis };
                let how = match op {
                    Two::Add => crate::reduce::Fold::Sum,
                    Two::Mul => crate::reduce::Fold::Prod,
                    Two::Max => crate::reduce::Fold::Max,
                    Two::Min => crate::reduce::Fold::Min,
                    Two::Or => crate::reduce::Fold::Any,
                    _ => crate::reduce::Fold::All,
                };
                crate::reduce::fold(how, &arr(&a)?, &axis, &dt, &keep, &Val::Unbound)?
            }
            ("accumulate", op) => {
                let [a, axis] = args.bind("accumulate", ["array", "axis"], 1)?;
                let a = arr(&a)?;
                let axis = crate::array::axis_of(given(&axis).map_or(Ok(0), py::index_of)?, a.ndim())?;
                crate::reduce::accumulate(op, &a, axis, a.dt)?.val()
            }
            ("outer", op) => {
                let [a, b] = args.bind("outer", ["a", "b"], 2)?;
                let (a, b) = (arr(&a)?, arr(&b)?);
                let mut shape: Vec<i64> = a.shape.iter().map(|n| *n as i64).collect();
                shape.extend(b.shape.iter().map(|_| 1));
                two(op, &a.reshape(&shape)?, Weak::No, &b, Weak::No)?.val()
            }
            _ => return Ok(None),
        }))
    }
    fn methods(&self) -> &'static [&'static str] {
        &["reduce", "accumulate", "outer"]
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<ufunc '{}'>", name_of(self.0)))
    }
}

/// A function on one array.
pub fn call_one(op: One, args: Args) -> R {
    let [a, out, mask, dt] = args.bind("ufunc", ["x", "out", "where", "dtype"], 1)?;
    let (x, _) = operand(&a)?;
    let x = match given(&dt) {
        Some(d) => x.as_dt(dt_of(d)?),
        None => x,
    };
    deliver(one(op, &x)?, &out, &mask)
}

pub fn ufunc(name: &str) -> Option<Val> {
    let op = match name {
        "bitwise_and" | "logical_and" => Two::And,
        "bitwise_or" | "logical_or" => Two::Or,
        "bitwise_xor" => Two::Xor,
        "true_divide" => Two::Div,
        "mod" => Two::Mod,
        _ => [
            Two::Add,
            Two::Sub,
            Two::Mul,
            Two::Div,
            Two::FloorDiv,
            Two::Mod,
            Two::Pow,
            Two::Max,
            Two::Min,
            Two::Shl,
            Two::Shr,
            Two::ArcTan2,
            Two::NextAfter,
            Two::Hypot,
        ]
        .into_iter()
        .find(|o| name_of(*o) == name)?,
    };
    Some(Val::native(Ufunc(op)))
}

fn raised_in<V>(class: std::rc::Rc<py::Class>, message: String) -> R<V> {
    Err(py::raised(py::call(&Val::Class(class), py::Args::from([Val::str(message)]))?))
}
