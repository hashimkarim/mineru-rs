//! `hashlib`

use crate::*;
use sha2::digest::DynDigest;
use std::cell::RefCell;
use std::rc::Rc;

struct Digest {
    name: &'static str,
    state: RefCell<Box<dyn DynDigest>>,
}

fn start(name: &str) -> R<Digest> {
    let (name, state): (_, Box<dyn DynDigest>) = match &*name.to_lowercase() {
        "sha256" => ("sha256", Box::new(sha2::Sha256::default())),
        "sha512" => ("sha512", Box::new(sha2::Sha512::default())),
        "sha1" => ("sha1", Box::new(sha1::Sha1::default())),
        "md5" => ("md5", Box::new(md5::Md5::default())),
        n => return raise(T::ValueError, format!("unsupported hash type {n}")),
    };
    Ok(Digest { name, state: RefCell::new(state) })
}

fn made(name: &str, data: Option<&Val>) -> R {
    let d = start(name)?;
    if let Some(v) = data {
        d.update(v)?;
    }
    Ok(Val::native(d))
}

impl Digest {
    fn update(&self, v: &Val) -> R<()> {
        match (v, buffer(v)) {
            (_, Some(b)) => self.state.borrow_mut().update(&b),
            (Val::Str(_), _) => return raise(T::TypeError, "Strings must be encoded before hashing"),
            _ => return raise(T::TypeError, "object supporting the buffer API required"),
        }
        Ok(())
    }

    fn done(&self) -> Vec<u8> {
        self.state.borrow().box_clone().finalize().to_vec()
    }
}

impl Native for Digest {
    fn class(&self) -> Rc<Class> {
        thread_class!("HASH", "_hashlib")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::name => Some(Val::str(self.name)),
            S::digest_size => Some(self.done().len().into()),
            S::block_size => Some(Val::Int(if self.name == "sha512" { 128 } else { 64 })),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["update", "digest", "hexdigest", "copy"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::update => {
                self.update(&args.pos[0])?;
                Val::None
            }
            S::digest => Val::bytes(self.done()),
            S::hexdigest => Val::str(self.done().iter().map(|b| format!("{b:02x}")).collect::<String>()),
            S::copy => Val::native(Digest { name: self.name, state: RefCell::new(self.state.borrow().box_clone()) }),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<{} _hashlib.HASH object @ 0x7f0000000000>", self.name))
    }
}

pub fn sha256(args: Args) -> R {
    made("sha256", args.pos.first())
}
pub fn sha512(args: Args) -> R {
    made("sha512", args.pos.first())
}
pub fn sha1(args: Args) -> R {
    made("sha1", args.pos.first())
}
pub fn md5(args: Args) -> R {
    made("md5", args.pos.first())
}
pub fn new(args: Args) -> R {
    made(&*str(&args.pos[0])?, args.pos.get(1))
}
pub fn file_digest(args: Args) -> R {
    let d = start(&*str(&args.pos[1])?)?;
    loop {
        let part = call_method(&args.pos[0], S::read, Args::from([Val::Int(1 << 18)]))?;
        if !truthy(&part)? {
            return Ok(Val::native(d));
        }
        d.update(&part)?;
    }
}

native_module!("hashlib"; sha256, sha512, sha1, md5, new, file_digest);
