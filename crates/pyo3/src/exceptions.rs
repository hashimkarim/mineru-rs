//! The exceptions of Python that the module raises or looks for.

use crate::types::PyTypeInfo;
use crate::{IntoPyObject, PyErr};
use py::{Args, Class, T, Val};
use std::rc::Rc;

pub fn error<'py>(class: Rc<Class>, argument: impl IntoPyObject<'py>) -> PyErr {
    let v = match argument.into_val() {
        Ok(v) => v,
        Err(e) => return e,
    };
    match py::call(&Val::Class(class), Args::from([v])) {
        Ok(v) => PyErr(py::raised(v)),
        Err(e) => PyErr(e),
    }
}

macro_rules! exceptions {
    ($($name:ident $kind:ident),* $(,)?) => {$(
        pub struct $name;
        impl PyTypeInfo for $name {
            fn class() -> Rc<Class> {
                py::cls(T::$kind)
            }
        }
        impl $name {
            pub fn new_err<'py>(argument: impl IntoPyObject<'py>) -> PyErr {
                error(py::cls(T::$kind), argument)
            }
        }
    )*};
}

exceptions! {
    PyException Exception, PyValueError ValueError, PyTypeError TypeError, PyIndexError IndexError, PyKeyError KeyError,
    PyRuntimeError RuntimeError, PyMemoryError MemoryError,
}
