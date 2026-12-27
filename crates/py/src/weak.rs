//! `weakref`, `types`, `warnings`, `gc`, `secrets`, `importlib`, `locale` and `array`.

use crate::*;
use std::cell::RefCell;
use std::rc::Rc;

/// A reference that keeps its object: nothing here depends on it going away.
struct Ref(Val);

impl Native for Ref {
    fn class(&self) -> Rc<Class> {
        thread_class!("ReferenceType", "weakref")
    }
    fn call(&self, _: Args) -> R {
        Ok(self.0.clone())
    }
    fn hash(&self) -> R<Option<i64>> {
        hash_of(&self.0).map(Some)
    }
    fn repr(&self) -> R<String> {
        Ok("<weakref at 0x7f0000000000>".into())
    }
}

pub fn r#ref(args: Args) -> R {
    Ok(Val::native(Ref(args.pos[0].clone())))
}
pub fn proxy(args: Args) -> R {
    Ok(args.pos[0].clone())
}
/// `weakref.finalize`: the object lives as long as the program.
pub fn finalize(args: Args) -> R {
    let f = args.pos.get(1).cloned().unwrap_or(Val::None);
    let mut rest = args;
    rest.pos.drain(..2.min(rest.pos.len()));
    let rest = RefCell::new(Some(rest));
    Ok(Func::raw("finalize", move |_| match rest.borrow_mut().take() {
        Some(a) => call(&f, a),
        None => Ok(Val::None),
    }))
}

native_module!("weakref"; r#ref, proxy, finalize; WeakValueDictionary = tval(T::Dict), WeakKeyDictionary = tval(T::Dict), WeakSet = tval(T::Set), ReferenceType = Val::Class(thread_class!("ReferenceType", "weakref")));

pub mod types {
    use super::*;

    #[allow(non_snake_case)]
    pub fn SimpleNamespace(args: Args) -> R {
        let mut d = Dict::default();
        for (k, v) in args.kw {
            d.insert(Val::Str(k.name()), v)?;
        }
        Ok(namespace(d))
    }
    #[allow(non_snake_case)]
    pub fn MappingProxyType(args: Args) -> R {
        Ok(args.pos[0].clone())
    }
    #[allow(non_snake_case)]
    pub fn MethodType(args: Args) -> R {
        let (f, this) = (args.pos[0].clone(), args.pos[1].clone());
        Ok(Func::raw("method", move |mut a| {
            a.pos.insert(0, this.clone());
            call(&f, a)
        }))
    }
    #[allow(non_snake_case)]
    pub fn GenericAlias(args: Args) -> R {
        Ok(args.pos[0].clone())
    }

    native_module!("types"; SimpleNamespace, MappingProxyType, MethodType, GenericAlias;
        FunctionType = tval(T::Function), BuiltinFunctionType = tval(T::BuiltinFunction), ModuleType = tval(T::Module), GeneratorType = tval(T::Generator), NoneType = tval(T::NoneType), TracebackType = tval(T::Object));
}

pub mod warnings {
    use super::*;

    pub fn warn(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn simplefilter(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn filterwarnings(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn _deprecated(_: Args) -> R {
        Ok(Val::None)
    }

    struct Caught;

    impl Native for Caught {
        fn class(&self) -> Rc<Class> {
            thread_class!("catch_warnings", "warnings")
        }
        fn enter(&self, _: &Val) -> R {
            Ok(Val::list(vec![]))
        }
        fn repr(&self) -> R<String> {
            Ok("catch_warnings()".into())
        }
    }

    pub fn catch_warnings(_: Args) -> R {
        Ok(Val::native(Caught))
    }

    native_module!("warnings"; warn, simplefilter, filterwarnings, _deprecated, catch_warnings);
}

pub mod gc {
    use super::*;

    pub fn collect(_: Args) -> R {
        Ok(0.into())
    }
    pub fn disable(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn enable(_: Args) -> R {
        Ok(Val::None)
    }

    native_module!("gc"; collect, disable, enable);
}

pub mod secrets {
    use super::*;

    fn random(n: usize) -> R<Vec<u8>> {
        let b = os::urandom(Args::from([n.into()]))?;
        Ok(buffer(&b).unwrap_or_default().into_owned())
    }
    fn size(args: &Args) -> R<usize> {
        Ok(args.pos.first().filter(|v| !v.is_none()).map_or(Ok(32), index_of)? as usize)
    }
    pub fn token_hex(args: Args) -> R {
        Ok(Val::str(random(size(&args)?)?.iter().map(|b| format!("{b:02x}")).collect::<String>()))
    }
    pub fn token_bytes(args: Args) -> R {
        Ok(Val::bytes(random(size(&args)?)?))
    }
    pub fn token_urlsafe(args: Args) -> R {
        let t = codecs::to_base64(&random(size(&args)?)?);
        Ok(Val::str(t.trim_end_matches('=').replace('+', "-").replace('/', "_")))
    }
    pub fn compare_digest(args: Args) -> R {
        eq_v(&args.pos[0], &args.pos[1])
    }

    native_module!("secrets"; token_hex, token_bytes, token_urlsafe, compare_digest);
}

pub mod importlib {
    use super::*;

    pub fn import_module(args: Args) -> R {
        let name = str(&args.pos[0])?;
        os::registered(&name).ok_or_else(|| exc(T::ModuleNotFoundError, format!("No module named '{name}'")))
    }

    native_module!("importlib"; import_module);
}

pub mod array {
    use super::*;

    /// `array.array` of small codes, as a list that knows its type.
    pub fn array(args: Args) -> R {
        let mut out = vec![];
        if let Some(v) = args.pos.get(1) {
            out = match (&*str(&args.pos[0])?, buffer(v)) {
                ("B", Some(b)) => b.iter().map(|b| Val::from(*b)).collect(),
                _ => to_vec(v)?,
            };
        }
        Ok(Val::list(out))
    }

    native_module!("array"; array);
}
