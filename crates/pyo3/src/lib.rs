//! The part of PyO3's interface that DocVortex's native module uses, over the
//! runtime in `crates/py`, so that the module compiles with few changes.
//!
//! The behaviour follows PyO3 0.28: which types an extraction accepts, that a
//! `Vec<u8>` becomes `bytes`, and that arguments are named in type errors.

pub use py;
pub use pyo3_macros::{pyclass, pyfunction, pymethods, pymodule};

mod convert;
pub mod exceptions;
pub mod impl_;
pub mod types;

pub use convert::{FromPyObject, IntoPyObject};
use py::{Args, Exc, R, Sym, T, Val};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use types::{PyAny, PyModule, PyType, PyTypeInfo};

pub mod prelude {
    pub use crate::types::{PyAny, PyModule};
    pub use crate::{
        Bound, FromPyObject, IntoPyObject, Py, PyErr, PyRef, PyRefMut, PyResult, Python, pyclass, pyfunction,
        pymethods, pymodule, wrap_pyfunction,
    };
}

/// An exception as an error.
#[derive(Clone)]
pub struct PyErr(pub Exc);

pub type PyResult<V> = Result<V, PyErr>;

impl From<Exc> for PyErr {
    fn from(e: Exc) -> PyErr {
        PyErr(e)
    }
}

impl std::fmt::Debug for PyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for PyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PyErr {
    pub fn from_value(value: Bound<'_, PyAny>) -> PyErr {
        PyErr(py::raised(value.v))
    }

    pub fn is_instance_of<X: PyTypeInfo>(&self, _: Python<'_>) -> bool {
        X::check(&self.0.val())
    }
}

/// The proof that the interpreter may be used; here it always may.
#[derive(Clone, Copy)]
pub struct Python<'py>(PhantomData<&'py ()>);

impl<'py> Python<'py> {
    pub fn assume_attached() -> Python<'py> {
        Python(PhantomData)
    }

    pub fn detach<X>(self, f: impl FnOnce() -> X) -> X {
        f()
    }

    pub fn import(self, name: &str) -> PyResult<Bound<'py, PyModule>> {
        Ok(Bound::new_val(py::weak::importlib::import_module(Args::from([Val::str(name)]))?))
    }

    pub fn get_type<X: PyTypeInfo>(self) -> Bound<'py, PyType> {
        Bound::new_val(Val::Class(X::class()))
    }

    #[allow(non_snake_case)]
    pub fn None(self) -> Py<PyAny> {
        Py::new_val(Val::None)
    }
}

/// A value that is known to be an `X`.
#[repr(transparent)]
pub struct Bound<'py, X = PyAny> {
    pub v: Val,
    kind: PhantomData<(&'py (), X)>,
}

impl<X> Clone for Bound<'_, X> {
    fn clone(&self) -> Self {
        Bound::new_val(self.v.clone())
    }
}

impl<'py, X> Bound<'py, X> {
    pub fn new_val(v: Val) -> Bound<'py, X> {
        Bound { v, kind: PhantomData }
    }

    fn cast_ref<Y>(&self) -> &Bound<'py, Y> {
        // Both are a `Val` and nothing else.
        unsafe { &*(self as *const Bound<'py, X> as *const Bound<'py, Y>) }
    }

    pub fn py(&self) -> Python<'py> {
        Python(PhantomData)
    }

    pub fn as_any(&self) -> &Bound<'py, PyAny> {
        self.cast_ref()
    }

    pub fn into_any(self) -> Bound<'py, PyAny> {
        Bound::new_val(self.v)
    }

    pub fn unbind(self) -> Py<X> {
        Py::new_val(self.v)
    }

    /// The identity of the object, as `id` gives it. It is no address.
    pub fn as_ptr(&self) -> *const () {
        impl_::identity(&self.v) as *const ()
    }
}

impl<'py, X: PyClass> Bound<'py, X> {
    pub fn new(_: Python<'py>, value: X) -> PyResult<Bound<'py, X>> {
        Ok(Bound::new_val(impl_::instance(value)))
    }

    /// Only for frozen classes, which nothing borrows mutably.
    pub fn get(&self) -> &X {
        let cell = self.v.as_native::<impl_::Cell<X>>().expect("an instance of the class");
        unsafe { &*cell.0.as_ptr() }
    }
}

impl<'py, X> Deref for Bound<'py, X>
where
    X: types::Specific,
{
    type Target = Bound<'py, PyAny>;
    fn deref(&self) -> &Bound<'py, PyAny> {
        self.cast_ref()
    }
}

/// A value that no lifetime ties to the interpreter.
#[repr(transparent)]
pub struct Py<X = PyAny> {
    pub v: Val,
    kind: PhantomData<X>,
}

impl<X> Clone for Py<X> {
    fn clone(&self) -> Self {
        Py::new_val(self.v.clone())
    }
}

impl<X> Py<X> {
    pub fn new_val(v: Val) -> Py<X> {
        Py { v, kind: PhantomData }
    }

    pub fn bind<'py>(&self, _: Python<'py>) -> &Bound<'py, X> {
        unsafe { &*(self as *const Py<X> as *const Bound<'py, X>) }
    }

    pub fn into_bound(self, _: Python<'_>) -> Bound<'_, X> {
        Bound::new_val(self.v)
    }

    pub fn clone_ref(&self, _: Python<'_>) -> Py<X> {
        self.clone()
    }

    pub fn into_any(self) -> Py<PyAny> {
        Py::new_val(self.v)
    }

    pub fn as_ptr(&self) -> *const () {
        impl_::identity(&self.v) as *const ()
    }

    pub fn is_none(&self, _: Python<'_>) -> bool {
        self.v.is_none()
    }

    pub fn getattr<'py>(&self, _: Python<'py>, name: impl types::Name) -> PyResult<Py<PyAny>> {
        Ok(Py::new_val(py::attr(&self.v, name.sym())?))
    }

    pub fn call1<'py>(&self, py: Python<'py>, args: impl types::CallArgs) -> PyResult<Py<PyAny>> {
        Ok(self.bind(py).cast_ref::<PyAny>().call1(args)?.unbind())
    }

    pub fn extract<'py, Y: FromPyObject>(&self, _: Python<'py>) -> PyResult<Y> {
        Y::from_val(&self.v)
    }
}

impl<X: PyClass> Py<X> {
    pub fn new(_: Python<'_>, value: X) -> PyResult<Py<X>> {
        Ok(Py::new_val(impl_::instance(value)))
    }

    pub fn get(&self) -> &X {
        let cell = self.v.as_native::<impl_::Cell<X>>().expect("an instance of the class");
        unsafe { &*cell.0.as_ptr() }
    }
}

/// A class that `#[pyclass]` defines.
pub trait PyClass: impl_::PyMethods + Sized + 'static {
    fn class() -> Rc<py::Class>;
}

/// A shared borrow of an instance.
pub struct PyRef<'py, X: PyClass> {
    // Before the owner, so that it ends first.
    guard: std::cell::Ref<'static, X>,
    pub v: Val,
    kind: PhantomData<&'py ()>,
}

/// An exclusive borrow of an instance.
pub struct PyRefMut<'py, X: PyClass> {
    guard: std::cell::RefMut<'static, X>,
    pub v: Val,
    kind: PhantomData<&'py ()>,
}

fn cell_of<X: PyClass>(v: &Val) -> R<&'static RefCell<X>> {
    match v.as_native::<impl_::Cell<X>>() {
        // The borrow holds the owner for as long as it lives.
        Some(c) => Ok(unsafe { &*(&c.0 as *const RefCell<X>) }),
        None => py::raise(
            T::TypeError,
            format!("'{}' object is not an instance of '{}'", py::type_name(v), &*X::class().name),
        ),
    }
}

impl<X: PyClass> PyRef<'_, X> {
    pub fn of(v: &Val) -> R<Self> {
        match cell_of::<X>(v)?.try_borrow() {
            Ok(guard) => Ok(PyRef { guard, v: v.clone(), kind: PhantomData }),
            Err(_) => py::raise(T::RuntimeError, "Already mutably borrowed"),
        }
    }
}

impl<X: PyClass> PyRefMut<'_, X> {
    pub fn of(v: &Val) -> R<Self> {
        match cell_of::<X>(v)?.try_borrow_mut() {
            Ok(guard) => Ok(PyRefMut { guard, v: v.clone(), kind: PhantomData }),
            Err(_) => py::raise(T::RuntimeError, "Already borrowed"),
        }
    }
}

impl<X: PyClass> Deref for PyRef<'_, X> {
    type Target = X;
    fn deref(&self) -> &X {
        &self.guard
    }
}

impl<X: PyClass> Deref for PyRefMut<'_, X> {
    type Target = X;
    fn deref(&self) -> &X {
        &self.guard
    }
}

impl<X: PyClass> DerefMut for PyRefMut<'_, X> {
    fn deref_mut(&mut self) -> &mut X {
        &mut self.guard
    }
}

/// A name that is made once.
#[macro_export]
macro_rules! intern {
    ($py:expr, $name:expr) => {{
        let _ = $py;
        // One for each place in the source, for as long as the program runs.
        thread_local! {
            static NAME: &'static $crate::Py<$crate::types::PyString> =
                Box::leak(Box::new($crate::Py::new_val($crate::py::Val::Str($crate::py::Sym::new($name).name()))));
        }
        NAME.with(|n| *n).bind($py)
    }};
}

#[macro_export]
macro_rules! wrap_pyfunction {
    ($($name:ident)::+, $module:expr) => {{
        let _ = $module;
        type Definition = $($name)::+::Definition;
        $crate::PyResult::Ok($crate::types::Function(Definition::NAME, Definition::call))
    }};
}

#[macro_export]
macro_rules! create_exception {
    ($module:ident, $name:ident, $base:ty) => {
        pub struct $name;
        impl $crate::types::PyTypeInfo for $name {
            fn class() -> ::std::rc::Rc<$crate::py::Class> {
                thread_local! {
                    static CLASS: ::std::rc::Rc<$crate::py::Class> = $crate::py::Class::native(stringify!($name), stringify!($module), vec![<$base as $crate::types::PyTypeInfo>::class()]);
                }
                CLASS.with(::std::rc::Rc::clone)
            }
        }
        impl $name {
            pub fn new_err<'py>(argument: impl $crate::IntoPyObject<'py>) -> $crate::PyErr {
                $crate::exceptions::error(<$name as $crate::types::PyTypeInfo>::class(), argument)
            }
        }
    };
}

pub(crate) fn sym(name: &str) -> Sym {
    Sym::new(name)
}
