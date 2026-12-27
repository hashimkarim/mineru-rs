//! `SecretStr`: text that does not show itself.

use py::*;
use std::rc::Rc;

struct Secret(Val);

fn class() -> Rc<Class> {
    thread_local! {
        static CLASS: Rc<Class> = {
            let c = Class::native("SecretStr", "pydantic.types", vec![]);
            c.make.set(Some(|_, args| {
                let [v] = args.bind("SecretStr", ["secret_value"], 1)?;
                Ok(new(v))
            }));
            c
        };
    }
    CLASS.with(Rc::clone)
}

#[allow(non_snake_case)]
pub fn SecretStr() -> Val {
    Val::Class(class())
}

pub fn new(v: Val) -> Val {
    Val::native(Secret(v))
}

pub fn is_secret(v: &Val) -> bool {
    v.as_native::<Secret>().is_some()
}

impl Secret {
    fn hidden(&self) -> R<&'static str> {
        Ok(if truthy(&self.0)? { "**********" } else { "" })
    }
}

impl Native for Secret {
    fn class(&self) -> Rc<Class> {
        class()
    }
    fn methods(&self) -> &'static [&'static str] {
        &["get_secret_value"]
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok((name == S::get_secret_value).then(|| self.0.clone()))
    }
    fn len(&self) -> Option<R<usize>> {
        Some(py::len(&self.0).map(|n| n as usize))
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        other.as_native::<Secret>().map(|o| eq_v(&self.0, &o.0)).transpose()
    }
    fn hash(&self) -> R<Option<i64>> {
        hash_of(&self.0).map(Some)
    }
    fn repr(&self) -> R<String> {
        Ok(format!("SecretStr('{}')", self.hidden()?))
    }
    fn str(&self) -> R<String> {
        Ok(self.hidden()?.into())
    }
}
