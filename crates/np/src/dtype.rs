//! Types of elements and how they combine.

use py::{Args, Class, Cmp, Native, R, Sym, T, Val, raise};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub enum Dt {
    Bool,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F16,
    F32,
    F64,
}
use Dt::*;

pub const ALL: [Dt; 12] = [Bool, I8, U8, I16, U16, I32, U32, I64, U64, F16, F32, F64];

impl Dt {
    pub fn size(self) -> usize {
        match self {
            Bool | I8 | U8 => 1,
            I16 | U16 | F16 => 2,
            I32 | U32 | F32 => 4,
            I64 | U64 | F64 => 8,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Bool => "bool",
            I8 => "int8",
            U8 => "uint8",
            I16 => "int16",
            U16 => "uint16",
            I32 => "int32",
            U32 => "uint32",
            I64 => "int64",
            U64 => "uint64",
            F16 => "float16",
            F32 => "float32",
            F64 => "float64",
        }
    }

    /// The code of the `struct` module, which buffers and `dtype.char` use.
    pub fn char(self) -> char {
        match self {
            Bool => '?',
            I8 => 'b',
            U8 => 'B',
            I16 => 'h',
            U16 => 'H',
            I32 => 'i',
            U32 => 'I',
            I64 => 'l',
            U64 => 'L',
            F16 => 'e',
            F32 => 'f',
            F64 => 'd',
        }
    }

    pub fn kind(self) -> char {
        match self {
            Bool => 'b',
            I8 | I16 | I32 | I64 => 'i',
            U8 | U16 | U32 | U64 => 'u',
            _ => 'f',
        }
    }

    pub fn is_float(self) -> bool {
        self >= F16
    }

    pub fn is_int(self) -> bool {
        self != Bool && !self.is_float()
    }

    pub fn typestr(self) -> String {
        let order = if self.size() == 1 { '|' } else { '<' };
        format!("{order}{}{}", self.kind(), self.size())
    }

    /// The type that holds both without loss, as NumPy has it.
    pub fn with(self, other: Dt) -> Dt {
        let (a, b) = if self <= other { (self, other) } else { (other, self) };
        if a == b || a == Bool {
            return b;
        }
        if b.is_float() {
            return match (a, b) {
                (a, b) if a.is_float() => b.max(a),
                (_, F64) => F64,
                (a, b) if a.size() == 1 => b,
                (a, _) if a.size() == 2 => F32,
                _ => F64,
            };
        }
        let (sa, sb) = (a.kind() == 'i', b.kind() == 'i');
        if sa == sb {
            return if a.size() >= b.size() { a } else { b };
        }
        let (signed, unsigned) = if sa { (a, b) } else { (b, a) };
        if signed.size() > unsigned.size() {
            return signed;
        }
        match unsigned.size() {
            1 => I16,
            2 => I32,
            4 => I64,
            _ => F64,
        }
    }

    /// What `sqrt` and the like give for this type.
    pub fn to_float(self) -> Dt {
        match self {
            Bool | I8 | U8 => F16,
            I16 | U16 => F32,
            I32 | U32 | I64 | U64 => F64,
            f => f,
        }
    }

    pub fn class(self) -> Rc<Class> {
        CLASSES.with(|c| c[self as usize].clone())
    }
}

thread_local! {
    /// `generic`, `number`, `integer`, `signedinteger`, `unsignedinteger`, `inexact`, `floating`
    static ABSTRACT: [Rc<Class>; 7] = {
        let make = |name: &str, base: Option<&Rc<Class>>| Class::native(name, "numpy", base.into_iter().cloned().collect());
        let generic = make("generic", None);
        let number = make("number", Some(&generic));
        let integer = make("integer", Some(&number));
        let signed = make("signedinteger", Some(&integer));
        let unsigned = make("unsignedinteger", Some(&integer));
        let inexact = make("inexact", Some(&number));
        let floating = make("floating", Some(&inexact));
        [generic, number, integer, signed, unsigned, inexact, floating]
    };
    static CLASSES: [Rc<Class>; 12] = ABSTRACT.with(|a| {
        ALL.map(|d| {
            let mut bases = vec![a[match d.kind() {
                'b' => 0,
                'i' => 3,
                'u' => 4,
                _ => 6,
            }].clone()];
            if d == F64 {
                bases.push(py::cls(T::Float));
            }
            let c = Class::native(d.name(), "numpy", bases);
            c.make.set(Some(crate::scalar::make));
            c
        })
    });
}

pub fn abstract_class(name: &str) -> Option<Val> {
    ABSTRACT.with(|a| a.iter().find(|c| &*c.name == name).map(|c| Val::Class(c.clone())))
}

pub fn class_dt(c: &Rc<Class>) -> Option<Dt> {
    CLASSES.with(|all| all.iter().position(|x| Rc::ptr_eq(x, c)).map(|i| ALL[i]))
}

/// `numpy.dtype`
pub struct Dtype(pub Dt);

/// Reads whatever may stand for a type.
pub fn dt_of(v: &Val) -> R<Dt> {
    if let Some(d) = v.as_native::<Dtype>() {
        return Ok(d.0);
    }
    match v {
        Val::Class(c) => {
            if let Some(d) = class_dt(c) {
                return Ok(d);
            }
            match c.builtin {
                Some(T::Float) => return Ok(F64),
                Some(T::Int) => return Ok(I64),
                Some(T::Bool) => return Ok(Bool),
                _ => {}
            }
        }
        Val::Str(s) => {
            let t = s.trim_start_matches(['<', '|', '=']);
            for d in ALL {
                if t == d.name()
                    || t == format!("{}{}", d.kind(), d.size())
                    || t.len() == 1 && t == d.char().to_string()
                {
                    return Ok(d);
                }
            }
            match t {
                "b1" => return Ok(Bool),
                "int" => return Ok(I64),
                "float" => return Ok(F64),
                _ => {}
            }
        }
        Val::None => return Ok(F64),
        _ => {}
    }
    raise(T::TypeError, format!("Cannot interpret '{}' as a data type", &*py::repr(v)?))
}

impl Native for Dtype {
    fn class(&self) -> Rc<Class> {
        dtype_class()
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        let d = self.0;
        Ok(Some(match &*name.name() {
            "itemsize" => d.size().into(),
            "name" => d.name().into(),
            "kind" => d.kind().to_string().into(),
            "char" => d.char().to_string().into(),
            "str" => d.typestr().into(),
            "type" => Val::Class(d.class()),
            "shape" => Val::tuple(vec![]),
            "ndim" => 0i64.into(),
            "byteorder" => if d.size() == 1 { "|" } else { "=" }.into(),
            _ => return Ok(None),
        }))
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        let same = !other.is_none() && dt_of(other).is_ok_and(|d| d == self.0);
        Ok(Some(Val::Bool(same)))
    }
    fn compare(&self, _: &Val, _: Cmp, _: &Val) -> R<Option<Val>> {
        Ok(None)
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(Some(self.0 as i64 + 71))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("dtype('{}')", self.0.name()))
    }
    fn str(&self) -> R<String> {
        Ok(self.0.name().into())
    }
}

pub fn dtype_class() -> Rc<Class> {
    thread_local! {
        static CLASS: Rc<Class> = {
            let c = Class::native("dtype", "numpy", vec![]);
            c.make.set(Some(|_, args: Args| {
                let [v, ..] = args.bind("dtype", ["dtype", "align", "copy"], 1)?;
                Ok(Val::native(Dtype(dt_of(&v)?)))
            }));
            c
        };
    }
    CLASS.with(Rc::clone)
}

/// A type of Rust that holds elements.
pub trait Elem: Copy + Default + PartialEq + PartialOrd + 'static {
    const DT: Dt;
    fn f(self) -> f64;
    fn i(self) -> i64;
    fn from_f(v: f64) -> Self;
    fn from_i(v: i64) -> Self;
    fn from_u(v: u64) -> Self {
        Self::from_i(v as i64)
    }
    fn is_nan(self) -> bool {
        false
    }
    fn val(self) -> N;
}

/// One number of any type.
#[derive(Clone, Copy, Debug)]
pub enum N {
    B(bool),
    I(i64),
    U(u64),
    F(f64),
}

/// How a processor turns a float into an integer: what does not fit becomes
/// the least one.
fn whole(v: f64) -> i64 {
    if v >= -9223372036854775808.0 && v < 9223372036854775808.0 { v as i64 } else { i64::MIN }
}

fn whole32(v: f64) -> i32 {
    if v > -2147483649.0 && v < 2147483648.0 { v as i32 } else { i32::MIN }
}

macro_rules! ints {
    ($($t:ident $d:ident $n:ident $w:ident $from:expr),* $(,)?) => {$(
        impl Elem for $t {
            const DT: Dt = $d;
            fn f(self) -> f64 {
                self as f64
            }
            fn i(self) -> i64 {
                self as i64
            }
            fn from_f(v: f64) -> $t {
                let from: fn(f64) -> $t = $from;
                from(v)
            }
            fn from_i(v: i64) -> $t {
                v as $t
            }
            fn val(self) -> N {
                N::$n(self as $w)
            }
        }
    )*};
}

ints! {
    i8 I8 I i64 |v| whole32(v) as i8,
    u8 U8 I i64 |v| whole32(v) as u8,
    i16 I16 I i64 |v| whole32(v) as i16,
    u16 U16 I i64 |v| whole32(v) as u16,
    i32 I32 I i64 whole32,
    u32 U32 I i64 |v| whole(v) as u32,
    i64 I64 I i64 whole,
    u64 U64 U u64 |v| if v >= 9223372036854775808.0 { v as u64 } else { whole(v) as u64 },
}

impl Elem for bool {
    const DT: Dt = Bool;
    fn f(self) -> f64 {
        self as i64 as f64
    }
    fn i(self) -> i64 {
        self as i64
    }
    fn from_f(v: f64) -> bool {
        v != 0.0
    }
    fn from_i(v: i64) -> bool {
        v != 0
    }
    fn val(self) -> N {
        N::B(self)
    }
}

impl Elem for f64 {
    const DT: Dt = F64;
    fn f(self) -> f64 {
        self
    }
    fn i(self) -> i64 {
        whole(self)
    }
    fn from_f(v: f64) -> f64 {
        v
    }
    fn from_i(v: i64) -> f64 {
        v as f64
    }
    fn from_u(v: u64) -> f64 {
        v as f64
    }
    fn is_nan(self) -> bool {
        self != self
    }
    fn val(self) -> N {
        N::F(self)
    }
}

impl Elem for f32 {
    const DT: Dt = F32;
    fn f(self) -> f64 {
        self as f64
    }
    fn i(self) -> i64 {
        whole(self as f64)
    }
    fn from_f(v: f64) -> f32 {
        v as f32
    }
    fn from_i(v: i64) -> f32 {
        v as f32
    }
    fn from_u(v: u64) -> f32 {
        v as f32
    }
    fn is_nan(self) -> bool {
        self != self
    }
    fn val(self) -> N {
        N::F(self as f64)
    }
}

pub use half::f16;
impl Elem for f16 {
    const DT: Dt = F16;
    fn f(self) -> f64 {
        self.to_f64()
    }
    fn i(self) -> i64 {
        whole(self.to_f64())
    }
    fn from_f(v: f64) -> f16 {
        f16::from_f64(v)
    }
    fn from_i(v: i64) -> f16 {
        f16::from_f64(v as f64)
    }
    fn from_u(v: u64) -> f16 {
        f16::from_f64(v as f64)
    }
    fn is_nan(self) -> bool {
        f16::is_nan(self)
    }
    fn val(self) -> N {
        N::F(self.to_f64())
    }
}

#[inline]
pub fn cast<A: Elem, B: Elem>(a: A) -> B {
    if A::DT.is_float() {
        B::from_f(a.f())
    } else if A::DT == U64 {
        B::from_u(a.i() as u64)
    } else {
        B::from_i(a.i())
    }
}

impl N {
    pub fn to<B: Elem>(self) -> B {
        match self {
            N::B(b) => B::from_i(b as i64),
            N::I(i) => B::from_i(i),
            N::U(u) => B::from_u(u),
            N::F(f) => B::from_f(f),
        }
    }

    /// The plain Python number.
    pub fn plain(self) -> Val {
        match self {
            N::B(b) => Val::Bool(b),
            N::I(i) => Val::Int(i),
            N::U(u) => u.into(),
            N::F(f) => Val::Float(f),
        }
    }
}

/// Runs code with `$t` as the type of the elements.
#[macro_export]
macro_rules! typed {
    ($d:expr, $t:ident => $e:expr) => {
        match $d {
            $crate::dtype::Dt::Bool => {
                type $t = bool;
                $e
            }
            $crate::dtype::Dt::I8 => {
                type $t = i8;
                $e
            }
            $crate::dtype::Dt::U8 => {
                type $t = u8;
                $e
            }
            $crate::dtype::Dt::I16 => {
                type $t = i16;
                $e
            }
            $crate::dtype::Dt::U16 => {
                type $t = u16;
                $e
            }
            $crate::dtype::Dt::I32 => {
                type $t = i32;
                $e
            }
            $crate::dtype::Dt::U32 => {
                type $t = u32;
                $e
            }
            $crate::dtype::Dt::I64 => {
                type $t = i64;
                $e
            }
            $crate::dtype::Dt::U64 => {
                type $t = u64;
                $e
            }
            $crate::dtype::Dt::F16 => {
                type $t = $crate::dtype::f16;
                $e
            }
            $crate::dtype::Dt::F32 => {
                type $t = f32;
                $e
            }
            $crate::dtype::Dt::F64 => {
                type $t = f64;
                $e
            }
        }
    };
}
