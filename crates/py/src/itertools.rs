//! `itertools` and `contextlib`

use crate::*;
use std::cell::RefCell;
use std::rc::Rc;

fn made(f: impl FnMut() -> R<Option<Val>> + 'static) -> R {
    Ok(Val::iter(It::Fn(Box::new(f))))
}

pub fn chain(args: Args) -> R {
    chained(It::Owned(args.pos.into_vec().into_iter()))
}

pub fn from_iterable(args: Args) -> R {
    chained(iter(&args.pos[0])?)
}

fn chained(mut sources: It) -> R {
    let mut now: Option<It> = None;
    made(move || {
        loop {
            if let Some(it) = &mut now
                && let Some(v) = it.next()?
            {
                return Ok(Some(v));
            }
            match sources.next()? {
                Some(s) => now = Some(iter(&s)?),
                None => return Ok(None),
            }
        }
    })
}

pub fn islice(args: Args) -> R {
    let mut it = iter(&args.pos[0])?;
    let get = |i: usize, d: i64| args.pos.get(i).filter(|v| !v.is_none()).map_or(Ok(d), index_of);
    let (start, stop, step) =
        if args.pos.len() == 2 { (0, get(1, i64::MAX)?, 1) } else { (get(1, 0)?, get(2, i64::MAX)?, get(3, 1)?) };
    if start < 0 || stop < 0 || step < 1 {
        return raise(T::ValueError, "Indices for islice() must be None or an integer: 0 <= x <= sys.maxsize.");
    }
    let (mut at, mut next) = (0, start);
    made(move || {
        while at < next.min(stop) {
            at += 1;
            if it.next()?.is_none() {
                next = i64::MAX;
                stop_at(&mut at);
                return Ok(None);
            }
        }
        if next >= stop {
            return Ok(None);
        }
        at += 1;
        next = next.saturating_add(step);
        it.next()
    })
}

fn stop_at(at: &mut i64) {
    *at = i64::MAX;
}

pub fn pairwise(args: Args) -> R {
    let mut it = iter(&args.pos[0])?;
    let mut last = it.next()?;
    made(move || {
        let Some(a) = last.take() else { return Ok(None) };
        let Some(b) = it.next()? else { return Ok(None) };
        last = Some(b.clone());
        Ok(Some(Val::tuple([a, b])))
    })
}

pub fn combinations(args: Args) -> R {
    let (pool, r) = (to_vec(&args.pos[0])?, index_of(&args.pos[1])?.max(0) as usize);
    let (n, mut at, mut first) = (pool.len(), (0..r).collect::<Vec<_>>(), true);
    made(move || {
        if r > n {
            return Ok(None);
        }
        if !first {
            let Some(i) = (0..r).rev().find(|i| at[*i] != i + n - r) else { return Ok(None) };
            at[i] += 1;
            for j in i + 1..r {
                at[j] = at[j - 1] + 1;
            }
        }
        first = false;
        Ok(Some(Val::tuple(at.iter().map(|i| pool[*i].clone()).collect::<Vec<_>>())))
    })
}

pub fn permutations(args: Args) -> R {
    let pool = to_vec(&args.pos[0])?;
    let r = args.pos.get(1).map_or(Ok(pool.len() as i64), index_of)? as usize;
    let n = pool.len();
    let mut out = vec![];
    fn go(pool: &[Val], r: usize, used: &mut Vec<usize>, out: &mut Vec<Val>) {
        if used.len() == r {
            out.push(Val::tuple(used.iter().map(|i| pool[*i].clone()).collect::<Vec<_>>()));
            return;
        }
        for i in 0..pool.len() {
            if !used.contains(&i) {
                used.push(i);
                go(pool, r, used, out);
                used.pop();
            }
        }
    }
    if r <= n {
        go(&pool, r, &mut vec![], &mut out);
    }
    Ok(Val::iter(It::Owned(out.into_iter())))
}

pub fn product(mut args: Args) -> R {
    let repeat = args.take(S::repeat).map_or(Ok(1), |v| index_of(&v))?;
    let one = args.pos.iter().map(to_vec).collect::<R<Vec<_>>>()?;
    let pools: Vec<Vec<Val>> = (0..repeat).flat_map(|_| one.clone()).collect();
    let mut at = vec![0usize; pools.len()];
    let mut done = pools.iter().any(Vec::is_empty);
    made(move || {
        if done {
            return Ok(None);
        }
        let row = Val::tuple(at.iter().zip(&pools).map(|(i, p)| p[*i].clone()).collect::<Vec<_>>());
        done = true;
        for i in (0..at.len()).rev() {
            at[i] += 1;
            if at[i] < pools[i].len() {
                done = false;
                break;
            }
            at[i] = 0;
        }
        Ok(Some(row))
    })
}

pub fn zip_longest(mut args: Args) -> R {
    let fill = args.take(S::fillvalue).unwrap_or(Val::None);
    let mut all = args.pos.iter().map(|v| iter(v).map(Some)).collect::<R<Vec<_>>>()?;
    made(move || {
        let mut row = vec![];
        for slot in all.iter_mut() {
            let v = match slot {
                Some(it) => it.next()?,
                None => None,
            };
            if v.is_none() {
                *slot = None;
            }
            row.push(v.unwrap_or_else(|| fill.clone()));
        }
        Ok(all.iter().any(Option::is_some).then(|| Val::tuple(row)))
    })
}

pub fn accumulate(args: Args) -> R {
    let [items, f, initial] = args.bind("accumulate", ["iterable", "func", "initial"], 1)?;
    let mut it = iter(&items)?;
    let mut total = Some(initial).filter(|v| !matches!(v, Val::Unbound | Val::None));
    let mut first = total.is_some();
    made(move || {
        if first {
            first = false;
            return Ok(total.clone());
        }
        let Some(v) = it.next()? else { return Ok(None) };
        total = Some(match &total {
            None => v,
            Some(t) if matches!(f, Val::Unbound | Val::None) => add(t, &v)?,
            Some(t) => call(&f, Args::from([t.clone(), v]))?,
        });
        Ok(total.clone())
    })
}

pub fn count(args: Args) -> R {
    let [start, step] = args.bind("count", ["start", "step"], 0)?;
    let or = |v: Val, d: i64| if matches!(v, Val::Unbound) { Val::Int(d) } else { v };
    let (mut now, step) = (or(start, 0), or(step, 1));
    made(move || {
        let v = now.clone();
        now = add(&now, &step)?;
        Ok(Some(v))
    })
}

pub fn repeat(args: Args) -> R {
    let [v, times] = args.bind("repeat", ["object", "times"], 1)?;
    let mut left = if matches!(times, Val::Unbound) { None } else { Some(index_of(&times)?) };
    made(move || {
        if let Some(n) = &mut left {
            if *n <= 0 {
                return Ok(None);
            }
            *n -= 1;
        }
        Ok(Some(v.clone()))
    })
}

pub fn cycle(args: Args) -> R {
    let (mut it, mut kept, mut at) = (iter(&args.pos[0])?, vec![], None);
    made(move || {
        if at.is_none() {
            if let Some(v) = it.next()? {
                kept.push(v.clone());
                return Ok(Some(v));
            }
            at = Some(0);
        }
        if kept.is_empty() {
            return Ok(None);
        }
        let i = at.unwrap_or(0);
        at = Some((i + 1) % kept.len());
        Ok(Some(kept[i].clone()))
    })
}

pub fn starmap(args: Args) -> R {
    let (f, mut it) = (args.pos[0].clone(), iter(&args.pos[1])?);
    made(move || it.next()?.map(|v| call(&f, Args::from(to_vec(&v)?))).transpose())
}

pub fn takewhile(args: Args) -> R {
    let (f, mut it, mut done) = (args.pos[0].clone(), iter(&args.pos[1])?, false);
    made(move || {
        if done {
            return Ok(None);
        }
        let Some(v) = it.next()? else { return Ok(None) };
        done = !truthy(&call1(&f, v.clone())?)?;
        Ok((!done).then_some(v))
    })
}

pub fn dropwhile(args: Args) -> R {
    let (f, mut it, mut started) = (args.pos[0].clone(), iter(&args.pos[1])?, false);
    made(move || {
        while let Some(v) = it.next()? {
            if started || !truthy(&call1(&f, v.clone())?)? {
                started = true;
                return Ok(Some(v));
            }
        }
        Ok(None)
    })
}

pub fn filterfalse(args: Args) -> R {
    let (f, mut it) = (args.pos[0].clone(), iter(&args.pos[1])?);
    made(move || {
        while let Some(v) = it.next()? {
            if !truthy(&if f.is_none() { v.clone() } else { call1(&f, v.clone())? })? {
                return Ok(Some(v));
            }
        }
        Ok(None)
    })
}

/// The groups are gathered at once, which only differs if a group is left
/// half read.
pub fn groupby(args: Args) -> R {
    let [items, key] = args.bind("groupby", ["iterable", "key"], 1)?;
    let key_of =
        move |v: &Val| if matches!(key, Val::Unbound | Val::None) { Ok(v.clone()) } else { call1(&key, v.clone()) };
    let mut it = iter(&items)?;
    let mut ahead: Option<(Val, Val)> = None;
    made(move || {
        let (k, v) = match ahead.take() {
            Some(p) => p,
            None => match it.next()? {
                Some(v) => (key_of(&v)?, v),
                None => return Ok(None),
            },
        };
        let mut group = vec![v];
        while let Some(v) = it.next()? {
            let own = key_of(&v)?;
            if eq(&own, &k)? {
                group.push(v);
            } else {
                ahead = Some((own, v));
                break;
            }
        }
        Ok(Some(Val::tuple([k, Val::iter(It::Owned(group.into_iter()))])))
    })
}

fn chain_value(name: Sym) -> Option<Val> {
    (name == S::chain).then(|| {
        let f = Func::raw("chain", chain);
        let _ = set_attr_plain(&f, S::from_iterable, Func::raw("from_iterable", from_iterable));
        f
    })
}

native_module!("itertools"; islice, pairwise, combinations, permutations, product, zip_longest, accumulate, count, repeat, cycle, starmap, takewhile, dropwhile, filterfalse, groupby => chain_value);

pub mod contextlib {
    use super::*;

    /// A generator that is used as a context manager.
    struct Manager {
        generator: Val,
        /// The call that made it, for use as a decorator.
        again: Val,
    }

    impl Native for Manager {
        fn class(&self) -> Rc<Class> {
            thread_class!("_GeneratorContextManager", "contextlib")
        }
        fn enter(&self, _: &Val) -> R {
            match next_of(&self.generator)? {
                Some(v) => Ok(v),
                None => raise(T::RuntimeError, "generator didn't yield"),
            }
        }
        fn exit(&self, _: &Val, exception: Option<&Exc>) -> R<bool> {
            let Val::Iter(i) = &self.generator else { return Ok(false) };
            let sent = exception.map_or(Ok(Val::None), |e| Err(e.clone()));
            let step = {
                let It::Gen(g) = &mut *i.borrow_mut() else { return Ok(false) };
                g.resume(sent)
            };
            match (step, exception) {
                (Ok(None), None) => Ok(false),
                (Ok(None), Some(_)) => Ok(true),
                (Ok(Some(_)), None) => raise(T::RuntimeError, "generator didn't stop"),
                (Ok(Some(_)), Some(_)) => raise(T::RuntimeError, "generator didn't stop after throw()"),
                (Err(e), Some(was)) if Rc::ptr_eq(&e.0, &was.0) => Ok(false),
                (Err(e), _) => Err(e),
            }
        }
        fn call(&self, args: Args) -> R {
            let (f, again) = (args.pos[0].clone(), self.again.clone());
            let g = Func::raw("inner", move |args| {
                let cm = call0(&again)?;
                enter(&cm)?;
                let flow = match call(&f, args) {
                    Ok(v) => Flow::Return(v),
                    Err(e) => Flow::Raise(e),
                };
                match leave(&cm, flow)? {
                    Flow::Return(v) => Ok(v),
                    Flow::Raise(e) => Err(e),
                    _ => Ok(Val::None),
                }
            });
            functools::update_wrapper(Args::from([g, args.pos[0].clone()]))
        }
        fn repr(&self) -> R<String> {
            Ok("<contextlib._GeneratorContextManager object at 0x7f0000000000>".into())
        }
    }

    pub fn contextmanager(args: Args) -> R {
        let f = args.pos[0].clone();
        fn make(f: Val, args: Args) -> R {
            let generator = call(&f, args.clone())?;
            let again = Func::raw("again", move |_| make(f.clone(), args.clone()));
            Ok(Val::native(Manager { generator, again }))
        }
        let g = Func::method("contextmanager", move |args| make(f.clone(), args));
        functools::update_wrapper(Args::from([g, args.pos[0].clone()]))
    }

    struct Closing(Val);
    impl Native for Closing {
        fn class(&self) -> Rc<Class> {
            thread_class!("closing", "contextlib")
        }
        fn enter(&self, _: &Val) -> R {
            Ok(self.0.clone())
        }
        fn exit(&self, _: &Val, _: Option<&Exc>) -> R<bool> {
            call_method(&self.0, S::close, Args::default())?;
            Ok(false)
        }
        fn repr(&self) -> R<String> {
            Ok("<contextlib.closing object at 0x7f0000000000>".into())
        }
    }
    pub fn closing(args: Args) -> R {
        Ok(Val::native(Closing(args.pos[0].clone())))
    }

    struct Suppress(Val);
    impl Native for Suppress {
        fn class(&self) -> Rc<Class> {
            thread_class!("suppress", "contextlib")
        }
        fn enter(&self, _: &Val) -> R {
            Ok(Val::None)
        }
        fn exit(&self, _: &Val, e: Option<&Exc>) -> R<bool> {
            e.map_or(Ok(false), |e| e.matches(&self.0))
        }
        fn repr(&self) -> R<String> {
            Ok("<contextlib.suppress object at 0x7f0000000000>".into())
        }
    }
    pub fn suppress(args: Args) -> R {
        Ok(Val::native(Suppress(Val::tuple(args.pos.to_vec()))))
    }

    struct Null(Val);
    impl Native for Null {
        fn class(&self) -> Rc<Class> {
            thread_class!("nullcontext", "contextlib")
        }
        fn enter(&self, _: &Val) -> R {
            Ok(self.0.clone())
        }
        fn repr(&self) -> R<String> {
            Ok("<contextlib.nullcontext object at 0x7f0000000000>".into())
        }
    }
    pub fn nullcontext(args: Args) -> R {
        Ok(Val::native(Null(args.pos.first().cloned().unwrap_or(Val::None))))
    }

    /// `ExitStack`: callbacks and contexts that end in reverse order.
    #[derive(Default)]
    struct Stack(RefCell<Vec<Undo>>);
    enum Undo {
        Context(Val),
        Exit(Val),
        Call(Val, Args),
    }
    impl Stack {
        fn unwind(&self, mut now: Option<Exc>) -> R<bool> {
            let had = now.is_some();
            loop {
                let Some(u) = self.0.borrow_mut().pop() else { break };
                let was = now.clone();
                let args = |e: &Option<Exc>| match e {
                    Some(e) => Args::from([Val::Class(e.0.cls.clone()), e.val(), Val::None]),
                    None => Args::from([Val::None, Val::None, Val::None]),
                };
                let r = match u {
                    Undo::Context(cm) => {
                        let flow = now.clone().map_or(Flow::Done, Flow::Raise);
                        leave(&cm, flow).map(|f| was.is_some() && matches!(f, Flow::Done))
                    }
                    Undo::Exit(f) => call(&f, args(&now)).and_then(|v| truthy(&v)),
                    Undo::Call(f, a) => call(&f, a).map(|_| false),
                };
                match r {
                    Ok(true) => now = None,
                    Ok(false) => {}
                    Err(e) => now = Some(e),
                }
            }
            match now {
                Some(e) => Err(e),
                None => Ok(had),
            }
        }
    }
    impl Native for Stack {
        fn class(&self) -> Rc<Class> {
            thread_class!("ExitStack", "contextlib")
        }
        fn exit(&self, _: &Val, e: Option<&Exc>) -> R<bool> {
            match self.unwind(e.cloned()) {
                Err(x) if e.is_some_and(|e| Rc::ptr_eq(&e.0, &x.0)) => Ok(false),
                r => r,
            }
        }
        fn methods(&self) -> &'static [&'static str] {
            &["enter_context", "callback", "push", "pop_all", "close"]
        }
        fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
            Ok(Some(match name {
                S::enter_context => {
                    let v = enter(&args.pos[0])?;
                    self.0.borrow_mut().push(Undo::Context(args.pos[0].clone()));
                    v
                }
                S::callback => {
                    let mut a = std::mem::take(args);
                    let f = a.pos.remove(0);
                    self.0.borrow_mut().push(Undo::Call(f.clone(), a));
                    f
                }
                S::push => {
                    let v = args.pos[0].clone();
                    let is_context =
                        matches!(&v, Val::Obj(o) if o.cls.find(S::__exit__).is_some()) || matches!(v, Val::Native(_));
                    self.0.borrow_mut().push(if is_context { Undo::Context(v.clone()) } else { Undo::Exit(v.clone()) });
                    v
                }
                S::pop_all => Val::native(Stack(self.0.take().into())),
                S::close => {
                    self.unwind(None)?;
                    Val::None
                }
                _ => return Ok(None),
            }))
        }
        fn repr(&self) -> R<String> {
            Ok("<contextlib.ExitStack object at 0x7f0000000000>".into())
        }
    }
    #[allow(non_snake_case)]
    pub fn ExitStack(_: Args) -> R {
        Ok(Val::native(Stack::default()))
    }

    native_module!("contextlib"; contextmanager, closing, suppress, nullcontext, ExitStack; AbstractContextManager = typing::special("AbstractContextManager"));
}

pub mod contextvars {
    use super::*;

    struct Var {
        name: Str,
        default: Val,
        value: RefCell<Val>,
    }
    struct Token(Val, Val);
    functools::simple_native!(Token, thread_class!("Token", "contextvars"));

    impl Native for Var {
        fn class(&self) -> Rc<Class> {
            thread_class!("ContextVar", "contextvars")
        }
        fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
            Ok((name == S::name).then(|| Val::Str(self.name.clone())))
        }
        fn methods(&self) -> &'static [&'static str] {
            &["get", "set", "reset"]
        }
        fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
            Ok(Some(match name {
                S::get => {
                    let v = self.value.borrow().clone();
                    match (v, args.pos.first()) {
                        (Val::Unbound, Some(d)) => d.clone(),
                        (Val::Unbound, None) if matches!(self.default, Val::Unbound) => {
                            return raise(T::LookupError, format!("<ContextVar name='{}'>", &*self.name));
                        }
                        (Val::Unbound, None) => self.default.clone(),
                        (v, _) => v,
                    }
                }
                S::set => {
                    let old = self.value.replace(args.pos[0].clone());
                    Val::native(Token(this.clone(), old))
                }
                S::reset => {
                    let Some(t) = args.pos[0].as_native::<Token>() else {
                        return raise(T::TypeError, "expected an instance of Token");
                    };
                    if !t.0.is(this) {
                        return raise(T::ValueError, "Token was created by a different ContextVar");
                    }
                    *self.value.borrow_mut() = t.1.clone();
                    Val::None
                }
                _ => return Ok(None),
            }))
        }
        fn repr(&self) -> R<String> {
            Ok(format!("<ContextVar name='{}'>", &*self.name))
        }
    }

    #[allow(non_snake_case)]
    pub fn ContextVar(mut args: Args) -> R {
        let default = args.take(S::default).unwrap_or(Val::Unbound);
        Ok(Val::native(Var { name: str(&args.pos[0])?, default, value: RefCell::new(Val::Unbound) }))
    }

    native_module!("contextvars"; ContextVar);
}
