//! `checks`
#![allow(warnings, clippy::all)]
#![recursion_limit = "512"]
pub mod arrays;
pub mod language;
pub mod library;
pub mod models;
pub mod regex;
pub mod values;

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks";
fn __part0() -> R<()> {
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0])
}
#[inline]
fn __g(i: usize) -> R {
    p::global(&__G, i, __init, __SLOTS)
}
#[inline]
fn __set(i: usize, v: Val) {
    p::set_global(&__G, i, v)
}
pub fn __default(name: &str) -> R {
    p::global_named(&__G, name, __init, __SLOTS)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(0); static __K: p::Globals = p::Globals::new(0); }
static __CONSTS: &[fn() -> Val] = &[];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[];

/// Makes the modules known by name.
pub fn register() {
    py::os::register("checks", module);
    py::os::register("checks.arrays", arrays::module);
    py::os::register("checks.language", language::module);
    py::os::register("checks.library", library::module);
    py::os::register("checks.models", models::module);
    py::os::register("checks.regex", regex::module);
    py::os::register("checks.values", values::module);
}
