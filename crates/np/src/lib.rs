//! The part of NumPy 2 that MinerU and its libraries use, for the runtime in
//! `crates/py`: arrays that are views of shared memory, the types of results,
//! indexing, folds and the order in which floats are added.

pub mod array;
pub mod dtype;
pub mod funcs;
pub mod index;
pub mod linalg;
mod methods;
pub mod ops;
mod print;
pub mod reduce;
pub mod scalar;
mod simd;

pub use array::Array;
pub use dtype::Dt;
pub use funcs::module;

/// Makes the modules known by name.
pub fn register() {
    py::os::register("numpy", module);
    py::os::register("numpy.linalg", linalg::module);
}
