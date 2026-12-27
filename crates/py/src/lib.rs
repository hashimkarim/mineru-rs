//! Python's semantics for the translated modules.
//!
//! Every expression has a [`Val`], every call gives an `R<Val>`, and an
//! exception is the error of that result. The standard library's functions
//! take [`Args`] and live in modules of the same name.

#![recursion_limit = "256"]

/// A class of the runtime that is made once for each thread.
#[macro_export]
macro_rules! thread_class {
    ($name:expr, $module:expr) => {
        $crate::thread_class!($name, $module, $crate::T::Object)
    };
    ($name:expr, $module:expr, $base:expr) => {{
        thread_local! {
            static CLASS: ::std::rc::Rc<$crate::Class> = $crate::Class::native($name, $module, vec![$crate::cls($base)]);
        }
        CLASS.with(::std::rc::Rc::clone)
    }};
}

/// `module()` for a module that is written in Rust: its functions take
/// `Args`, its constants are expressions, and `else` finds the rest.
#[macro_export]
macro_rules! native_module {
    ($name:expr; $($f:ident $(as $shown:ident)?),* $(,)? $(; $($c:ident = $v:expr),* $(,)?)? $(=> $other:expr)?) => {
        #[allow(unused_variables, unreachable_code)]
        fn module_lookup(name: $crate::Sym) -> Option<$crate::Val> {
            let n = name.name();
            $(if &*n == $crate::shown_name!($f $($shown)?) { return Some($crate::Func::raw(&n, $f)); })*
            $($(if &*n == stringify!($c) { return Some($v); })*)?
            $(return $other(name);)?
            None
        }
        pub fn module() -> $crate::Val {
            thread_local! {
                static MODULE: $crate::Val = $crate::new_module($name, module_lookup);
            }
            MODULE.with($crate::Val::clone)
        }
    };
}

/// The name under which Python knows a function.
#[macro_export]
macro_rules! shown_name {
    ($f:ident) => {
        stringify!($f).trim_start_matches("r#")
    };
    ($f:ident $shown:ident) => {
        stringify!($shown).trim_start_matches("r#")
    };
}

mod attr;
pub mod builtins;
mod casefix;
mod class;
pub mod codecs;
pub mod collections;
pub mod copy;
pub mod dataclass;
mod dict;
pub mod enums;
mod errors;
mod flow;
pub mod format;
mod func;
pub mod functools;
pub mod hash;
pub mod hashlib;
mod index;
pub mod io;
mod iter;
pub mod itertools;
pub mod json;
mod listsort;
pub mod logs;
pub mod math;
pub mod methods;
pub mod names;
mod ops;
pub mod os;
pub mod re;
mod regex;
mod set;
pub mod strs;
pub mod structs;
mod sym;
pub mod text;
pub mod threading;
pub mod time;
mod tuple;
pub mod typing;
pub mod unicodedata;
mod unidata;
mod val;
pub mod weak;
pub mod zlib;

pub use attr::*;
pub use builtins::{construct, dict_of, list_extend};
pub use class::*;
pub use dict::*;
pub use errors::*;
pub use flow::*;
pub use format::{piece, repr, str};
pub use func::*;
pub use index::*;
pub use iter::*;
pub use names::S;
pub use ops::*;
pub use set::Set;
pub use sym::*;
pub use text::Str;
pub use tuple::Tuple;
pub use val::*;

pub fn new_module(name: &str, lookup: fn(Sym) -> Option<Val>) -> Val {
    Val::Module(std::rc::Rc::new(Module { name: Str::new(name), attrs: Default::default(), lookup }))
}

/// `types.SimpleNamespace`
pub fn namespace(d: Dict) -> Val {
    let o = blank(&thread_class!("SimpleNamespace", "types"), Val::None);
    for e in d.iter() {
        if let Val::Str(s) = &e.key {
            o.set(Sym::new(s), e.value.clone());
        }
    }
    Val::Obj(o)
}
