//! Rust's values as Python's and back, with the types that PyO3 accepts.

use crate::types::{PyAny, PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple, PyTypeInfo, cast_error};
use crate::{Bound, Py, PyClass, PyErr, PyRef, PyRefMut, PyResult, Python, impl_};
use py::{T, Val};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;

pub trait FromPyObject: Sized {
    fn from_val(v: &Val) -> PyResult<Self>;
}

pub trait IntoPyObject<'py>: Sized {
    type Target;
    fn into_val(self) -> PyResult<Val>;
    fn into_pyobject(self, _: Python<'py>) -> PyResult<Bound<'py, Self::Target>> {
        Ok(Bound::new_val(self.into_val()?))
    }
    /// A `Vec` of these: a list, but `bytes` for `u8`.
    fn many_into_val(items: impl IntoIterator<Item = Self>) -> PyResult<Val> {
        Ok(Val::list(items.into_iter().map(Self::into_val).collect::<PyResult<_>>()?))
    }
}

fn err<X>(kind: T, message: impl Into<Box<str>>) -> PyResult<X> {
    Err(PyErr(py::exc(kind, message)))
}

macro_rules! integers {
    ($($t:ident)*) => {$(
        impl FromPyObject for $t {
            fn from_val(v: &Val) -> PyResult<$t> {
                let n: i128 = match v {
                    Val::Int(i) => *i as i128,
                    Val::Bool(b) => *b as i128,
                    Val::Big(b) => match i128::try_from(&**b) {
                        Ok(n) => n,
                        Err(_) => return err(T::OverflowError, "Python int too large to convert to C long"),
                    },
                    v => py::index_of(v)? as i128,
                };
                match $t::try_from(n) {
                    Ok(n) => Ok(n),
                    Err(_) if n < 0 && $t::MIN == 0 => err(T::OverflowError, "can't convert negative int to unsigned"),
                    Err(_) => err(T::OverflowError, "Python int too large to convert to C long"),
                }
            }
        }
        integers!(@into $t);
    )*};
    (@into u8) => {
        impl<'py> IntoPyObject<'py> for u8 {
            type Target = PyInt;
            fn into_val(self) -> PyResult<Val> {
                Ok(Val::Int(self as i64))
            }
            fn many_into_val(items: impl IntoIterator<Item = u8>) -> PyResult<Val> {
                Ok(Val::bytes(items.into_iter().collect::<Vec<u8>>()))
            }
        }
    };
    (@into $t:ident) => {
        impl<'py> IntoPyObject<'py> for $t {
            type Target = PyInt;
            fn into_val(self) -> PyResult<Val> {
                Ok(match i64::try_from(self) {
                    Ok(n) => Val::Int(n),
                    Err(_) => py::big(self.into()),
                })
            }
        }
    };
}
integers!(u8 i8 u16 i32 u32 i64 u64 usize isize);

// The exact sums of `exact_mean` and other big integers.
impl<'py> IntoPyObject<'py> for i128 {
    type Target = PyInt;
    fn into_val(self) -> PyResult<Val> {
        Ok(match i64::try_from(self) {
            Ok(n) => Val::Int(n),
            Err(_) => py::big(self.into()),
        })
    }
}

impl FromPyObject for f64 {
    fn from_val(v: &Val) -> PyResult<f64> {
        match v {
            Val::Float(f) => Ok(*f),
            Val::Int(i) => Ok(*i as f64),
            v => Ok(py::builtins::to_f64(v)?),
        }
    }
}

impl FromPyObject for f32 {
    fn from_val(v: &Val) -> PyResult<f32> {
        f64::from_val(v).map(|v| v as f32)
    }
}

impl<'py> IntoPyObject<'py> for f32 {
    type Target = PyFloat;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::Float(self as f64))
    }
}

impl<'py> IntoPyObject<'py> for f64 {
    type Target = PyFloat;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::Float(self))
    }
}

impl FromPyObject for bool {
    fn from_val(v: &Val) -> PyResult<bool> {
        match v {
            Val::Bool(b) => Ok(*b),
            v => {
                let class = py::class_of(v);
                if &*class.module == "numpy" && class.name.starts_with("bool") {
                    return Ok(py::truthy(v)?);
                }
                Err(cast_error(v, &PyBool::class()))
            }
        }
    }
}

impl<'py> IntoPyObject<'py> for bool {
    type Target = PyBool;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::Bool(self))
    }
}

impl FromPyObject for String {
    fn from_val(v: &Val) -> PyResult<String> {
        match v.plain() {
            Val::Str(s) => {
                impl_::encodable(&s)?;
                Ok(s.to_string())
            }
            _ => Err(cast_error(v, &PyString::class())),
        }
    }
}

impl<'py> IntoPyObject<'py> for String {
    type Target = PyString;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::str(self))
    }
}

impl<'py> IntoPyObject<'py> for char {
    type Target = PyString;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::Str(py::Str::from_char(self)))
    }
}

impl<'py> IntoPyObject<'py> for &str {
    type Target = PyString;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::str(self))
    }
}

impl<'py> IntoPyObject<'py> for &String {
    type Target = PyString;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::str(&**self))
    }
}

impl<'py> IntoPyObject<'py> for &&str {
    type Target = PyString;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::str(*self))
    }
}

macro_rules! by_copy {
    ($($t:ident)*) => {$(
        impl<'py> IntoPyObject<'py> for &$t {
            type Target = <$t as IntoPyObject<'py>>::Target;
            fn into_val(self) -> PyResult<Val> {
                (*self).into_val()
            }
        }
    )*};
}
by_copy!(i32 u32 i64 usize f64 bool);

impl<'py> IntoPyObject<'py> for &[u8] {
    type Target = PyBytes;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::bytes(self))
    }
}

impl<X: FromPyObject> FromPyObject for Option<X> {
    fn from_val(v: &Val) -> PyResult<Option<X>> {
        if v.is_none() { Ok(None) } else { X::from_val(v).map(Some) }
    }
}

impl<'py, X: IntoPyObject<'py>> IntoPyObject<'py> for Option<X> {
    type Target = PyAny;
    fn into_val(self) -> PyResult<Val> {
        self.map_or(Ok(Val::None), X::into_val)
    }
}

/// The items of a value that counts as a sequence.
fn sequence(v: &Val) -> PyResult<Vec<Val>> {
    let class = py::class_of(v);
    let known = matches!(v.plain(), Val::List(_) | Val::Tuple(_) | Val::Range(_) | Val::Bytes(_) | Val::ByteArray(_))
        || matches!(&*class.name, "deque" | "memoryview" | "array")
        || py::typing::abstract_class("Sequence").is_some_and(|c| py::isinstance(v, &c).unwrap_or(false));
    if !known {
        return err(T::TypeError, format!("'{}' object is not an instance of 'Sequence'", &*class.name));
    }
    Ok(py::to_vec(v)?)
}

impl<X: FromPyObject> FromPyObject for Vec<X> {
    fn from_val(v: &Val) -> PyResult<Vec<X>> {
        if matches!(v.plain(), Val::Str(_)) {
            return err(T::TypeError, "Can't extract `str` to `Vec`");
        }
        match v {
            Val::List(l) => {
                let items = l.borrow();
                items.iter().map(X::from_val).collect()
            }
            v => sequence(v)?.iter().map(X::from_val).collect(),
        }
    }
}

impl<'py, X: IntoPyObject<'py>> IntoPyObject<'py> for Vec<X> {
    type Target = PyAny;
    fn into_val(self) -> PyResult<Val> {
        X::many_into_val(self)
    }
}

impl<'py, X> IntoPyObject<'py> for &Vec<X>
where
    for<'a> &'a X: IntoPyObject<'py>,
{
    type Target = PyList;
    fn into_val(self) -> PyResult<Val> {
        Ok(Val::list(self.iter().map(|x| x.into_val()).collect::<PyResult<_>>()?))
    }
}

impl<X: FromPyObject, const N: usize> FromPyObject for [X; N] {
    fn from_val(v: &Val) -> PyResult<[X; N]> {
        let items = match v {
            Val::Tuple(t) if t.len() == N => {
                let made: Vec<X> = t.iter().map(X::from_val).collect::<PyResult<_>>()?;
                return Ok(made.try_into().unwrap_or_else(|_| unreachable!()));
            }
            v => sequence(v)?,
        };
        if items.len() != N {
            return err(T::ValueError, format!("expected a sequence of length {N} (got {})", items.len()));
        }
        let made: Vec<X> = items.iter().map(X::from_val).collect::<PyResult<_>>()?;
        Ok(made.try_into().unwrap_or_else(|_| unreachable!()))
    }
}

impl<'py, X: IntoPyObject<'py>, const N: usize> IntoPyObject<'py> for [X; N] {
    type Target = PyAny;
    fn into_val(self) -> PyResult<Val> {
        X::many_into_val(self)
    }
}

macro_rules! tuples {
    ($n:literal $($name:ident $i:tt)*) => {
        impl<$($name: FromPyObject),*> FromPyObject for ($($name,)*) {
            fn from_val(v: &Val) -> PyResult<Self> {
                match v {
                    Val::Tuple(t) if t.len() == $n => Ok(($($name::from_val(&t[$i])?,)*)),
                    v => match v.plain() {
                        Val::Tuple(t) if t.len() == $n => Ok(($($name::from_val(&t[$i])?,)*)),
                        Val::Tuple(t) => err(T::ValueError, format!("expected tuple of length {}, but got tuple of length {}", $n, t.len())),
                        _ => Err(cast_error(v, &PyTuple::class())),
                    },
                }
            }
        }
        impl<'py, $($name: IntoPyObject<'py>),*> IntoPyObject<'py> for ($($name,)*) {
            type Target = PyTuple;
            fn into_val(self) -> PyResult<Val> {
                Ok(Val::tuple([$(self.$i.into_val()?),*]))
            }
        }
        impl<'py, $($name),*> IntoPyObject<'py> for &($($name,)*)
        where
            $(for<'a> &'a $name: IntoPyObject<'py>),*
        {
            type Target = PyTuple;
            fn into_val(self) -> PyResult<Val> {
                Ok(Val::tuple([$((&self.$i).into_val()?),*]))
            }
        }
    };
}
tuples!(1 A 0);
tuples!(2 A 0 B 1);
tuples!(3 A 0 B 1 C 2);
tuples!(4 A 0 B 1 C 2 D 3);
tuples!(5 A 0 B 1 C 2 D 3 E 4);
tuples!(6 A 0 B 1 C 2 D 3 E 4 F 5);
tuples!(7 A 0 B 1 C 2 D 3 E 4 F 5 G 6);
tuples!(8 A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7);
tuples!(9 A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8);
tuples!(10 A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9);
tuples!(11 A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9 K 10);
tuples!(12 A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9 K 10 L 11);

impl<K: FromPyObject + Eq + Hash, V: FromPyObject> FromPyObject for HashMap<K, V> {
    fn from_val(v: &Val) -> PyResult<HashMap<K, V>> {
        let Val::Dict(d) = v.plain() else { return Err(cast_error(v, &PyDict::class())) };
        let d = d.map.borrow();
        d.iter().map(|e| Ok((K::from_val(&e.key)?, V::from_val(&e.value)?))).collect()
    }
}

macro_rules! maps {
    ($($map:ident)*) => {$(
        impl<'py, K: IntoPyObject<'py>, V: IntoPyObject<'py>> IntoPyObject<'py> for $map<K, V> {
            type Target = PyDict;
            fn into_val(self) -> PyResult<Val> {
                let mut d = py::Dict::new();
                for (k, v) in self {
                    d.insert(k.into_val()?, v.into_val()?)?;
                }
                Ok(Val::dict(d))
            }
        }
    )*};
}
maps!(HashMap BTreeMap);

impl<X: FromPyObject + Eq + Hash> FromPyObject for HashSet<X> {
    fn from_val(v: &Val) -> PyResult<HashSet<X>> {
        match v.plain() {
            Val::Set(s) => s.borrow().iter().map(X::from_val).collect(),
            Val::FrozenSet(s) => s.iter().map(X::from_val).collect(),
            _ => err(T::TypeError, format!("'{}' object is not an instance of 'Set'", py::type_name(v))),
        }
    }
}

impl<X: PyTypeInfo> FromPyObject for Bound<'_, X> {
    fn from_val(v: &Val) -> PyResult<Self> {
        if X::check(v) { Ok(Bound::new_val(v.clone())) } else { Err(cast_error(v, &X::class())) }
    }
}

impl<X: PyTypeInfo> FromPyObject for Py<X> {
    fn from_val(v: &Val) -> PyResult<Self> {
        if X::check(v) { Ok(Py::new_val(v.clone())) } else { Err(cast_error(v, &X::class())) }
    }
}

impl<X: PyClass> FromPyObject for PyRef<'_, X> {
    fn from_val(v: &Val) -> PyResult<Self> {
        Ok(PyRef::of(v)?)
    }
}

impl<X: PyClass> FromPyObject for PyRefMut<'_, X> {
    fn from_val(v: &Val) -> PyResult<Self> {
        Ok(PyRefMut::of(v)?)
    }
}

impl<'py, X> IntoPyObject<'py> for Bound<'py, X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v)
    }
}

impl<'py, X> IntoPyObject<'py> for &Bound<'py, X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v.clone())
    }
}

impl<'py, X> IntoPyObject<'py> for &&Bound<'py, X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v.clone())
    }
}

impl<'py, X> IntoPyObject<'py> for Py<X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v)
    }
}

impl<'py, X> IntoPyObject<'py> for &Py<X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v.clone())
    }
}

impl<'py, X: PyClass> IntoPyObject<'py> for PyRef<'_, X> {
    type Target = X;
    fn into_val(self) -> PyResult<Val> {
        Ok(self.v.clone())
    }
}
