//! Operators, with Python's rules for mixed numbers.

use crate::*;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};
use std::cmp::Ordering;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    MatMul,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    fn names(self) -> (Sym, Sym, Sym, &'static str) {
        match self {
            Op::Add => (S::__add__, S::__radd__, S::__iadd__, "+"),
            Op::Sub => (S::__sub__, S::__rsub__, S::__isub__, "-"),
            Op::Mul => (S::__mul__, S::__rmul__, S::__imul__, "*"),
            Op::Div => (S::__truediv__, S::__rtruediv__, S::__itruediv__, "/"),
            Op::FloorDiv => (S::__floordiv__, S::__rfloordiv__, S::__ifloordiv__, "//"),
            Op::Mod => (S::__mod__, S::__rmod__, S::__imod__, "%"),
            Op::Pow => (S::__pow__, S::__rpow__, S::__ipow__, "** or pow()"),
            Op::And => (S::__and__, S::__rand__, S::__iand__, "&"),
            Op::Or => (S::__or__, S::__ror__, S::__ior__, "|"),
            Op::Xor => (S::__xor__, S::__rxor__, S::__ixor__, "^"),
            Op::Shl => (S::__lshift__, S::__rlshift__, S::__ilshift__, "<<"),
            Op::Shr => (S::__rshift__, S::__rrshift__, S::__irshift__, ">>"),
            Op::MatMul => (S::__matmul__, S::__rmatmul__, S::__imatmul__, "@"),
        }
    }
}

impl Cmp {
    pub fn holds(self, o: Ordering) -> bool {
        match self {
            Cmp::Eq => o.is_eq(),
            Cmp::Ne => o.is_ne(),
            Cmp::Lt => o.is_lt(),
            Cmp::Le => o.is_le(),
            Cmp::Gt => o.is_gt(),
            Cmp::Ge => o.is_ge(),
        }
    }

    pub fn swapped(self) -> Cmp {
        match self {
            Cmp::Lt => Cmp::Gt,
            Cmp::Le => Cmp::Ge,
            Cmp::Gt => Cmp::Lt,
            Cmp::Ge => Cmp::Le,
            same => same,
        }
    }

    pub fn name(self) -> Sym {
        match self {
            Cmp::Eq => S::__eq__,
            Cmp::Ne => S::__ne__,
            Cmp::Lt => S::__lt__,
            Cmp::Le => S::__le__,
            Cmp::Gt => S::__gt__,
            Cmp::Ge => S::__ge__,
        }
    }

    fn sign(self) -> &'static str {
        match self {
            Cmp::Eq => "==",
            Cmp::Ne => "!=",
            Cmp::Lt => "<",
            Cmp::Le => "<=",
            Cmp::Gt => ">",
            Cmp::Ge => ">=",
        }
    }
}

/// A number, or something else.
pub enum Num {
    I(i64),
    F(f64),
    Other,
}

/// What stands beside an operator: a value, or a literal that needs no value.
pub trait Opnd {
    fn num(&self) -> Num;
    fn val(&self) -> Val;
}

impl Opnd for Val {
    #[inline(always)]
    fn num(&self) -> Num {
        match self {
            Val::Int(i) => Num::I(*i),
            Val::Float(f) => Num::F(*f),
            _ => Num::Other,
        }
    }
    fn val(&self) -> Val {
        self.clone()
    }
}
impl Opnd for &Val {
    #[inline(always)]
    fn num(&self) -> Num {
        (**self).num()
    }
    fn val(&self) -> Val {
        (**self).clone()
    }
}
impl Opnd for f64 {
    #[inline(always)]
    fn num(&self) -> Num {
        Num::F(*self)
    }
    fn val(&self) -> Val {
        Val::Float(*self)
    }
}
impl Opnd for i64 {
    #[inline(always)]
    fn num(&self) -> Num {
        Num::I(*self)
    }
    fn val(&self) -> Val {
        Val::Int(*self)
    }
}
impl Opnd for &str {
    fn num(&self) -> Num {
        Num::Other
    }
    fn val(&self) -> Val {
        Val::str(*self)
    }
}

macro_rules! arithmetic {
    ($($name:ident $op:ident $checked:ident $sign:tt;)*) => { $(
        #[inline]
        pub fn $name(a: impl Opnd, b: impl Opnd) -> R {
            match (a.num(), b.num()) {
                (Num::F(a), Num::F(b)) => Ok(Val::Float(a $sign b)),
                (Num::I(a), Num::I(b)) if let Some(c) = a.$checked(b) => Ok(Val::Int(c)),
                (Num::F(a), Num::I(b)) => Ok(Val::Float(a $sign b as f64)),
                (Num::I(a), Num::F(b)) => Ok(Val::Float(a as f64 $sign b)),
                _ => binary(Op::$op, &a.val(), &b.val()),
            }
        }
    )* };
}
arithmetic! {
    add Add checked_add +;
    sub Sub checked_sub -;
    mul Mul checked_mul *;
}

#[inline]
pub fn div(a: impl Opnd, b: impl Opnd) -> R {
    let (x, y) = match (a.num(), b.num()) {
        (Num::F(a), Num::F(b)) => (a, b),
        (Num::F(a), Num::I(b)) => (a, b as f64),
        (Num::I(a), Num::F(b)) => (a as f64, b),
        (Num::I(a), Num::I(b)) if a.unsigned_abs() < 1 << 53 && b.unsigned_abs() < 1 << 53 => (a as f64, b as f64),
        _ => return binary(Op::Div, &a.val(), &b.val()),
    };
    if y == 0.0 {
        return raise(
            T::ZeroDivisionError,
            if matches!((a.num(), b.num()), (Num::I(_), Num::I(_))) {
                "division by zero"
            } else {
                "float division by zero"
            },
        );
    }
    Ok(Val::Float(x / y))
}

macro_rules! general {
    ($($name:ident $op:ident;)*) => { $(
        pub fn $name(a: impl Opnd, b: impl Opnd) -> R {
            binary(Op::$op, &a.val(), &b.val())
        }
    )* };
}
general! {
    floordiv FloorDiv; modulo Mod; pow Pow; bitand And; bitor Or; bitxor Xor; shl Shl; shr Shr; matmul MatMul;
}

/// Python's `%` for floats: the sign is that of the divisor.
pub fn float_mod(a: f64, b: f64) -> f64 {
    let m = a % b;
    if m == 0.0 {
        0.0f64.copysign(b)
    } else if (b < 0.0) != (m < 0.0) {
        m + b
    } else {
        m
    }
}

pub fn float_floordiv(a: f64, b: f64) -> f64 {
    let m = a % b;
    let mut d = (a - m) / b;
    if m != 0.0 && (b < 0.0) != (m < 0.0) {
        d -= 1.0;
    }
    if d == 0.0 {
        return 0.0f64.copysign(a / b);
    }
    let floor = d.floor();
    if d - floor > 0.5 { floor + 1.0 } else { floor }
}

fn as_big(v: &Val) -> Option<BigInt> {
    match v {
        Val::Int(i) => Some((*i).into()),
        Val::Bool(b) => Some((*b as i64).into()),
        Val::Big(b) => Some((**b).clone()),
        _ => None,
    }
}

pub fn big_to_f64(b: &BigInt) -> R<f64> {
    match b.to_f64() {
        Some(f) if f.is_finite() => Ok(f),
        _ => raise(T::OverflowError, "int too large to convert to float"),
    }
}

/// `a / b` of integers, rounded once.
fn big_div(a: &BigInt, b: &BigInt) -> R<f64> {
    let (abs_a, abs_b) = (a.abs(), b.abs());
    let shift = 66 - (abs_a.bits() as i64 - abs_b.bits() as i64);
    let (n, d) = if shift >= 0 { (abs_a << shift as usize, abs_b) } else { (abs_a, abs_b << (-shift) as usize) };
    let mut q = &n / &d;
    // A remainder must not let the rounding see a tie.
    if &q * &d != n {
        q |= BigInt::from(1);
    }
    let f = q.to_f64().unwrap_or(f64::INFINITY) * 2f64.powi(-shift as i32);
    if !f.is_finite() {
        return raise(T::OverflowError, "integer division result too large for a float");
    }
    Ok(if a.is_negative() != b.is_negative() { -f } else { f })
}

/// The numbers and texts among the operands, without what classes define.
fn builtin_binary(op: Op, a: &Val, b: &Val) -> R<Option<Val>> {
    let float = |v: &Val| -> R<Option<f64>> {
        Ok(match v {
            Val::Float(f) => Some(*f),
            Val::Int(i) => Some(*i as f64),
            Val::Bool(b) => Some(*b as i64 as f64),
            Val::Big(b) => Some(big_to_f64(b)?),
            _ => None,
        })
    };
    if matches!(a, Val::Float(_)) || matches!(b, Val::Float(_)) {
        let (Some(x), Some(y)) = (float(a)?, float(b)?) else {
            return Ok(None);
        };
        return Ok(Some(Val::Float(match op {
            Op::Add => x + y,
            Op::Sub => x - y,
            Op::Mul => x * y,
            Op::Div if y == 0.0 => return raise(T::ZeroDivisionError, "float division by zero"),
            Op::Div => x / y,
            Op::FloorDiv if y == 0.0 => return raise(T::ZeroDivisionError, "float floor division by zero"),
            Op::FloorDiv => float_floordiv(x, y),
            Op::Mod if y == 0.0 => return raise(T::ZeroDivisionError, "float modulo"),
            Op::Mod => float_mod(x, y),
            Op::Pow if x == 0.0 && y < 0.0 => {
                return raise(T::ZeroDivisionError, "0.0 cannot be raised to a negative power");
            }
            Op::Pow if x < 0.0 && x.is_finite() && y.is_finite() && y.fract() != 0.0 => {
                return raise(T::NotImplementedError, "complex numbers");
            }
            Op::Pow => {
                let r = x.powf(y);
                if r.is_infinite() && x.is_finite() && y.is_finite() {
                    return raise(T::OverflowError, "(34, 'Numerical result out of range')");
                }
                r
            }
            _ => return Ok(None),
        })));
    }
    let int = |v: &Val| match v {
        Val::Int(i) => Some(*i),
        Val::Bool(b) => Some(*b as i64),
        _ => None,
    };
    if let (Val::Bool(x), Val::Bool(y)) = (a, b) {
        match op {
            Op::And => return Ok(Some(Val::Bool(x & y))),
            Op::Or => return Ok(Some(Val::Bool(x | y))),
            Op::Xor => return Ok(Some(Val::Bool(x ^ y))),
            _ => {}
        }
    }
    if let (Some(x), Some(y)) = (int(a), int(b)) {
        let small = match op {
            Op::Add => x.checked_add(y),
            Op::Sub => x.checked_sub(y),
            Op::Mul => x.checked_mul(y),
            Op::FloorDiv | Op::Mod if y == 0 => {
                return raise(
                    T::ZeroDivisionError,
                    if op == Op::Mod { "integer modulo by zero" } else { "integer division or modulo by zero" },
                );
            }
            Op::FloorDiv => x.checked_div(y).map(|q| if x % y != 0 && (x < 0) != (y < 0) { q - 1 } else { q }),
            Op::Mod => x.checked_rem(y).map(|m| if m != 0 && (m < 0) != (y < 0) { m + y } else { m }),
            Op::And => Some(x & y),
            Op::Or => Some(x | y),
            Op::Xor => Some(x ^ y),
            Op::Shr if y >= 0 => Some(x >> y.min(63)),
            Op::Shl if (0..63).contains(&y) => x.checked_mul(1 << y),
            Op::Pow if y >= 0 => u32::try_from(y).ok().and_then(|y| x.checked_pow(y)),
            _ => None,
        };
        if let Some(v) = small {
            return Ok(Some(Val::Int(v)));
        }
    }
    let (Some(x), Some(y)) = (as_big(a), as_big(b)) else { return Ok(None) };
    Ok(Some(big(match op {
        Op::Add => x + y,
        Op::Sub => x - y,
        Op::Mul => x * y,
        Op::Div if y.is_zero() => return raise(T::ZeroDivisionError, "division by zero"),
        Op::Div => return big_div(&x, &y).map(|f| Some(Val::Float(f))),
        Op::FloorDiv if y.is_zero() => return raise(T::ZeroDivisionError, "integer division or modulo by zero"),
        Op::Mod if y.is_zero() => return raise(T::ZeroDivisionError, "integer modulo by zero"),
        Op::FloorDiv | Op::Mod => {
            let (mut q, mut r) = (&x / &y, &x % &y);
            if !r.is_zero() && r.is_negative() != y.is_negative() {
                q -= 1;
                r += &y;
            }
            if op == Op::Mod { r } else { q }
        }
        Op::And => x & y,
        Op::Or => x | y,
        Op::Xor => x ^ y,
        Op::Shl | Op::Shr if y.is_negative() => return raise(T::ValueError, "negative shift count"),
        Op::Shl => match y.to_usize().filter(|n| *n < 1 << 32) {
            Some(n) => x << n,
            None => return raise(T::OverflowError, "too many digits in integer"),
        },
        Op::Shr => x >> y.to_usize().unwrap_or(usize::MAX),
        Op::Pow if y.is_negative() => {
            return builtin_binary(op, &Val::Float(big_to_f64(&x)?), &Val::Float(big_to_f64(&y)?));
        }
        Op::Pow => match y.to_u32() {
            Some(n) => x.pow(n),
            None => return raise(T::OverflowError, "too many digits in integer"),
        },
        Op::MatMul => return Ok(None),
    })))
}

fn repeat(v: &Val, n: i64) -> R<Option<Val>> {
    let n = n.max(0) as usize;
    let check = |len: usize| match len.checked_mul(n) {
        Some(total) if total < 1 << 40 => Ok(()),
        _ => raise(T::MemoryError, ""),
    };
    Ok(Some(match v {
        Val::Str(s) => {
            check(s.len())?;
            Val::str(s.repeat(n))
        }
        Val::Bytes(b) => {
            check(b.len())?;
            Val::bytes(b.repeat(n))
        }
        Val::ByteArray(b) => {
            check(b.borrow().len())?;
            Val::ByteArray(Rc::new(b.borrow().repeat(n).into()))
        }
        Val::List(l) => {
            check(l.borrow().len())?;
            Val::list(repeated(&l.borrow(), n))
        }
        Val::Tuple(t) => {
            check(t.len())?;
            Val::tuple(repeated(t, n))
        }
        _ => return Ok(None),
    }))
}

fn containers(op: Op, a: &Val, b: &Val) -> R<Option<Val>> {
    Ok(Some(match (op, a, b) {
        (Op::Add, Val::Str(x), Val::Str(y)) => {
            let mut s = String::with_capacity(x.len() + y.len());
            s.push_str(x);
            s.push_str(y);
            Val::str(s)
        }
        (Op::Add, Val::Tuple(x), Val::Tuple(y)) => Val::tuple([&x[..], &y[..]].concat()),
        (Op::Add, Val::List(x), Val::List(y)) => Val::list([&x.borrow()[..], &y.borrow()[..]].concat()),
        (Op::Add, Val::Bytes(_), _) | (Op::Add, Val::ByteArray(_), _) => {
            let (Some(x), Some(y)) = (buffer(a), buffer(b)) else { return Ok(None) };
            let both = [&x[..], &y[..]].concat();
            if matches!(a, Val::Bytes(_)) { Val::bytes(both) } else { Val::ByteArray(Rc::new(both.into())) }
        }
        (Op::Add, Val::Dict(x), Val::Dict(y)) if matches!(x.kind, DictKind::Counter) => {
            return collections::counter_op(op, x, y).map(Some);
        }
        (Op::Sub | Op::And | Op::Or, Val::Dict(x), Val::Dict(y)) if matches!(x.kind, DictKind::Counter) => {
            return collections::counter_op(op, x, y).map(Some);
        }
        (Op::Mul, v, Val::Int(n)) | (Op::Mul, Val::Int(n), v) => return repeat(v, *n),
        (Op::Mul, v, Val::Bool(n)) | (Op::Mul, Val::Bool(n), v) => return repeat(v, *n as i64),
        (Op::Mod, Val::Str(s), v) => Val::str(format::percent(s, v)?),
        (Op::Mod, Val::Bytes(s), v) => Val::bytes(format::percent(&String::from_utf8_lossy(s), v)?),
        (Op::Or, Val::Dict(x), Val::Dict(y)) => {
            let mut out = x.map.borrow().copy();
            for e in y.map.borrow().iter() {
                out.insert(e.key.clone(), e.value.clone())?;
            }
            Val::dict(out)
        }
        (Op::Sub | Op::And | Op::Or | Op::Xor, x, y) => {
            let (Some(p), Some(q)) = (set_like(x)?, set_like(y)?) else { return Ok(None) };
            let out = match op {
                Op::Sub => p.difference(&q)?,
                Op::And => p.intersection(&q)?,
                Op::Xor => p.symmetric_difference(&q)?,
                _ => {
                    let mut out = p.copy()?;
                    out.merge(&q)?;
                    out
                }
            };
            if matches!(x, Val::FrozenSet(_)) { Val::frozenset(out) } else { Val::set(out) }
        }
        _ => return Ok(None),
    }))
}

/// The set that a set or a view of a dict stands for.
fn set_like(v: &Val) -> R<Option<Set>> {
    Ok(Some(match v {
        Val::Set(s) => s.borrow().clone(),
        Val::FrozenSet(s) => (**s).clone(),
        v => match v.as_native::<collections::View>() {
            Some(view) if view.is_set() => Set::from_vals(to_vec(v)?)?,
            _ => return Ok(None),
        },
    }))
}

pub fn binary(op: Op, a: &Val, b: &Val) -> R {
    if let Some(v) = builtin_binary(op, a, b)? {
        return Ok(v);
    }
    if let Some(v) = containers(op, a, b)? {
        return Ok(v);
    }
    let (name, reflected, _, sign) = op.names();
    let custom = |v: &Val| matches!(v, Val::Obj(_) | Val::Native(_) | Val::Class(_));
    if custom(a) || custom(b) {
        // The operand on the right goes first if its class derives from that on the left.
        let right_first = match (a, b) {
            (Val::Obj(x), Val::Obj(y)) => !Rc::ptr_eq(&x.cls, &y.cls) && y.cls.is_subclass(&x.cls),
            _ => false,
        };
        let attempt = |right: bool| -> R<Option<Val>> {
            let (this, other) = if right { (b, a) } else { (a, b) };
            let r = match this {
                Val::Obj(o) => match o.cls.find(if right { reflected } else { name }) {
                    Some(f) => call(&f, Args::from([this.clone(), other.clone()]))?,
                    None => return Ok(None),
                },
                Val::Native(n) => match n.binary(this, op, other, right)? {
                    Some(v) => v,
                    None => return Ok(None),
                },
                _ => return Ok(None),
            };
            Ok((!matches!(r, Val::NotImplemented)).then_some(r))
        };
        for right in [right_first, !right_first] {
            if let Some(v) = attempt(right)? {
                return Ok(v);
            }
        }
        let (x, y) = (a.plain(), b.plain());
        if !x.is(a) || !y.is(b) {
            return binary(op, &x, &y);
        }
        if op == Op::Or
            && let Some(v) = typing::union(a, b)
        {
            return Ok(v);
        }
    }
    if op == Op::Or
        && let Some(v) = typing::union(a, b)
    {
        return Ok(v);
    }
    match (op, a, b) {
        (Op::Add, Val::Str(_), _) => {
            return raise(T::TypeError, format!("can only concatenate str (not \"{}\") to str", type_name(b)));
        }
        (Op::Add, Val::List(_), _) => {
            return raise(T::TypeError, format!("can only concatenate list (not \"{}\") to list", type_name(b)));
        }
        (Op::Add, Val::Tuple(_), _) => {
            return raise(T::TypeError, format!("can only concatenate tuple (not \"{}\") to tuple", type_name(b)));
        }
        _ => {}
    }
    raise(T::TypeError, format!("unsupported operand type(s) for {sign}: '{}' and '{}'", type_name(a), type_name(b)))
}

/// `a op= b`: changes `a` itself where Python does.
pub fn inplace(op: Op, a: &Val, b: impl Opnd) -> R {
    let b = &b.val();
    match (op, a) {
        (Op::Add, Val::List(_)) => {
            list_extend(a, b)?;
            return Ok(a.clone());
        }
        (Op::Add, Val::ByteArray(x)) => {
            let Some(more) = buffer(b) else {
                return raise(T::TypeError, format!("can't concat {} to bytearray", type_name(b)));
            };
            x.borrow_mut().extend_from_slice(&more);
            return Ok(a.clone());
        }
        (Op::Mul, Val::List(x)) => {
            if let Val::Int(n) = b {
                let v = repeated(&x.borrow(), (*n).max(0) as usize);
                *x.borrow_mut() = v;
                return Ok(a.clone());
            }
        }
        (Op::Or, Val::Dict(x)) if !matches!(x.kind, DictKind::Counter) => {
            call_method(a, S::update, Args::from([b.clone()]))?;
            return Ok(a.clone());
        }
        (Op::Or | Op::Sub | Op::And | Op::Xor, Val::Set(x)) => {
            let Some(other) = set_like(b)? else {
                return raise(
                    T::TypeError,
                    format!("unsupported operand type(s) for {}=: 'set' and '{}'", op.names().3, type_name(b)),
                );
            };
            match op {
                Op::Or => x.borrow_mut().merge(&other)?,
                Op::Sub => x.borrow_mut().difference_update(&other)?,
                Op::And => {
                    let v = x.borrow().intersection(&other)?;
                    *x.borrow_mut() = v;
                }
                _ => {
                    // Updates in place, element by element.
                    let mut set = x.borrow_mut();
                    for (h, v) in other.entries() {
                        if !set.remove_hashed(h, v)? {
                            set.add_hashed(h, v.clone())?;
                        }
                    }
                }
            }
            return Ok(a.clone());
        }
        (_, Val::Obj(o)) => {
            if let Some(f) = o.cls.find(op.names().2) {
                let r = call(&f, Args::from([a.clone(), b.clone()]))?;
                if !matches!(r, Val::NotImplemented) {
                    return Ok(r);
                }
            }
        }
        (_, Val::Native(n)) => {
            if let Some(v) = n.call_method(a, op.names().2, &mut Args::from([b.clone()]))? {
                return Ok(v);
            }
        }
        _ => {}
    }
    binary(op, a, b)
}

#[inline]
pub fn neg(a: impl Opnd) -> R {
    match a.num() {
        Num::F(f) => Ok(Val::Float(-f)),
        Num::I(i) if i != i64::MIN => Ok(Val::Int(-i)),
        _ => unary('-', &a.val()),
    }
}

pub fn pos(a: impl Opnd) -> R {
    unary('+', &a.val())
}

pub fn invert(a: impl Opnd) -> R {
    unary('~', &a.val())
}

fn unary(op: char, a: &Val) -> R {
    match a {
        Val::Bool(b) => return unary(op, &Val::Int(*b as i64)),
        Val::Int(i) => {
            return Ok(match op {
                '-' => big(-BigInt::from(*i)),
                '~' => Val::Int(!i),
                _ => a.clone(),
            });
        }
        Val::Big(b) => {
            return Ok(match op {
                '-' => big(-&**b),
                '~' => big(!&**b),
                _ => a.clone(),
            });
        }
        Val::Float(f) if op != '~' => return Ok(Val::Float(if op == '-' { -f } else { *f })),
        Val::Obj(o) => {
            let name = match op {
                '-' => S::__neg__,
                '~' => S::__invert__,
                _ => S::__pos__,
            };
            if let Some(f) = o.cls.find(name) {
                return call1(&f, a.clone());
            }
            if o.cls.payload.get().is_some() {
                return unary(op, &a.plain());
            }
        }
        Val::Native(n) => {
            if let Some(v) = n.unary(a, op)? {
                return Ok(v);
            }
        }
        _ => {}
    }
    raise(T::TypeError, format!("bad operand type for unary {op}: '{}'", type_name(a)))
}

/// Integers and floats compare by their exact values.
fn int_float(i: i64, f: f64) -> Option<Ordering> {
    if i.unsigned_abs() <= 1 << 53 {
        return (i as f64).partial_cmp(&f);
    }
    if f.is_nan() {
        return None;
    }
    if f >= 9223372036854775808.0 {
        return Some(Ordering::Less);
    }
    if f < -9223372036854775808.0 {
        return Some(Ordering::Greater);
    }
    let whole = f.trunc() as i64;
    Some(i.cmp(&whole).then_with(|| 0.0f64.partial_cmp(&(f - f.trunc())).unwrap_or(Ordering::Equal)))
}

macro_rules! orderings {
    ($($name:ident $value:ident $cmp:ident $sign:tt;)*) => { $(
        #[inline]
        pub fn $name(a: impl Opnd, b: impl Opnd) -> R<bool> {
            match (a.num(), b.num()) {
                (Num::F(a), Num::F(b)) => Ok(a $sign b),
                (Num::I(a), Num::I(b)) => Ok(a $sign b),
                (Num::F(a), Num::I(b)) if b.unsigned_abs() <= 1 << 53 => Ok(a $sign b as f64),
                (Num::I(a), Num::F(b)) if a.unsigned_abs() <= 1 << 53 => Ok((a as f64) $sign b),
                _ => truthy(&compare(Cmp::$cmp, &a.val(), &b.val())?),
            }
        }
        /// The same where the result is a value: arrays compare to arrays.
        #[inline]
        pub fn $value(a: impl Opnd, b: impl Opnd) -> R {
            match (a.num(), b.num()) {
                (Num::Other, _) | (_, Num::Other) => compare(Cmp::$cmp, &a.val(), &b.val()),
                _ => Ok(Val::Bool($name(a, b)?)),
            }
        }
    )* };
}
orderings! {
    lt lt_v Lt <;
    le le_v Le <=;
    gt gt_v Gt >;
    ge ge_v Ge >=;
}

pub fn compare(op: Cmp, a: &Val, b: &Val) -> R {
    if matches!(op, Cmp::Eq | Cmp::Ne) {
        return equality(a, b, op == Cmp::Ne);
    }
    if let Some(o) = builtin_order(op, a, b)? {
        return Ok(Val::Bool(o));
    }
    for (this, other, op) in [(a, b, op), (b, a, op.swapped())] {
        let r = match this {
            Val::Obj(o) => match o.cls.find(op.name()) {
                Some(f) => call(&f, Args::from([this.clone(), other.clone()]))?,
                None => match dataclass::order(op, this, other)? {
                    Some(b) => Val::Bool(b),
                    None => continue,
                },
            },
            Val::Native(n) => match n.compare(this, op, other)? {
                Some(v) => v,
                None => continue,
            },
            _ => continue,
        };
        if !matches!(r, Val::NotImplemented) {
            return Ok(r);
        }
    }
    let (x, y) = (a.plain(), b.plain());
    if !x.is(a) || !y.is(b) {
        return compare(op, &x, &y);
    }
    raise(
        T::TypeError,
        format!("'{}' not supported between instances of '{}' and '{}'", op.sign(), type_name(a), type_name(b)),
    )
}

fn builtin_order(op: Cmp, a: &Val, b: &Val) -> R<Option<bool>> {
    let number = |v: &Val| match v {
        Val::Bool(b) => Val::Int(*b as i64),
        v => v.clone(),
    };
    Ok(Some(match (a, b) {
        (Val::Str(x), Val::Str(y)) => op.holds(x.as_bytes().cmp(y.as_bytes())),
        (
            Val::Bool(_) | Val::Int(_) | Val::Float(_) | Val::Big(_),
            Val::Bool(_) | Val::Int(_) | Val::Float(_) | Val::Big(_),
        ) => {
            let o = match (&number(a), &number(b)) {
                (Val::Int(x), Val::Int(y)) => Some(x.cmp(y)),
                (Val::Float(x), Val::Float(y)) => x.partial_cmp(y),
                (Val::Int(x), Val::Float(y)) => int_float(*x, *y),
                (Val::Float(x), Val::Int(y)) => int_float(*y, *x).map(Ordering::reverse),
                (x, y) => {
                    let big_float = |b: &BigInt, f: f64| {
                        if f.is_nan() {
                            None
                        } else {
                            Some(b.to_f64().unwrap_or(f64::INFINITY).partial_cmp(&f).unwrap_or(Ordering::Equal))
                        }
                    };
                    match (x, y) {
                        (Val::Big(x), Val::Float(y)) => big_float(x, *y),
                        (Val::Float(x), Val::Big(y)) => big_float(y, *x).map(Ordering::reverse),
                        _ => as_big(x).zip(as_big(y)).map(|(x, y)| x.cmp(&y)),
                    }
                }
            };
            o.is_some_and(|o| op.holds(o))
        }
        (Val::Tuple(x), Val::Tuple(y)) => return sequence_order(op, x, y).map(Some),
        (Val::List(x), Val::List(y)) => {
            let (x, y) = (x.borrow().clone(), y.borrow().clone());
            return sequence_order(op, &x, &y).map(Some);
        }
        (Val::Bytes(_) | Val::ByteArray(_), _) => match (buffer(a), buffer(b)) {
            (Some(x), Some(y)) => op.holds(x[..].cmp(&y[..])),
            _ => return Ok(None),
        },
        (Val::Set(_) | Val::FrozenSet(_) | Val::Native(_), Val::Set(_) | Val::FrozenSet(_) | Val::Native(_)) => {
            let (Some(x), Some(y)) = (set_like(a)?, set_like(b)?) else { return Ok(None) };
            match op {
                Cmp::Le => x.is_subset(&y)?,
                Cmp::Lt => x.len() < y.len() && x.is_subset(&y)?,
                Cmp::Ge => y.is_subset(&x)?,
                _ => y.len() < x.len() && y.is_subset(&x)?,
            }
        }
        _ => return Ok(None),
    }))
}

/// The first items that differ decide.
pub fn sequence_order(op: Cmp, x: &[Val], y: &[Val]) -> R<bool> {
    for (a, b) in x.iter().zip(y) {
        if !a.is(b) && !eq(a, b)? {
            return truthy(&compare(op, a, b)?);
        }
        if let Val::Float(f) = a
            && f.is_nan()
        {
            return Ok(false);
        }
    }
    Ok(op.holds(x.len().cmp(&y.len())))
}

fn slices_eq(x: &[Val], y: &[Val]) -> R<bool> {
    if x.len() != y.len() {
        return Ok(false);
    }
    for (a, b) in x.iter().zip(y) {
        if !(a.is(b) || eq(a, b)?) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Equality of builtin values, or `None` if a class has to decide.
fn builtin_eq(a: &Val, b: &Val) -> R<Option<bool>> {
    Ok(Some(match (a, b) {
        (Val::Int(x), Val::Int(y)) => x == y,
        (Val::Float(x), Val::Float(y)) => x == y,
        (Val::Str(x), Val::Str(y)) => x == y,
        (Val::None, Val::None) => true,
        (Val::Bool(x), Val::Bool(y)) => x == y,
        (Val::Obj(_) | Val::Native(_), _) | (_, Val::Obj(_) | Val::Native(_)) => return Ok(None),
        (
            Val::Bool(_) | Val::Int(_) | Val::Float(_) | Val::Big(_),
            Val::Bool(_) | Val::Int(_) | Val::Float(_) | Val::Big(_),
        ) => builtin_order(Cmp::Eq, a, b)?.unwrap_or(false),
        (Val::Tuple(x), Val::Tuple(y)) => {
            x.ptr_eq(y) && !x.iter().any(|v| matches!(v, Val::Float(f) if f.is_nan())) || slices_eq(x, y)?
        }
        (Val::List(x), Val::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return Ok(Some(true));
            }
            let (x, y) = (x.borrow(), y.borrow());
            // Comparing objects may run code that changes the lists.
            if x.len() != y.len() {
                return Ok(Some(false));
            }
            let (p, q) = (x.clone(), y.clone());
            drop((x, y));
            slices_eq(&p, &q)?
        }
        (Val::Dict(x), Val::Dict(y)) => {
            if Rc::ptr_eq(x, y) {
                return Ok(Some(true));
            }
            let (p, q) = (x.map.borrow(), y.map.borrow());
            if matches!((&x.kind, &y.kind), (DictKind::Counter, DictKind::Counter)) {
                return collections::counter_eq(&p, &q).map(Some);
            }
            if p.len() != q.len() {
                return Ok(Some(false));
            }
            if matches!((&x.kind, &y.kind), (DictKind::Ordered, DictKind::Ordered)) {
                for (a, b) in p.keys().zip(q.keys()) {
                    if !eq(a, b)? {
                        return Ok(Some(false));
                    }
                }
            }
            for e in p.iter() {
                match q.get(&e.key)? {
                    Some(v) if v.is(&e.value) || eq(&e.value, v)? => {}
                    _ => return Ok(Some(false)),
                }
            }
            true
        }
        (Val::Set(_) | Val::FrozenSet(_), Val::Set(_) | Val::FrozenSet(_)) => {
            let (Some(x), Some(y)) = (set_like(a)?, set_like(b)?) else { return Ok(Some(false)) };
            x.len() == y.len() && x.is_subset(&y)?
        }
        (Val::Bytes(_) | Val::ByteArray(_), Val::Bytes(_) | Val::ByteArray(_)) => buffer(a) == buffer(b),
        (Val::Range(x), Val::Range(y)) => {
            let (n, m) = (range_len(x), range_len(y));
            n == m && (n == 0 || x[0] == y[0] && (n == 1 || x[2] == y[2]))
        }
        (Val::Slice(x), Val::Slice(y)) => slices_eq(&x[..], &y[..])?,
        (Val::Method(x), Val::Method(y)) => x.0.is(&y.0) && x.1.is(&y.1),
        _ => a.is(b),
    }))
}

fn equality(a: &Val, b: &Val, negate: bool) -> R {
    if let Some(b) = builtin_eq(a, b)? {
        return Ok(Val::Bool(b != negate));
    }
    for (this, other) in [(a, b), (b, a)] {
        let r = match this {
            Val::Obj(o) => {
                if negate && let Some(f) = o.cls.find(S::__ne__) {
                    let r = call(&f, Args::from([this.clone(), other.clone()]))?;
                    if !matches!(r, Val::NotImplemented) {
                        return Ok(r);
                    }
                }
                match o.cls.find(S::__eq__) {
                    Some(f) => call(&f, Args::from([this.clone(), other.clone()]))?,
                    None => match dataclass::equal(this, other)? {
                        Some(b) => Val::Bool(b),
                        None => continue,
                    },
                }
            }
            Val::Native(n) => {
                if negate && let Some(v) = n.compare(this, Cmp::Ne, other)? {
                    return Ok(v);
                }
                match n.eq(this, other)? {
                    Some(v) => v,
                    None => continue,
                }
            }
            _ => continue,
        };
        if !matches!(r, Val::NotImplemented) {
            return if negate { Ok(Val::Bool(!truthy(&r)?)) } else { Ok(r) };
        }
    }
    if a.is(b) {
        return Ok(Val::Bool(!negate));
    }
    let (x, y) = (a.plain(), b.plain());
    if !x.is(a) || !y.is(b) {
        return equality(&x, &y, negate);
    }
    if let (Some(x), Some(y)) = (set_like(a)?, set_like(b)?) {
        return Ok(Val::Bool((x.len() == y.len() && x.is_subset(&y)?) != negate));
    }
    Ok(Val::Bool(negate))
}

#[inline]
pub fn eq(a: impl Opnd, b: impl Opnd) -> R<bool> {
    match (a.num(), b.num()) {
        (Num::I(a), Num::I(b)) => Ok(a == b),
        (Num::F(a), Num::F(b)) => Ok(a == b),
        _ => truthy(&equality(&a.val(), &b.val(), false)?),
    }
}

#[inline]
pub fn ne(a: impl Opnd, b: impl Opnd) -> R<bool> {
    match (a.num(), b.num()) {
        (Num::I(a), Num::I(b)) => Ok(a != b),
        (Num::F(a), Num::F(b)) => Ok(a != b),
        _ => truthy(&equality(&a.val(), &b.val(), true)?),
    }
}

pub fn eq_v(a: impl Opnd, b: impl Opnd) -> R {
    equality(&a.val(), &b.val(), false)
}

pub fn ne_v(a: impl Opnd, b: impl Opnd) -> R {
    equality(&a.val(), &b.val(), true)
}

/// `v == "text"` without making a string.
#[inline]
pub fn eq_str(v: &Val, s: &str) -> R<bool> {
    match v {
        Val::Str(t) => Ok(&**t == s),
        Val::Obj(_) | Val::Native(_) => eq(v, s),
        _ => Ok(false),
    }
}

#[inline]
pub fn truthy(v: &Val) -> R<bool> {
    Ok(match v {
        Val::Bool(b) => *b,
        Val::None => false,
        Val::Int(i) => *i != 0,
        Val::Float(f) => *f != 0.0,
        Val::Str(s) => !s.is_empty(),
        Val::Tuple(t) => !t.is_empty(),
        Val::List(l) => !l.borrow().is_empty(),
        Val::Dict(d) => !d.map.borrow().is_empty(),
        _ => return truthy_other(v),
    })
}

fn truthy_other(v: &Val) -> R<bool> {
    Ok(match v {
        Val::Bytes(b) => !b.is_empty(),
        Val::ByteArray(b) => !b.borrow().is_empty(),
        Val::Set(s) => !s.borrow().is_empty(),
        Val::FrozenSet(s) => !s.is_empty(),
        Val::Range(r) => range_len(r) > 0,
        Val::Native(n) => n.truthy()?,
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__bool__) {
                return truthy(&call1(&f, v.clone())?);
            }
            if let Some(f) = o.cls.find(S::__len__) {
                return truthy(&call1(&f, v.clone())?);
            }
            match o.cls.payload.get() {
                Some(t) if !cls(t).derives(T::BaseException) => truthy(&v.plain())?,
                _ => true,
            }
        }
        _ => true,
    })
}

/// `hash(v)`
pub fn hash_of(v: &Val) -> R<i64> {
    Ok(match v {
        Val::Str(s) => s.hash(),
        Val::Int(i) => hash::int(*i),
        Val::Bool(b) => *b as i64,
        Val::Float(f) => hash::float(*f),
        Val::Big(b) => {
            let (sign, digits) = b.to_u32_digits();
            hash::big(&digits, sign == num_bigint::Sign::Minus)
        }
        Val::None => hash::NONE,
        Val::Tuple(t) => {
            let mut all = smallvec::SmallVec::<[i64; 8]>::new();
            for v in t.iter() {
                all.push(hash_of(v)?);
            }
            hash::tuple(all.into_iter())
        }
        Val::Bytes(b) => hash::bytes(b),
        Val::FrozenSet(s) => {
            hash::frozenset(s.entries().map(|(h, _)| h).collect::<Vec<_>>().into_iter(), s.mask(), s.fill())
        }
        Val::List(_) | Val::Dict(_) | Val::Set(_) | Val::ByteArray(_) => {
            return raise(T::TypeError, format!("unhashable type: '{}'", type_name(v)));
        }
        Val::Slice(s) => hash_of(&Val::tuple(s.to_vec()))?,
        Val::Range(r) => hash_of(&Val::tuple([r[0].into(), r[1].into(), r[2].into()]))?,
        Val::Method(m) => hash_of(&m.0)? ^ hash_of(&m.1)?,
        Val::Obj(o) => match o.cls.find(S::__hash__) {
            Some(Val::None) => return raise(T::TypeError, format!("unhashable type: '{}'", type_name(v))),
            Some(f) => match call1(&f, v.clone())? {
                Val::Int(i) => hash::int(i),
                other => hash_of(&other)?,
            },
            None if o.cls.on_enum() && o.cls.payload.get().is_none() => hash_of(&o.get(S::_name_).unwrap_or_default())?,
            None => match dataclass::hash(v)? {
                Some(h) => h,
                None => match o.cls.payload.get() {
                    Some(t) if !cls(t).derives(T::BaseException) => hash_of(&v.plain())?,
                    _ => o.id as i64,
                },
            },
        },
        Val::Native(n) => match n.hash()? {
            Some(h) => h,
            None => address_hash(v),
        },
        _ => address_hash(v),
    })
}

fn address_hash(v: &Val) -> i64 {
    (v.address().unwrap_or(0) >> 4) as i64
}

pub fn range_len(r: &[i64; 3]) -> usize {
    let [start, stop, step] = *r;
    let span = if step > 0 { stop as i128 - start as i128 } else { start as i128 - stop as i128 };
    if span <= 0 { 0 } else { ((span - 1) / (step as i128).abs() + 1) as usize }
}

/// The bytes of an object that has some.
pub fn buffer(v: &Val) -> Option<std::borrow::Cow<'_, [u8]>> {
    match v {
        Val::Bytes(b) => Some(b[..].into()),
        Val::ByteArray(b) => Some(b.borrow().clone().into()),
        Val::Obj(o) if o.cls.payload.get() == Some(T::Bytes) => buffer(&v.plain()).map(|b| b.into_owned().into()),
        v => v.as_native::<io::MemoryView>().map(|m| m.bytes().into()),
    }
}

fn repeated(items: &[Val], n: usize) -> Vec<Val> {
    std::iter::repeat_n(items, n).flatten().cloned().collect()
}
