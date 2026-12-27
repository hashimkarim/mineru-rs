//! Views of dictionaries and `collections`.

use crate::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// `d.keys()`, `d.values()`, `d.items()`
pub struct View {
    pub map: Rc<DictObj>,
    pub part: Part,
}

impl View {
    pub fn is_set(&self) -> bool {
        self.part != Part::Values
    }
}

impl Native for View {
    fn class(&self) -> Rc<Class> {
        match self.part {
            Part::Keys => thread_class!("dict_keys", "builtins"),
            Part::Values => thread_class!("dict_values", "builtins"),
            Part::Items => thread_class!("dict_items", "builtins"),
        }
    }
    fn len(&self) -> Option<R<usize>> {
        Some(Ok(self.map.map.borrow().len()))
    }
    fn iter(&self, _: &Val) -> R<It> {
        Ok(It::Dict(self.map.clone(), 0, self.part, self.map.map.borrow().len()))
    }
    fn contains(&self, this: &Val, item: &Val) -> R<bool> {
        match (self.part, item) {
            (Part::Keys, k) => self.map.map.borrow().contains(k),
            (Part::Items, Val::Tuple(t)) if t.len() == 2 => {
                let found = self.map.map.borrow().get(&t[0])?.cloned();
                found.map_or(Ok(false), |v| Ok(v.is(&t[1]) || eq(&v, &t[1])?))
            }
            (Part::Items, _) => Ok(false),
            _ => {
                for v in to_vec(this)? {
                    if v.is(item) || eq(&v, item)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
    fn eq(&self, this: &Val, other: &Val) -> R<Option<Val>> {
        if !self.is_set() {
            return Ok(None);
        }
        let set = |v: &Val| Set::from_vals(to_vec(v)?);
        match other {
            Val::Set(_) | Val::FrozenSet(_) => {}
            v if v.as_native::<View>().is_some_and(View::is_set) => {}
            _ => return Ok(None),
        }
        let (a, b) = (set(this)?, set(other)?);
        Ok(Some(Val::Bool(a.len() == b.len() && a.is_subset(&b)?)))
    }
    fn compare(&self, this: &Val, op: Cmp, other: &Val) -> R<Option<Val>> {
        if !self.is_set() {
            return Ok(None);
        }
        let (a, b) = (Set::from_vals(to_vec(this)?)?, Set::from_vals(to_vec(other)?)?);
        compare(op, &Val::set(a), &Val::set(b)).map(Some)
    }
    fn binary(&self, this: &Val, op: Op, other: &Val, reflected: bool) -> R<Option<Val>> {
        if !self.is_set()
            || !matches!(op, Op::And | Op::Or | Op::Sub | Op::Xor)
            || !matches!(other, Val::List(_) | Val::Tuple(_) | Val::Iter(_) | Val::Dict(_))
        {
            return Ok(None);
        }
        let (a, b) = (Val::set(Set::from_vals(to_vec(this)?)?), Val::set(Set::from_vals(to_vec(other)?)?));
        if reflected { binary(op, &b, &a) } else { binary(op, &a, &b) }.map(Some)
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(match name {
            S::isdisjoint => {
                Some(Val::Bool(Set::from_vals(to_vec(this)?)?.is_disjoint(&Set::from_vals(to_vec(&args.pos[0])?)?)?))
            }
            _ => None,
        })
    }
    fn repr(&self) -> R<String> {
        let all = drain(&mut It::Dict(self.map.clone(), 0, self.part, self.map.map.borrow().len()))?;
        Ok(format!("{}({})", &*self.class().name, &*repr(&Val::list(all))?))
    }
}

pub struct Deque {
    pub items: RefCell<VecDeque<Val>>,
    pub max: Option<usize>,
}

impl Deque {
    fn push(&self, v: Val) {
        let mut items = self.items.borrow_mut();
        items.push_back(v);
        if self.max.is_some_and(|m| items.len() > m) {
            items.pop_front();
        }
    }

    fn place(&self, key: &Val) -> R<usize> {
        let (i, n) = (index_of(key)?, self.items.borrow().len() as i64);
        let i = if i < 0 { i + n } else { i };
        if (0..n).contains(&i) { Ok(i as usize) } else { raise(T::IndexError, "deque index out of range") }
    }
}

impl Native for Deque {
    fn class(&self) -> Rc<Class> {
        cls(T::Deque)
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok((name == S::maxlen).then(|| self.max.into()))
    }
    fn len(&self) -> Option<R<usize>> {
        Some(Ok(self.items.borrow().len()))
    }
    fn iter(&self, this: &Val) -> R<It> {
        let (this, mut i, size) = (this.clone(), 0, self.items.borrow().len());
        Ok(It::Fn(Box::new(move || {
            let Some(d) = this.as_native::<Deque>() else { return Ok(None) };
            let items = d.items.borrow();
            if items.len() != size {
                return raise(T::RuntimeError, "deque mutated during iteration");
            }
            i += 1;
            Ok(items.get(i - 1).cloned())
        })))
    }
    fn getitem(&self, key: &Val) -> R {
        let i = self.place(key)?;
        Ok(self.items.borrow()[i].clone())
    }
    fn setitem(&self, key: &Val, value: Val) -> R<()> {
        let i = self.place(key)?;
        self.items.borrow_mut()[i] = value;
        Ok(())
    }
    fn delitem(&self, key: &Val) -> R<()> {
        let i = self.place(key)?;
        self.items.borrow_mut().remove(i);
        Ok(())
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        let Some(o) = other.as_native::<Deque>() else { return Ok(None) };
        let list = |d: &Deque| Val::list(d.items.borrow().iter().cloned().collect());
        eq_v(&list(self), &list(o)).map(Some)
    }
    fn methods(&self) -> &'static [&'static str] {
        &[
            "append",
            "appendleft",
            "pop",
            "popleft",
            "extend",
            "extendleft",
            "clear",
            "rotate",
            "remove",
            "index",
            "count",
            "copy",
            "reverse",
        ]
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let empty = || exc(T::IndexError, "pop from an empty deque");
        let first = |args: &mut Args| std::mem::take(&mut args.pos[0]);
        Ok(Some(match name {
            S::append => {
                self.push(first(args));
                Val::None
            }
            S::appendleft => {
                let mut items = self.items.borrow_mut();
                items.push_front(first(args));
                if self.max.is_some_and(|m| items.len() > m) {
                    items.pop_back();
                }
                Val::None
            }
            S::pop => self.items.borrow_mut().pop_back().ok_or_else(empty)?,
            S::popleft => self.items.borrow_mut().pop_front().ok_or_else(empty)?,
            S::extend => {
                for v in to_vec(&args.pos[0])? {
                    self.push(v);
                }
                Val::None
            }
            S::extendleft => {
                for v in to_vec(&args.pos[0])? {
                    self.items.borrow_mut().push_front(v);
                }
                Val::None
            }
            S::clear => {
                self.items.borrow_mut().clear();
                Val::None
            }
            S::rotate => {
                let mut items = self.items.borrow_mut();
                if !items.is_empty() {
                    let n = args.pos.first().map_or(Ok(1), index_of)?.rem_euclid(items.len() as i64);
                    items.rotate_right(n as usize);
                }
                Val::None
            }
            S::remove | S::index | S::count => {
                let mut found = vec![];
                for (i, v) in to_vec(this)?.iter().enumerate() {
                    if v.is(&args.pos[0]) || eq(v, &args.pos[0])? {
                        found.push(i);
                    }
                }
                match (name, found.first()) {
                    (S::count, _) => found.len().into(),
                    (S::index, Some(i)) => (*i).into(),
                    (S::remove, Some(i)) => {
                        self.items.borrow_mut().remove(*i);
                        Val::None
                    }
                    _ => return raise(T::ValueError, format!("{} is not in deque", &*repr(&args.pos[0])?)),
                }
            }
            S::copy => Val::native(Deque { items: self.items.clone(), max: self.max }),
            S::reverse => {
                self.items.borrow_mut().make_contiguous().reverse();
                Val::None
            }
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        let list = repr(&Val::list(self.items.borrow().iter().cloned().collect()))?;
        Ok(match self.max {
            Some(m) => format!("deque({}, maxlen={m})", &*list),
            None => format!("deque({})", &*list),
        })
    }
}

pub fn deque(args: Args) -> R {
    let [items, max] = args.bind("deque", ["iterable", "maxlen"], 0)?;
    let max = if matches!(max, Val::Unbound | Val::None) { None } else { Some(index_of(&max)?.max(0) as usize) };
    let d = Deque { items: Default::default(), max };
    if !matches!(items, Val::Unbound) {
        for v in to_vec(&items)? {
            d.push(v);
        }
    }
    Ok(Val::native(d))
}

pub fn count_into(map: &RefCell<Dict>, items: &Val, sign: i64) -> R<()> {
    let bump = |k: Val, by: &Val| -> R<()> {
        let old = map.borrow().get(&k)?.cloned().unwrap_or(Val::Int(0));
        let new = if sign < 0 { sub(&old, by)? } else { add(&old, by)? };
        map.borrow_mut().insert(k, new)?;
        Ok(())
    };
    if let Val::Dict(d) = items {
        let all: Vec<_> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
        return all.into_iter().try_for_each(|(k, v)| bump(k, &v));
    }
    let mut it = iter(items)?;
    while let Some(k) = it.next()? {
        bump(k, &Val::Int(1))?;
    }
    Ok(())
}

/// Sorted by count, the largest first, equal ones in their order.
pub fn most_common(mut items: Vec<(Val, Val)>) -> R<Vec<(Val, Val)>> {
    let mut failed = None;
    items.sort_by(|a, b| match lt(&b.1, &a.1) {
        Ok(true) => std::cmp::Ordering::Less,
        Ok(false) => match lt(&a.1, &b.1) {
            Ok(true) => std::cmp::Ordering::Greater,
            _ => std::cmp::Ordering::Equal,
        },
        Err(e) => {
            failed = Some(e);
            std::cmp::Ordering::Equal
        }
    });
    failed.map_or(Ok(items), Err)
}

/// `Counter` arithmetic: only positive counts remain.
pub fn counter_op(op: Op, a: &DictObj, b: &DictObj) -> R {
    let (a, b) = (a.map.borrow(), b.map.borrow());
    let zero = Val::Int(0);
    let mut out = Dict::new();
    for e in a.iter() {
        let other = b.get(&e.key)?.unwrap_or(&zero);
        let n = match op {
            Op::Add => add(&e.value, other)?,
            Op::Sub => sub(&e.value, other)?,
            Op::And => {
                if lt(&e.value, other)? {
                    e.value.clone()
                } else {
                    other.clone()
                }
            }
            _ => {
                if lt(&e.value, other)? {
                    other.clone()
                } else {
                    e.value.clone()
                }
            }
        };
        if gt(&n, 0)? {
            out.insert(e.key.clone(), n)?;
        }
    }
    if op != Op::And {
        for e in b.iter() {
            if !a.contains(&e.key)? {
                let n = if op == Op::Sub { neg(&e.value)? } else { e.value.clone() };
                if gt(&n, 0)? {
                    out.insert(e.key.clone(), n)?;
                }
            }
        }
    }
    Ok(Val::dict_of(DictKind::Counter, out))
}

pub fn counter_eq(a: &Dict, b: &Dict) -> R<bool> {
    let zero = Val::Int(0);
    for (x, y) in [(a, b), (b, a)] {
        for e in x.iter() {
            if !eq(&e.value, y.get(&e.key)?.unwrap_or(&zero))? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn named_class(class: &Rc<Class>, names: &[Sym], defaults: &Dict) -> R<()> {
    for (i, n) in names.iter().enumerate() {
        class.set(*n, Val::native(functools::Element(i)));
    }
    class.set(S::_fields, Val::tuple(names.iter().map(|n| Val::Str(n.name())).collect::<Vec<_>>()));
    class.set(S::_field_defaults, Val::dict(defaults.copy()));
    class.make.set(Some(make_named));
    class.set(
        S::_asdict,
        Func::method("_asdict", |a| {
            let mut d = Dict::new();
            let fields = attr(&a.pos[0], S::_fields)?;
            for (k, v) in to_vec(&fields)?.into_iter().zip(to_vec(&a.pos[0])?) {
                d.insert(k, v)?;
            }
            Ok(Val::dict(d))
        }),
    );
    class.set(
        S::_replace,
        Func::method("_replace", |a| {
            let Val::Obj(o) = &a.pos[0] else { return Ok(Val::None) };
            let mut all = to_vec(&a.pos[0])?;
            let fields = to_vec(&attr(&a.pos[0], S::_fields)?)?;
            for (n, v) in a.kw {
                match fields.iter().position(|f| matches!(f, Val::Str(s) if *s == n.name())) {
                    Some(i) => all[i] = v,
                    None => return raise(T::ValueError, format!("Got unexpected field names: ['{}']", &*n.name())),
                }
            }
            Ok(Val::Obj(blank(&o.cls, Val::tuple(all))))
        }),
    );
    class.set(
        S::_make,
        Val::native(functools::Wrapped {
            function: Func::method("_make", |a| match &a.pos[0] {
                Val::Class(c) => Ok(Val::Obj(blank(c, Val::tuple(to_vec(&a.pos[1])?)))),
                _ => Ok(Val::None),
            }),
            to_class: true,
        }),
    );
    if class.own(S::__repr__).is_none() {
        class.set(
            S::__repr__,
            Func::method("__repr__", |a| {
                let mut parts = vec![];
                for (k, v) in to_vec(&attr(&a.pos[0], S::_fields)?)?.iter().zip(to_vec(&a.pos[0])?) {
                    parts.push(format!("{}={}", &*str(k)?, &*repr(&v)?));
                }
                Ok(Val::str(format!("{}({})", type_name(&a.pos[0]), parts.join(", "))))
            }),
        );
    }
    Ok(())
}

fn make_named(class: &Rc<Class>, args: Args) -> R {
    let (fields, defaults) =
        (class.find(S::_fields).unwrap_or_default(), class.find(S::_field_defaults).unwrap_or_default());
    let (Val::Tuple(fields), Val::Dict(defaults)) = (fields, defaults) else {
        return raise(T::TypeError, "not a named tuple");
    };
    if let Some(new) = class.find(S::__new__).filter(|_| class.custom_new.get()) {
        let mut all = args;
        all.pos.insert(0, Val::Class(class.clone()));
        return call(&unwrap_static(&new), all);
    }
    let given = args.pos.len();
    if given > fields.len() {
        return raise(
            T::TypeError,
            format!(
                "{}.__new__() takes {} positional arguments but {} were given",
                &*class.name,
                fields.len() + 1,
                given + 1
            ),
        );
    }
    let mut kw = args.kw;
    let mut values = args.pos.to_vec();
    let mut missing = vec![];
    for f in fields.iter().skip(given) {
        let Val::Str(name) = f else { continue };
        match kw.iter().position(|(n, _)| n.name() == *name) {
            Some(i) => values.push(kw.remove(i).1),
            None => match defaults.map.borrow().get(f)? {
                Some(d) => values.push(d.clone()),
                None => missing.push(format!("'{}'", &**name)),
            },
        }
    }
    if let Some((n, _)) = kw.first() {
        return raise(
            T::TypeError,
            format!("{}.__new__() got an unexpected keyword argument '{}'", &*class.name, &*n.name()),
        );
    }
    if !missing.is_empty() {
        let n = missing.len();
        return raise(
            T::TypeError,
            format!(
                "{}.__new__() missing {n} required positional argument{}: {}",
                &*class.name,
                if n == 1 { "" } else { "s" },
                func::listed(&missing)
            ),
        );
    }
    Ok(Val::Obj(blank(class, Val::tuple(values))))
}

/// `class C(NamedTuple)`
pub fn prepare_named(class: &Rc<Class>, ns: &mut Namespace) -> R<()> {
    if ns.annotations.is_empty() {
        return Ok(());
    }
    let mut defaults = Dict::new();
    let names: Vec<Sym> = ns.annotations.iter().map(|a| a.name).collect();
    for n in &names {
        if let Some(v) = ns.remove(*n) {
            defaults.insert(Val::Str(n.name()), v)?;
        }
    }
    class.payload.set(Some(T::Tuple));
    named_class(class, &names, &defaults)
}

pub fn namedtuple(args: Args) -> R {
    let [name, fields, defaults, ..] =
        args.bind("namedtuple", ["typename", "field_names", "defaults", "rename", "module"], 2)?;
    let names: Vec<Sym> = match &fields {
        Val::Str(s) => s.replace(',', " ").split_whitespace().map(Sym::new).collect(),
        v => to_vec(v)?.iter().map(|v| str(v).map(|s| Sym::new(&s))).collect::<R<_>>()?,
    };
    let class = Class::native(&str(&name)?, "", vec![cls(T::Tuple)]);
    let mut map = Dict::new();
    if !matches!(defaults, Val::Unbound | Val::None) {
        let all = to_vec(&defaults)?;
        for (n, v) in names[names.len() - all.len()..].iter().zip(all) {
            map.insert(Val::Str(n.name()), v)?;
        }
    }
    named_class(&class, &names, &map)?;
    Ok(Val::Class(class))
}

native_module!("collections"; namedtuple; deque = tval(T::Deque), OrderedDict = tval(T::OrderedDict), Counter = tval(T::Counter), defaultdict = tval(T::DefaultDict), abc = typing::collections_abc::module());
