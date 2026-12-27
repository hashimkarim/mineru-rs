//! Types of values and what can be done with each.

use crate::convert::{FromPyObject, IntoPyObject};
use crate::{Bound, Py, PyErr, PyResult, Python, impl_, sym};
use py::{Args, Class, Sym, T, Val};
use std::cell::RefCell;
use std::rc::Rc;

pub trait PyTypeInfo {
    fn class() -> Rc<Class>;
    fn check(v: &Val) -> bool {
        py::class_of(v).is_subclass(&Self::class())
    }
}

/// Types whose values can also be used as any value.
pub trait Specific {}

pub struct PyAny;

macro_rules! kinds {
    ($($name:ident $kind:ident),* $(,)?) => {$(
        pub struct $name;
        impl Specific for $name {}
        impl PyTypeInfo for $name {
            fn class() -> Rc<Class> {
                py::cls(T::$kind)
            }
            fn check(v: &Val) -> bool {
                py::is_a(v, T::$kind)
            }
        }
    )*};
}

kinds! {
    PyBool Bool, PyInt Int, PyFloat Float, PyString Str, PyBytes Bytes, PyTuple Tuple, PyList List, PyDict Dict, PySet Set,
    PyFrozenSet FrozenSet, PyType Type, PyModule Module, PyMemoryView MemoryView,
}

impl PyTypeInfo for PyAny {
    fn class() -> Rc<Class> {
        py::cls(T::Object)
    }
    fn check(_: &Val) -> bool {
        true
    }
}

/// The name of an attribute or a method.
pub trait Name {
    fn sym(&self) -> Sym;
}

impl Name for &str {
    fn sym(&self) -> Sym {
        sym(self)
    }
}

impl Name for Bound<'_, PyString> {
    fn sym(&self) -> Sym {
        match &self.v {
            Val::Str(s) => Sym::new(s),
            _ => sym(""),
        }
    }
}

impl<N: Name> Name for &N {
    fn sym(&self) -> Sym {
        (**self).sym()
    }
}

/// The positional arguments of a call.
pub trait CallArgs {
    fn args(self) -> PyResult<Args>;
}

macro_rules! call_args {
    ($($name:ident)*) => {
        impl<'py, $($name: IntoPyObject<'py>),*> CallArgs for ($($name,)*) {
            #[allow(non_snake_case)]
            fn args(self) -> PyResult<Args> {
                let ($($name,)*) = self;
                #[allow(unused_mut)]
                let mut args = Args::default();
                $(args.push($name.into_val()?);)*
                Ok(args)
            }
        }
    };
}
call_args!();
call_args!(A);
call_args!(A B);
call_args!(A B C);
call_args!(A B C D);
call_args!(A B C D E);
call_args!(A B C D E F);
call_args!(A B C D E F G);
call_args!(A B C D E F G H);
call_args!(A B C D E F G H I);
call_args!(A B C D E F G H I J);
call_args!(A B C D E F G H I J K);
call_args!(A B C D E F G H I J K L);

impl CallArgs for &Bound<'_, PyTuple> {
    fn args(self) -> PyResult<Args> {
        let mut args = Args::default();
        args.extend(&self.v)?;
        Ok(args)
    }
}

impl CallArgs for Bound<'_, PyTuple> {
    fn args(self) -> PyResult<Args> {
        (&self).args()
    }
}

/// The error of a cast; the module only looks whether there is one.
pub fn cast_error(v: &Val, wanted: &Class) -> PyErr {
    PyErr(py::exc(T::TypeError, format!("'{}' object is not an instance of '{}'", py::type_name(v), &*wanted.name)))
}

pub struct BoundIterator<'py>(py::It, std::marker::PhantomData<&'py ()>);

impl<'py> Iterator for BoundIterator<'py> {
    type Item = PyResult<Bound<'py, PyAny>>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|v| v.map(Bound::new_val)).map_err(PyErr).transpose()
    }
}

impl<'py> Bound<'py, PyAny> {
    pub fn getattr(&self, name: impl Name) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::attr(&self.v, name.sym())?))
    }

    pub fn hasattr(&self, name: impl Name) -> PyResult<bool> {
        Ok(py::has_attr(&self.v, name.sym())?)
    }

    pub fn setattr(&self, name: impl Name, value: impl IntoPyObject<'py>) -> PyResult<()> {
        Ok(py::set_attr(&self.v, name.sym(), value.into_val()?)?)
    }

    pub fn call0(&self) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::call0(&self.v)?))
    }

    pub fn call1(&self, args: impl CallArgs) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::call(&self.v, args.args()?)?))
    }

    pub fn call(&self, args: impl CallArgs, kw: Option<&Bound<'py, PyDict>>) -> PyResult<Bound<'py, PyAny>> {
        let mut args = args.args()?;
        if let Some(kw) = kw {
            args.extend_kw(&kw.v)?;
        }
        Ok(Bound::new_val(py::call(&self.v, args)?))
    }

    pub fn call_method0(&self, name: impl Name) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::call_method(&self.v, name.sym(), Args::default())?))
    }

    pub fn call_method1(&self, name: impl Name, args: impl CallArgs) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::call_method(&self.v, name.sym(), args.args()?)?))
    }

    pub fn call_method(
        &self,
        name: impl Name,
        args: impl CallArgs,
        kw: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut args = args.args()?;
        if let Some(kw) = kw {
            args.extend_kw(&kw.v)?;
        }
        Ok(Bound::new_val(py::call_method(&self.v, name.sym(), args)?))
    }

    pub fn get_item(&self, key: impl IntoPyObject<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(Bound::new_val(py::getitem(&self.v, &key.into_val()?)?))
    }

    pub fn set_item(&self, key: impl IntoPyObject<'py>, value: impl IntoPyObject<'py>) -> PyResult<()> {
        Ok(py::setitem(&self.v, &key.into_val()?, value.into_val()?)?)
    }

    pub fn len(&self) -> PyResult<usize> {
        Ok(py::len(&self.v)? as usize)
    }

    pub fn is_empty(&self) -> PyResult<bool> {
        Ok(self.len()? == 0)
    }

    pub fn try_iter(&self) -> PyResult<BoundIterator<'py>> {
        Ok(BoundIterator(py::iter(&self.v)?, std::marker::PhantomData))
    }

    pub fn is_none(&self) -> bool {
        self.v.is_none()
    }

    pub fn is_truthy(&self) -> PyResult<bool> {
        Ok(py::truthy(&self.v)?)
    }

    pub fn contains(&self, item: impl IntoPyObject<'py>) -> PyResult<bool> {
        Ok(py::contains(&self.v, &item.into_val()?)?)
    }

    pub fn eq(&self, other: impl IntoPyObject<'py>) -> PyResult<bool> {
        Ok(py::eq(&self.v, &other.into_val()?)?)
    }

    pub fn is(&self, other: impl HasVal) -> bool {
        self.v.is(other.val())
    }

    pub fn str(&self) -> PyResult<Bound<'py, PyString>> {
        Ok(Bound::new_val(Val::Str(py::str(&self.v)?)))
    }

    pub fn get_type(&self) -> Bound<'py, PyType> {
        Bound::new_val(Val::Class(py::class_of(&self.v)))
    }

    pub fn is_instance_of<X: PyTypeInfo>(&self) -> bool {
        X::check(&self.v)
    }

    pub fn is_exact_instance_of<X: PyTypeInfo>(&self) -> bool {
        Rc::ptr_eq(&py::class_of(&self.v), &X::class())
    }

    pub fn extract<X: FromPyObject>(&self) -> PyResult<X> {
        X::from_val(&self.v)
    }

    pub fn cast<X: PyTypeInfo>(&self) -> PyResult<&Bound<'py, X>> {
        if X::check(&self.v) { Ok(self.cast_ref()) } else { Err(cast_error(&self.v, &X::class())) }
    }

    pub fn cast_exact<X: PyTypeInfo>(&self) -> PyResult<&Bound<'py, X>> {
        if self.is_exact_instance_of::<X>() { Ok(self.cast_ref()) } else { Err(cast_error(&self.v, &X::class())) }
    }

    pub fn cast_into_exact<X: PyTypeInfo>(self) -> PyResult<Bound<'py, X>> {
        if self.is_exact_instance_of::<X>() {
            Ok(Bound::new_val(self.v))
        } else {
            Err(cast_error(&self.v, &X::class()))
        }
    }

    pub fn cast_into<X: PyTypeInfo>(self) -> PyResult<Bound<'py, X>> {
        if X::check(&self.v) { Ok(Bound::new_val(self.v)) } else { Err(cast_error(&self.v, &X::class())) }
    }
}

/// The list behind a value of a class that is or derives from `list`.
fn list_of(v: &Val) -> Rc<RefCell<Vec<Val>>> {
    match v.plain() {
        Val::List(l) => l,
        _ => unreachable!("a list"),
    }
}

/// Follows changes of the list while it runs, as Python's does.
pub struct ListIterator<'py> {
    list: Rc<RefCell<Vec<Val>>>,
    at: usize,
    end: usize,
    kind: std::marker::PhantomData<&'py ()>,
}

impl<'py> Iterator for ListIterator<'py> {
    type Item = Bound<'py, PyAny>;
    fn next(&mut self) -> Option<Bound<'py, PyAny>> {
        let list = self.list.borrow();
        if self.at >= self.end.min(list.len()) {
            return None;
        }
        self.at += 1;
        Some(Bound::new_val(list[self.at - 1].clone()))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end.min(self.list.borrow().len()).saturating_sub(self.at);
        (n, Some(n))
    }
}

impl ExactSizeIterator for ListIterator<'_> {}

impl DoubleEndedIterator for ListIterator<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let list = self.list.borrow();
        let end = self.end.min(list.len());
        if self.at >= end {
            return None;
        }
        self.end = end - 1;
        Some(Bound::new_val(list[self.end].clone()))
    }
}

impl<'py> IntoIterator for &Bound<'py, PyList> {
    type Item = Bound<'py, PyAny>;
    type IntoIter = ListIterator<'py>;
    fn into_iter(self) -> ListIterator<'py> {
        self.iter()
    }
}

impl<'py> IntoIterator for Bound<'py, PyList> {
    type Item = Bound<'py, PyAny>;
    type IntoIter = ListIterator<'py>;
    fn into_iter(self) -> ListIterator<'py> {
        self.iter()
    }
}

impl PyList {
    pub fn empty(_: Python<'_>) -> Bound<'_, PyList> {
        Bound::new_val(Val::list(vec![]))
    }

    pub fn new<'py, X: IntoPyObject<'py>>(
        _: Python<'py>,
        items: impl IntoIterator<Item = X>,
    ) -> PyResult<Bound<'py, PyList>> {
        Ok(Bound::new_val(Val::list(items.into_iter().map(|x| x.into_val()).collect::<PyResult<_>>()?)))
    }
}

impl<'py> Bound<'py, PyList> {
    pub fn iter(&self) -> ListIterator<'py> {
        let list = list_of(&self.v);
        ListIterator { list, at: 0, end: usize::MAX, kind: std::marker::PhantomData }
    }

    pub fn len(&self) -> usize {
        match &self.v {
            Val::List(l) => l.borrow().len(),
            v => list_of(v).borrow().len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_slice(&self, from: usize, to: usize) -> Bound<'py, PyList> {
        let list = list_of(&self.v);
        let list = list.borrow();
        let to = to.min(list.len());
        Bound::new_val(Val::list(list[from.min(to)..to].to_vec()))
    }

    pub fn append(&self, item: impl IntoPyObject<'py>) -> PyResult<()> {
        let item = item.into_val()?;
        list_of(&self.v).borrow_mut().push(item);
        Ok(())
    }

    pub fn get_item(&self, i: usize) -> PyResult<Bound<'py, PyAny>> {
        match list_of(&self.v).borrow().get(i) {
            Some(v) => Ok(Bound::new_val(v.clone())),
            None => Err(PyErr(py::exc(T::IndexError, "list index out of range"))),
        }
    }

    pub fn set_item(&self, i: usize, value: impl IntoPyObject<'py>) -> PyResult<()> {
        let value = value.into_val()?;
        match list_of(&self.v).borrow_mut().get_mut(i) {
            Some(v) => {
                *v = value;
                Ok(())
            }
            None => Err(PyErr(py::exc(T::IndexError, "list assignment index out of range"))),
        }
    }
}

impl PyTuple {
    pub fn empty(_: Python<'_>) -> Bound<'_, PyTuple> {
        Bound::new_val(Val::tuple(vec![]))
    }

    pub fn new<'py, X: IntoPyObject<'py>>(
        _: Python<'py>,
        items: impl IntoIterator<Item = X>,
    ) -> PyResult<Bound<'py, PyTuple>> {
        Ok(Bound::new_val(Val::tuple(items.into_iter().map(|x| x.into_val()).collect::<PyResult<Vec<_>>>()?)))
    }
}

impl<'py> Bound<'py, PyTuple> {
    fn items(&self) -> Vec<Val> {
        match self.v.plain() {
            Val::Tuple(t) => t.to_vec(),
            _ => unreachable!("a tuple"),
        }
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = Bound<'py, PyAny>> + ExactSizeIterator + use<'py> {
        self.items().into_iter().map(Bound::new_val)
    }

    pub fn len(&self) -> usize {
        match &self.v {
            Val::Tuple(t) => t.len(),
            _ => self.items().len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_item(&self, i: usize) -> PyResult<Bound<'py, PyAny>> {
        match self.items().get(i) {
            Some(v) => Ok(Bound::new_val(v.clone())),
            None => Err(PyErr(py::exc(T::IndexError, "tuple index out of range"))),
        }
    }
}

fn dict_of(v: &Val) -> Rc<py::DictObj> {
    match v.plain() {
        Val::Dict(d) => d,
        _ => unreachable!("a dict"),
    }
}

impl PyDict {
    pub fn new(_: Python<'_>) -> Bound<'_, PyDict> {
        Bound::new_val(Val::dict(py::Dict::new()))
    }
}

impl<'py> Bound<'py, PyDict> {
    pub fn len(&self) -> usize {
        dict_of(&self.v).map.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_item(&self, key: impl IntoPyObject<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let key = key.into_val()?;
        Ok(dict_of(&self.v).map.borrow().get(&key)?.cloned().map(Bound::new_val))
    }

    pub fn set_item(&self, key: impl IntoPyObject<'py>, value: impl IntoPyObject<'py>) -> PyResult<()> {
        let (key, value) = (key.into_val()?, value.into_val()?);
        dict_of(&self.v).map.borrow_mut().insert(key, value)?;
        Ok(())
    }

    pub fn contains(&self, key: impl IntoPyObject<'py>) -> PyResult<bool> {
        Ok(dict_of(&self.v).map.borrow().contains(&key.into_val()?)?)
    }

    pub fn iter(&self) -> std::vec::IntoIter<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
        let all: Vec<_> = dict_of(&self.v)
            .map
            .borrow()
            .iter()
            .map(|e| (Bound::new_val(e.key.clone()), Bound::new_val(e.value.clone())))
            .collect();
        all.into_iter()
    }

    pub fn keys(&self) -> Bound<'py, PyList> {
        Bound::new_val(Val::list(dict_of(&self.v).map.borrow().keys().cloned().collect()))
    }

    pub fn values(&self) -> Bound<'py, PyList> {
        Bound::new_val(Val::list(dict_of(&self.v).map.borrow().values().cloned().collect()))
    }

    pub fn copy(&self) -> PyResult<Bound<'py, PyDict>> {
        Ok(Bound::new_val(Val::dict(dict_of(&self.v).map.borrow().copy())))
    }

    /// Whether every key is exactly of the type.
    pub fn keys_are<X: PyTypeInfo>(&self) -> bool {
        let class = X::class();
        dict_of(&self.v).map.borrow().keys().all(|k| Rc::ptr_eq(&py::class_of(k), &class))
    }
}

impl<'py> IntoIterator for &Bound<'py, PyDict> {
    type Item = (Bound<'py, PyAny>, Bound<'py, PyAny>);
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'py> IntoIterator for Bound<'py, PyDict> {
    type Item = (Bound<'py, PyAny>, Bound<'py, PyAny>);
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

macro_rules! sets {
    ($name:ident, $make:expr, $with:expr) => {
        impl $name {
            pub fn empty(_: Python<'_>) -> PyResult<Bound<'_, $name>> {
                Ok(Bound::new_val($make(py::Set::new())))
            }

            pub fn new<'py, X: IntoPyObject<'py>>(
                _: Python<'py>,
                items: impl IntoIterator<Item = X>,
            ) -> PyResult<Bound<'py, $name>> {
                let items = items.into_iter().map(|x| x.into_val()).collect::<PyResult<Vec<_>>>()?;
                Ok(Bound::new_val($make(py::Set::from_vals(items)?)))
            }
        }

        impl<'py> Bound<'py, $name> {
            fn with<Y>(&self, f: impl FnOnce(&py::Set) -> Y) -> Y {
                $with(&self.v.plain(), f)
            }

            pub fn len(&self) -> usize {
                self.with(|s| s.len())
            }

            pub fn is_empty(&self) -> bool {
                self.len() == 0
            }

            pub fn contains(&self, item: impl IntoPyObject<'py>) -> PyResult<bool> {
                let item = item.into_val()?;
                Ok(self.with(|s| s.contains(&item))?)
            }

            pub fn iter(&self) -> std::vec::IntoIter<Bound<'py, PyAny>> {
                self.with(|s| s.iter().cloned().map(Bound::new_val).collect::<Vec<_>>()).into_iter()
            }
        }

        impl<'py> IntoIterator for &Bound<'py, $name> {
            type Item = Bound<'py, PyAny>;
            type IntoIter = std::vec::IntoIter<Self::Item>;
            fn into_iter(self) -> Self::IntoIter {
                self.iter()
            }
        }
    };
}

fn with_set<Y>(v: &Val, f: impl FnOnce(&py::Set) -> Y) -> Y {
    match v {
        Val::Set(s) => f(&s.borrow()),
        Val::FrozenSet(s) => f(s),
        _ => unreachable!("a set"),
    }
}

sets!(PySet, Val::set, with_set);
sets!(PyFrozenSet, Val::frozenset, with_set);

impl<'py> Bound<'py, PySet> {
    pub fn add(&self, item: impl IntoPyObject<'py>) -> PyResult<()> {
        let item = item.into_val()?;
        if let Val::Set(s) = self.v.plain() {
            s.borrow_mut().add(item)?;
        }
        Ok(())
    }
}

impl PyString {
    pub fn new<'py>(_: Python<'py>, text: &str) -> Bound<'py, PyString> {
        Bound::new_val(Val::str(text))
    }
}

impl Bound<'_, PyString> {
    pub fn to_str(&self) -> PyResult<&str> {
        match &self.v {
            Val::Str(s) => {
                impl_::encodable(s)?;
                Ok(s)
            }
            v => Err(cast_error(v, &PyString::class())),
        }
    }
}

impl PyFloat {
    pub fn new(_: Python<'_>, v: f64) -> Bound<'_, PyFloat> {
        Bound::new_val(Val::Float(v))
    }
}

impl Bound<'_, PyFloat> {
    pub fn value(&self) -> f64 {
        match self.v.plain() {
            Val::Float(f) => f,
            _ => unreachable!("a float"),
        }
    }
}

impl PyBool {
    pub fn new(_: Python<'_>, v: bool) -> Bound<'_, PyBool> {
        Bound::new_val(Val::Bool(v))
    }
}

impl<X> Bound<'_, X> {
    pub fn to_owned(&self) -> Self {
        self.clone()
    }
}

impl PyBytes {
    pub fn new<'py>(_: Python<'py>, data: &[u8]) -> Bound<'py, PyBytes> {
        Bound::new_val(Val::bytes(data))
    }

    /// Makes the bytes in place.
    pub fn new_with<'py>(
        _: Python<'py>,
        n: usize,
        fill: impl FnOnce(&mut [u8]) -> PyResult<()>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let mut data = vec![0; n];
        fill(&mut data)?;
        Ok(Bound::new_val(Val::bytes(data)))
    }
}

impl Bound<'_, PyBytes> {
    pub fn as_bytes(&self) -> &[u8] {
        match &self.v {
            Val::Bytes(b) => b,
            _ => unreachable!("bytes"),
        }
    }
}

/// A function that `wrap_pyfunction!` gives.
pub struct Function(pub &'static str, pub fn(Args) -> py::R);

impl Bound<'_, PyModule> {
    fn put(&self, name: &str, v: Val) {
        if let Val::Module(m) = &self.v {
            m.attrs.borrow_mut().insert(sym(name), v);
        }
    }

    pub fn add_function(&self, f: Function) -> PyResult<()> {
        self.put(f.0, py::Func::raw(f.0, f.1));
        Ok(())
    }

    pub fn add_class<X: crate::PyClass>(&self) -> PyResult<()> {
        let c = X::class();
        self.put(&c.name.clone(), Val::Class(c));
        Ok(())
    }

    pub fn add<'py>(&self, name: &str, v: impl IntoPyObject<'py>) -> PyResult<()> {
        self.put(name, v.into_val()?);
        Ok(())
    }
}

/// `object.__setattr__(v, name, value)`
pub fn set_attr_plain(v: &Bound<'_, PyAny>, name: &Bound<'_, PyString>, value: &Bound<'_, PyAny>) -> PyResult<()> {
    Ok(py::set_attr_plain(&v.v, name.sym(), value.v.clone())?)
}

/// `a - b`, `a / b`
pub fn operate<'py>(op: py::Op, a: &Bound<'py, PyAny>, b: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    Ok(Bound::new_val(py::binary(op, &a.v, &b.v)?))
}

impl From<Py<PyAny>> for Val {
    fn from(v: Py<PyAny>) -> Val {
        v.v
    }
}

/// Anything that has a value behind it.
pub trait HasVal {
    fn val(&self) -> &Val;
}

impl<X> HasVal for Bound<'_, X> {
    fn val(&self) -> &Val {
        &self.v
    }
}

impl<X> HasVal for Py<X> {
    fn val(&self) -> &Val {
        &self.v
    }
}

impl<H: HasVal> HasVal for &H {
    fn val(&self) -> &Val {
        (**self).val()
    }
}

/// The bytes of any object with a buffer of unsigned bytes.
pub fn byte_buffer<'a>(v: &'a Bound<'_, PyAny>) -> PyResult<std::borrow::Cow<'a, [u8]>> {
    if let Val::Native(n) = &v.v {
        return match n.buffer() {
            Some((b, 'B')) => Ok(b),
            Some(_) => Ok(Default::default()),
            None => Err(PyErr(py::exc(
                T::TypeError,
                format!("a bytes-like object is required, not '{}'", py::type_name(&v.v)),
            ))),
        };
    }
    py::buffer(&v.v).ok_or_else(|| {
        PyErr(py::exc(T::TypeError, format!("a bytes-like object is required, not '{}'", py::type_name(&v.v))))
    })
}
