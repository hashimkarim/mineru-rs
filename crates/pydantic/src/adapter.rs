//! `TypeAdapter`

use crate::dump::{Dump, text};
use crate::errors::{Bad, exception};
use crate::fields::FieldInfo;
use crate::model::{Config, Info};
use crate::schema::{Kind, Of, build};
use crate::validate::{State, read_json, validate};
use py::*;
use std::cell::OnceCell;
use std::rc::Rc;

struct Adapter {
    annotation: Val,
    config: Config,
    schema: OnceCell<Of>,
}

fn class() -> Rc<Class> {
    thread_local! {
        static CLASS: Rc<Class> = {
            let c = Class::native("TypeAdapter", "pydantic.type_adapter", vec![]);
            c.make.set(Some(|_, mut args| {
                let config = args.take(S::config).filter(|v| !v.is_none());
                let config = config.map_or(Ok(Config::default()), |c| Config::read(&c))?;
                let [annotation] = args.bind("TypeAdapter", ["type"], 1)?;
                Ok(Val::native(Adapter { annotation, config, schema: OnceCell::new() }))
            }));
            c
        };
    }
    CLASS.with(Rc::clone)
}

#[allow(non_snake_case)]
pub fn TypeAdapter() -> Val {
    Val::Class(class())
}

impl Adapter {
    fn schema(&self) -> R<&Of> {
        if let Some(s) = self.schema.get() {
            return Ok(s);
        }
        let made = build(&self.annotation, &self.config, None)?;
        Ok(self.schema.get_or_init(|| made))
    }

    fn fails(&self, b: Bad) -> Exc {
        let Ok(s) = self.schema() else { return exception(b, "type", false) };
        let (mut title, mut hide) = (s.name(), self.config.hide_input);
        if let Kind::Model(c) | Kind::Dataclass(c) = &s.kind {
            let info = Info::of(c).or_else(|| Info::of_dataclass(c));
            title = info.as_ref().and_then(|i| i.config.title.clone()).unwrap_or(c.name.clone()).to_string();
            hide |= info.is_some_and(|i| i.config.hide_input);
        }
        exception(b, &title, hide)
    }
}

impl Native for Adapter {
    fn class(&self) -> Rc<Class> {
        class()
    }
    fn methods(&self) -> &'static [&'static str] {
        &["validate_python", "validate_json", "dump_python", "dump_json", "rebuild"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let strict = match name {
            S::validate_python | S::validate_json => {
                args.take(S::strict).filter(|v| !v.is_none()).map(|v| truthy(&v)).transpose()?
            }
            _ => None,
        };
        let args = std::mem::take(args);
        Ok(Some(match name {
            S::validate_python => {
                let [v] = args.bind("TypeAdapter.validate_python", ["object"], 1)?;
                validate(self.schema()?, &v, false, &mut State::new(strict, false)).map_err(|b| self.fails(b))?
            }
            S::validate_json => {
                let [data] = args.bind("TypeAdapter.validate_json", ["data"], 1)?;
                let s = self.schema()?;
                read_json(&data)
                    .and_then(|v| validate(s, &v, true, &mut State::new(strict, true)))
                    .map_err(|b| self.fails(b))?
            }
            S::dump_python => {
                let mut args = args;
                let v = args.pos.remove(0);
                Dump::new(&mut args)?.root(&self.schema()?.kind, &v)?
            }
            S::dump_json => {
                let mut args = args;
                let v = args.pos.remove(0);
                let indent = args.take(S::indent).unwrap_or(Val::None);
                args.kw.push((S::mode, "json".into()));
                let v = Dump::new(&mut args)?.root(&self.schema()?.kind, &v)?;
                Val::bytes(text(&v, &indent)?)
            }
            S::rebuild => Val::None,
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        let shown = FieldInfo::new(self.annotation.clone(), None).annotation;
        Ok(format!("TypeAdapter({})", &*repr(&shown)?))
    }
}
