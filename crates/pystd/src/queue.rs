//! `queue`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "queue";
fn __part0() -> R<()> {
    let r2_: R<()> = 'try1_: {
        __set(0, __k(0));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(0, Val::None);
            } else {
                return Err(e3_);
            }
        }
    }
    __set(1, Val::list(vec![__k(1), __k(2), __k(3), __k(4), __k(5), __k(6)]));
    let r5_: R<()> = 'try4_: {
        __set(2, __k(7));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if e6_.is(T::ImportError) {
                __set(2, {
                    let mut ns = p::Namespace::default();
                    let made = p::build_class("Empty", "Empty", __NAME, vec![__k(8)], ns)?;
                    __set(8, made.clone());
                    made
                });
            } else {
                return Err(e6_);
            }
        }
    }
    __set(3, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Full", "Full", __NAME, vec![__k(8)], ns)?;
        made
    });
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&Queue___init___7__D, Queue___init___7__v, vec![Val::Unbound, Val::Int(0i64)]),
        );
        ns.set(S::task_done, p::Func::plain(&Queue_task_done_14__D, Queue_task_done_14__v, vec![]));
        ns.set(S::join, p::Func::plain(&Queue_join_19__D, Queue_join_19__v, vec![]));
        ns.set(S::qsize, p::Func::plain(&Queue_qsize_24__D, Queue_qsize_24__v, vec![]));
        ns.set(S::empty, p::Func::plain(&Queue_empty_28__D, Queue_empty_28__v, vec![]));
        ns.set(S::full, p::Func::plain(&Queue_full_32__D, Queue_full_32__v, vec![]));
        ns.set(
            S::put,
            p::Func::plain(
                &Queue_put_38__D,
                Queue_put_38__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true), Val::None],
            ),
        );
        ns.set(
            S::get,
            p::Func::plain(&Queue_get_46__D, Queue_get_46__v, vec![Val::Unbound, Val::Bool(true), Val::None]),
        );
        ns.set(S::put_nowait, p::Func::plain(&Queue_put_nowait_52__D, Queue_put_nowait_52__v, vec![]));
        ns.set(S::get_nowait, p::Func::plain(&Queue_get_nowait_53__D, Queue_get_nowait_53__v, vec![]));
        ns.set(S::_init, p::Func::plain(&Queue__init_54__D, Queue__init_54__v, vec![]));
        ns.set(S::_qsize, p::Func::plain(&Queue__qsize_56__D, Queue__qsize_56__v, vec![]));
        ns.set(S::_put, p::Func::plain(&Queue__put_57__D, Queue__put_57__v, vec![]));
        ns.set(S::_get, p::Func::plain(&Queue__get_58__D, Queue__get_58__v, vec![]));
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(12)]))?);
        let made = p::build_class("Queue", "Queue", __NAME, vec![], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(S::_init, p::Func::plain(&PriorityQueue__init_59__D, PriorityQueue__init_59__v, vec![]));
        ns.set(S::_qsize, p::Func::plain(&PriorityQueue__qsize_61__D, PriorityQueue__qsize_61__v, vec![]));
        ns.set(S::_put, p::Func::plain(&PriorityQueue__put_62__D, PriorityQueue__put_62__v, vec![]));
        ns.set(S::_get, p::Func::plain(&PriorityQueue__get_63__D, PriorityQueue__get_63__v, vec![]));
        let made = p::build_class("PriorityQueue", "PriorityQueue", __NAME, vec![__g(4)?], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(S::_init, p::Func::plain(&LifoQueue__init_64__D, LifoQueue__init_64__v, vec![]));
        ns.set(S::_qsize, p::Func::plain(&LifoQueue__qsize_66__D, LifoQueue__qsize_66__v, vec![]));
        ns.set(S::_put, p::Func::plain(&LifoQueue__put_67__D, LifoQueue__put_67__v, vec![]));
        ns.set(S::_get, p::Func::plain(&LifoQueue__get_68__D, LifoQueue__get_68__v, vec![]));
        let made = p::build_class("LifoQueue", "LifoQueue", __NAME, vec![__g(4)?], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_PySimpleQueue___init___69__D, _PySimpleQueue___init___69__v, vec![]));
        ns.set(
            S::put,
            p::Func::plain(
                &_PySimpleQueue_put_72__D,
                _PySimpleQueue_put_72__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true), Val::None],
            ),
        );
        ns.set(
            S::get,
            p::Func::plain(
                &_PySimpleQueue_get_73__D,
                _PySimpleQueue_get_73__v,
                vec![Val::Unbound, Val::Bool(true), Val::None],
            ),
        );
        ns.set(
            S::put_nowait,
            p::Func::plain(&_PySimpleQueue_put_nowait_74__D, _PySimpleQueue_put_nowait_74__v, vec![]),
        );
        ns.set(
            S::get_nowait,
            p::Func::plain(&_PySimpleQueue_get_nowait_75__D, _PySimpleQueue_get_nowait_75__v, vec![]),
        );
        ns.set(S::empty, p::Func::plain(&_PySimpleQueue_empty_76__D, _PySimpleQueue_empty_76__v, vec![]));
        ns.set(S::qsize, p::Func::plain(&_PySimpleQueue_qsize_77__D, _PySimpleQueue_qsize_77__v, vec![]));
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(12)]))?);
        let made = p::build_class("_PySimpleQueue", "_PySimpleQueue", __NAME, vec![], ns)?;
        made
    });
    if __g(0)?.is_none() {
        __set(0, __g(7)?);
    }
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
pub fn g__SimpleQueue() -> R {
    __g(0)
}
pub fn g____all__() -> R {
    __g(1)
}
pub fn g__Empty() -> R {
    __g(2)
}
pub fn g__Full() -> R {
    __g(3)
}
pub fn g__Queue() -> R {
    __g(4)
}
pub fn g__PriorityQueue() -> R {
    __g(5)
}
pub fn g__LifoQueue() -> R {
    __g(6)
}
pub fn g___PySimpleQueue() -> R {
    __g(7)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "threading" => p::threading::module(),
        "types" => p::weak::types::module(),
        "deque" => __k(11),
        "heappush" => __k(13),
        "heappop" => __k(14),
        "time" => __k(15),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(9); static __K: p::Globals = p::Globals::new(16); }
static __CONSTS: &[fn() -> Val] = &[
    || p::stub("_queue.SimpleQueue"),
    || Val::str("Empty"),
    || Val::str("Full"),
    || Val::str("Queue"),
    || Val::str("PriorityQueue"),
    || Val::str("LifoQueue"),
    || Val::str("SimpleQueue"),
    || p::stub("_queue.Empty"),
    || p::tval(T::Exception),
    || Val::str("task_done() called too many times"),
    || Val::str("'timeout' must be a non-negative number"),
    || p::native_attr(&p::collections::module(), S::deque),
    || p::native_attr(&p::weak::types::module(), S::GenericAlias),
    || p::native_attr(&p::math::heapq::module(), S::heappush),
    || p::native_attr(&p::math::heapq::module(), S::heappop),
    || p::native_attr(&p::time::module(), S::monotonic),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "SimpleQueue",
    "__all__",
    "Empty",
    "Full",
    "Queue",
    "PriorityQueue",
    "LifoQueue",
    "_PySimpleQueue",
    "__class__.Empty",
];
pub fn Queue___init___7(mut self_: Val, mut maxsize: Val) -> R {
    let t8_ = maxsize.clone();
    p::set_attr(&self_, S::maxsize, t8_)?;
    p::call_method(&self_, S::_init, Args::from([maxsize.clone()]))?;
    let t9_ = p::threading::Lock_(Args::default())?;
    p::set_attr(&self_, S::mutex, t9_)?;
    let t10_ = p::threading::Condition(Args::from([p::attr(&self_, S::mutex)?]))?;
    p::set_attr(&self_, S::not_empty, t10_)?;
    let t11_ = p::threading::Condition(Args::from([p::attr(&self_, S::mutex)?]))?;
    p::set_attr(&self_, S::not_full, t11_)?;
    let t12_ = p::threading::Condition(Args::from([p::attr(&self_, S::mutex)?]))?;
    p::set_attr(&self_, S::all_tasks_done, t12_)?;
    let t13_ = Val::Int(0i64);
    p::set_attr(&self_, S::unfinished_tasks, t13_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue___init___7__v(a: &mut [Val]) -> R {
    Queue___init___7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Queue___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Queue.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::maxsize, p::Kind::Normal)],
};
pub fn Queue_task_done_14(mut self_: Val) -> R {
    let mut unfinished = Val::Unbound;
    let cm15_ = p::attr(&self_, S::all_tasks_done)?;
    p::enter(&cm15_)?;
    let f17_ = 'fin16_: {
        unfinished = p::f!('fin16_, p::sub(&p::f!('fin16_, p::attr(&self_, S::unfinished_tasks)), 1i64));
        if p::f!('fin16_, p::le(&unfinished, 0i64)) {
            if p::f!('fin16_, p::lt(&unfinished, 0i64)) {
                {
                    let e = p::raised(p::f!('fin16_, p::construct(T::ValueError, Args::from([__k(9)]))));
                    break 'fin16_ p::Flow::Raise(e);
                }
            }
            p::f!('fin16_, p::call_method(&p::f!('fin16_, p::attr(&self_, S::all_tasks_done)), S::notify_all, Args::default()));
        }
        let t18_ = unfinished.clone();
        p::f!('fin16_, p::set_attr(&self_, S::unfinished_tasks, t18_));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm15_, f17_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_task_done_14__v(a: &mut [Val]) -> R {
    Queue_task_done_14(std::mem::take(&mut a[0]))
}
static Queue_task_done_14__D: p::FnDef =
    p::FnDef { name: "task_done", qualname: "Queue.task_done", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue_join_19(mut self_: Val) -> R {
    let cm20_ = p::attr(&self_, S::all_tasks_done)?;
    p::enter(&cm20_)?;
    let f22_ = 'fin21_: {
        'l23_: while p::f!('fin21_, p::truthy(&p::f!('fin21_, p::attr(&self_, S::unfinished_tasks)))) {
            p::f!('fin21_, p::call_method(&p::f!('fin21_, p::attr(&self_, S::all_tasks_done)), S::wait, Args::default()));
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm20_, f22_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_join_19__v(a: &mut [Val]) -> R {
    Queue_join_19(std::mem::take(&mut a[0]))
}
static Queue_join_19__D: p::FnDef =
    p::FnDef { name: "join", qualname: "Queue.join", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue_qsize_24(mut self_: Val) -> R {
    let cm25_ = p::attr(&self_, S::mutex)?;
    p::enter(&cm25_)?;
    let f27_ = 'fin26_: {
        break 'fin26_ p::Flow::Return(p::f!('fin26_, p::call_method(&self_, S::_qsize, Args::default())));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm25_, f27_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_qsize_24__v(a: &mut [Val]) -> R {
    Queue_qsize_24(std::mem::take(&mut a[0]))
}
static Queue_qsize_24__D: p::FnDef =
    p::FnDef { name: "qsize", qualname: "Queue.qsize", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue_empty_28(mut self_: Val) -> R {
    let cm29_ = p::attr(&self_, S::mutex)?;
    p::enter(&cm29_)?;
    let f31_ = 'fin30_: {
        break 'fin30_ p::Flow::Return(Val::Bool(
            !p::f!('fin30_, p::truthy(&p::f!('fin30_, p::call_method(&self_, S::_qsize, Args::default())))),
        ));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm29_, f31_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_empty_28__v(a: &mut [Val]) -> R {
    Queue_empty_28(std::mem::take(&mut a[0]))
}
static Queue_empty_28__D: p::FnDef =
    p::FnDef { name: "empty", qualname: "Queue.empty", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue_full_32(mut self_: Val) -> R {
    let cm33_ = p::attr(&self_, S::mutex)?;
    p::enter(&cm33_)?;
    let f35_ = 'fin34_: {
        break 'fin34_ p::Flow::Return(Val::Bool(
            ({
                let t36_ = 0i64;
                let t37_ = p::f!('fin34_, p::attr(&self_, S::maxsize));
                if !p::f!('fin34_, p::lt(t36_, &t37_)) {
                    false
                } else {
                    p::f!('fin34_, p::le(&t37_, &p::f!('fin34_, p::call_method(&self_, S::_qsize, Args::default()))))
                }
            }),
        ));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm33_, f35_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_full_32__v(a: &mut [Val]) -> R {
    Queue_full_32(std::mem::take(&mut a[0]))
}
static Queue_full_32__D: p::FnDef =
    p::FnDef { name: "full", qualname: "Queue.full", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue_put_38(mut self_: Val, mut item: Val, mut block: Val, mut timeout: Val) -> R {
    let mut endtime = Val::Unbound;
    let mut remaining = Val::Unbound;
    let cm39_ = p::attr(&self_, S::not_full)?;
    p::enter(&cm39_)?;
    let f41_ = 'fin40_: {
        if p::f!('fin40_, p::gt(&p::f!('fin40_, p::attr(&self_, S::maxsize)), 0i64)) {
            if !p::f!('fin40_, p::truthy(&block)) {
                if p::f!('fin40_, p::ge(&p::f!('fin40_, p::call_method(&self_, S::_qsize, Args::default())), &p::f!('fin40_, p::attr(&self_, S::maxsize))))
                {
                    {
                        let e = p::raised(p::f!('fin40_, __g(3)));
                        break 'fin40_ p::Flow::Raise(e);
                    }
                }
            } else {
                if timeout.is_none() {
                    'l42_: while p::f!('fin40_, p::ge(&p::f!('fin40_, p::call_method(&self_, S::_qsize, Args::default())), &p::f!('fin40_, p::attr(&self_, S::maxsize))))
                    {
                        p::f!('fin40_, p::call_method(&p::f!('fin40_, p::attr(&self_, S::not_full)), S::wait, Args::default()));
                    }
                } else {
                    if p::f!('fin40_, p::lt(&timeout, 0i64)) {
                        {
                            let e = p::raised(p::f!('fin40_, p::construct(T::ValueError, Args::from([__k(10)]))));
                            break 'fin40_ p::Flow::Raise(e);
                        }
                    } else {
                        endtime =
                            p::f!('fin40_, p::add(&p::f!('fin40_, p::time::monotonic(Args::default())), &timeout));
                        'l43_: while p::f!('fin40_, p::ge(&p::f!('fin40_, p::call_method(&self_, S::_qsize, Args::default())), &p::f!('fin40_, p::attr(&self_, S::maxsize))))
                        {
                            remaining =
                                p::f!('fin40_, p::sub(&endtime, &p::f!('fin40_, p::time::monotonic(Args::default()))));
                            if p::f!('fin40_, p::le(&remaining, 0.0f64)) {
                                {
                                    let e = p::raised(p::f!('fin40_, __g(3)));
                                    break 'fin40_ p::Flow::Raise(e);
                                }
                            }
                            p::f!('fin40_, p::call_method(&p::f!('fin40_, p::attr(&self_, S::not_full)), S::wait, Args::from([remaining.clone()])));
                        }
                    }
                }
            }
        }
        p::f!('fin40_, p::call_method(&self_, S::_put, Args::from([item.clone()])));
        let t44_ = self_.clone();
        let t45_ = p::f!('fin40_, p::attr(&t44_, S::unfinished_tasks));
        let t45_ = p::f!('fin40_, p::inplace(p::Op::Add, &t45_, 1i64));
        p::f!('fin40_, p::set_attr(&t44_, S::unfinished_tasks, t45_));
        p::f!('fin40_, p::call_method(&p::f!('fin40_, p::attr(&self_, S::not_empty)), S::notify, Args::default()));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm39_, f41_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_put_38__v(a: &mut [Val]) -> R {
    Queue_put_38(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Queue_put_38__D: p::FnDef = p::FnDef {
    name: "put",
    qualname: "Queue.put",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::item, p::Kind::Normal),
        (S::block, p::Kind::Normal),
        (S::timeout, p::Kind::Normal),
    ],
};
pub fn Queue_get_46(mut self_: Val, mut block: Val, mut timeout: Val) -> R {
    let mut endtime = Val::Unbound;
    let mut remaining = Val::Unbound;
    let mut item = Val::Unbound;
    let cm47_ = p::attr(&self_, S::not_empty)?;
    p::enter(&cm47_)?;
    let f49_ = 'fin48_: {
        if !p::f!('fin48_, p::truthy(&block)) {
            if !p::f!('fin48_, p::truthy(&p::f!('fin48_, p::call_method(&self_, S::_qsize, Args::default())))) {
                {
                    let e = p::raised(p::f!('fin48_, __g(2)));
                    break 'fin48_ p::Flow::Raise(e);
                }
            }
        } else {
            if timeout.is_none() {
                'l50_: while !p::f!('fin48_, p::truthy(&p::f!('fin48_, p::call_method(&self_, S::_qsize, Args::default()))))
                {
                    p::f!('fin48_, p::call_method(&p::f!('fin48_, p::attr(&self_, S::not_empty)), S::wait, Args::default()));
                }
            } else {
                if p::f!('fin48_, p::lt(&timeout, 0i64)) {
                    {
                        let e = p::raised(p::f!('fin48_, p::construct(T::ValueError, Args::from([__k(10)]))));
                        break 'fin48_ p::Flow::Raise(e);
                    }
                } else {
                    endtime = p::f!('fin48_, p::add(&p::f!('fin48_, p::time::monotonic(Args::default())), &timeout));
                    'l51_: while !p::f!('fin48_, p::truthy(&p::f!('fin48_, p::call_method(&self_, S::_qsize, Args::default()))))
                    {
                        remaining =
                            p::f!('fin48_, p::sub(&endtime, &p::f!('fin48_, p::time::monotonic(Args::default()))));
                        if p::f!('fin48_, p::le(&remaining, 0.0f64)) {
                            {
                                let e = p::raised(p::f!('fin48_, __g(2)));
                                break 'fin48_ p::Flow::Raise(e);
                            }
                        }
                        p::f!('fin48_, p::call_method(&p::f!('fin48_, p::attr(&self_, S::not_empty)), S::wait, Args::from([remaining.clone()])));
                    }
                }
            }
        }
        item = p::f!('fin48_, p::call_method(&self_, S::_get, Args::default()));
        p::f!('fin48_, p::call_method(&p::f!('fin48_, p::attr(&self_, S::not_full)), S::notify, Args::default()));
        break 'fin48_ p::Flow::Return(item.clone());
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm47_, f49_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_get_46__v(a: &mut [Val]) -> R {
    Queue_get_46(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Queue_get_46__D: p::FnDef = p::FnDef {
    name: "get",
    qualname: "Queue.get",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::block, p::Kind::Normal), (S::timeout, p::Kind::Normal)],
};
pub fn Queue_put_nowait_52(mut self_: Val, mut item: Val) -> R {
    return Ok(p::call_method(&self_, S::put, Args::from([item.clone()]).with(S::block, Val::Bool(false)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_put_nowait_52__v(a: &mut [Val]) -> R {
    Queue_put_nowait_52(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Queue_put_nowait_52__D: p::FnDef = p::FnDef {
    name: "put_nowait",
    qualname: "Queue.put_nowait",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::item, p::Kind::Normal)],
};
pub fn Queue_get_nowait_53(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::get, Args::default().with(S::block, Val::Bool(false)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue_get_nowait_53__v(a: &mut [Val]) -> R {
    Queue_get_nowait_53(std::mem::take(&mut a[0]))
}
static Queue_get_nowait_53__D: p::FnDef = p::FnDef {
    name: "get_nowait",
    qualname: "Queue.get_nowait",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Queue__init_54(mut self_: Val, mut maxsize: Val) -> R {
    let t55_ = p::call(&__k(11), Args::default())?;
    p::set_attr(&self_, S::queue, t55_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue__init_54__v(a: &mut [Val]) -> R {
    Queue__init_54(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Queue__init_54__D: p::FnDef = p::FnDef {
    name: "_init",
    qualname: "Queue._init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::maxsize, p::Kind::Normal)],
};
pub fn Queue__qsize_56(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::queue)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue__qsize_56__v(a: &mut [Val]) -> R {
    Queue__qsize_56(std::mem::take(&mut a[0]))
}
static Queue__qsize_56__D: p::FnDef =
    p::FnDef { name: "_qsize", qualname: "Queue._qsize", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Queue__put_57(mut self_: Val, mut item: Val) -> R {
    p::call_method(&p::attr(&self_, S::queue)?, S::append, Args::from([item.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue__put_57__v(a: &mut [Val]) -> R {
    Queue__put_57(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Queue__put_57__D: p::FnDef = p::FnDef {
    name: "_put",
    qualname: "Queue._put",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::item, p::Kind::Normal)],
};
pub fn Queue__get_58(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::queue)?, S::popleft, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Queue__get_58__v(a: &mut [Val]) -> R {
    Queue__get_58(std::mem::take(&mut a[0]))
}
static Queue__get_58__D: p::FnDef =
    p::FnDef { name: "_get", qualname: "Queue._get", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PriorityQueue__init_59(mut self_: Val, mut maxsize: Val) -> R {
    let t60_ = Val::list(vec![]);
    p::set_attr(&self_, S::queue, t60_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PriorityQueue__init_59__v(a: &mut [Val]) -> R {
    PriorityQueue__init_59(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PriorityQueue__init_59__D: p::FnDef = p::FnDef {
    name: "_init",
    qualname: "PriorityQueue._init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::maxsize, p::Kind::Normal)],
};
pub fn PriorityQueue__qsize_61(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::queue)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PriorityQueue__qsize_61__v(a: &mut [Val]) -> R {
    PriorityQueue__qsize_61(std::mem::take(&mut a[0]))
}
static PriorityQueue__qsize_61__D: p::FnDef = p::FnDef {
    name: "_qsize",
    qualname: "PriorityQueue._qsize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PriorityQueue__put_62(mut self_: Val, mut item: Val) -> R {
    p::math::heapq::heappush(Args::from([p::attr(&self_, S::queue)?, item.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PriorityQueue__put_62__v(a: &mut [Val]) -> R {
    PriorityQueue__put_62(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PriorityQueue__put_62__D: p::FnDef = p::FnDef {
    name: "_put",
    qualname: "PriorityQueue._put",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::item, p::Kind::Normal)],
};
pub fn PriorityQueue__get_63(mut self_: Val) -> R {
    return Ok(p::math::heapq::heappop(Args::from([p::attr(&self_, S::queue)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PriorityQueue__get_63__v(a: &mut [Val]) -> R {
    PriorityQueue__get_63(std::mem::take(&mut a[0]))
}
static PriorityQueue__get_63__D: p::FnDef =
    p::FnDef { name: "_get", qualname: "PriorityQueue._get", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn LifoQueue__init_64(mut self_: Val, mut maxsize: Val) -> R {
    let t65_ = Val::list(vec![]);
    p::set_attr(&self_, S::queue, t65_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LifoQueue__init_64__v(a: &mut [Val]) -> R {
    LifoQueue__init_64(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static LifoQueue__init_64__D: p::FnDef = p::FnDef {
    name: "_init",
    qualname: "LifoQueue._init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::maxsize, p::Kind::Normal)],
};
pub fn LifoQueue__qsize_66(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::queue)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LifoQueue__qsize_66__v(a: &mut [Val]) -> R {
    LifoQueue__qsize_66(std::mem::take(&mut a[0]))
}
static LifoQueue__qsize_66__D: p::FnDef =
    p::FnDef { name: "_qsize", qualname: "LifoQueue._qsize", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn LifoQueue__put_67(mut self_: Val, mut item: Val) -> R {
    p::call_method(&p::attr(&self_, S::queue)?, S::append, Args::from([item.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LifoQueue__put_67__v(a: &mut [Val]) -> R {
    LifoQueue__put_67(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static LifoQueue__put_67__D: p::FnDef = p::FnDef {
    name: "_put",
    qualname: "LifoQueue._put",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::item, p::Kind::Normal)],
};
pub fn LifoQueue__get_68(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::queue)?, S::pop, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LifoQueue__get_68__v(a: &mut [Val]) -> R {
    LifoQueue__get_68(std::mem::take(&mut a[0]))
}
static LifoQueue__get_68__D: p::FnDef =
    p::FnDef { name: "_get", qualname: "LifoQueue._get", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _PySimpleQueue___init___69(mut self_: Val) -> R {
    let t70_ = p::call(&__k(11), Args::default())?;
    p::set_attr(&self_, S::_queue, t70_)?;
    let t71_ = p::threading::Semaphore(Args::from([Val::Int(0i64)]))?;
    p::set_attr(&self_, S::_count, t71_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue___init___69__v(a: &mut [Val]) -> R {
    _PySimpleQueue___init___69(std::mem::take(&mut a[0]))
}
static _PySimpleQueue___init___69__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_PySimpleQueue.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _PySimpleQueue_put_72(mut self_: Val, mut item: Val, mut block: Val, mut timeout: Val) -> R {
    p::call_method(&p::attr(&self_, S::_queue)?, S::append, Args::from([item.clone()]))?;
    p::call_method(&p::attr(&self_, S::_count)?, S::release, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_put_72__v(a: &mut [Val]) -> R {
    _PySimpleQueue_put_72(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _PySimpleQueue_put_72__D: p::FnDef = p::FnDef {
    name: "put",
    qualname: "_PySimpleQueue.put",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::item, p::Kind::Normal),
        (S::block, p::Kind::Normal),
        (S::timeout, p::Kind::Normal),
    ],
};
pub fn _PySimpleQueue_get_73(mut self_: Val, mut block: Val, mut timeout: Val) -> R {
    if (!timeout.is_none() && p::lt(&timeout, 0i64)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(10)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&p::call_method(
        &p::attr(&self_, S::_count)?,
        S::acquire,
        Args::from([block.clone(), timeout.clone()]),
    )?)? {
        {
            let e = p::raised(__g(2)?);
            return Err(e);
        }
    }
    return Ok(p::call_method(&p::attr(&self_, S::_queue)?, S::popleft, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_get_73__v(a: &mut [Val]) -> R {
    _PySimpleQueue_get_73(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _PySimpleQueue_get_73__D: p::FnDef = p::FnDef {
    name: "get",
    qualname: "_PySimpleQueue.get",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::block, p::Kind::Normal), (S::timeout, p::Kind::Normal)],
};
pub fn _PySimpleQueue_put_nowait_74(mut self_: Val, mut item: Val) -> R {
    return Ok(p::call_method(&self_, S::put, Args::from([item.clone()]).with(S::block, Val::Bool(false)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_put_nowait_74__v(a: &mut [Val]) -> R {
    _PySimpleQueue_put_nowait_74(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PySimpleQueue_put_nowait_74__D: p::FnDef = p::FnDef {
    name: "put_nowait",
    qualname: "_PySimpleQueue.put_nowait",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::item, p::Kind::Normal)],
};
pub fn _PySimpleQueue_get_nowait_75(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::get, Args::default().with(S::block, Val::Bool(false)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_get_nowait_75__v(a: &mut [Val]) -> R {
    _PySimpleQueue_get_nowait_75(std::mem::take(&mut a[0]))
}
static _PySimpleQueue_get_nowait_75__D: p::FnDef = p::FnDef {
    name: "get_nowait",
    qualname: "_PySimpleQueue.get_nowait",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _PySimpleQueue_empty_76(mut self_: Val) -> R {
    return Ok(p::eq_v(p::len(&p::attr(&self_, S::_queue)?)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_empty_76__v(a: &mut [Val]) -> R {
    _PySimpleQueue_empty_76(std::mem::take(&mut a[0]))
}
static _PySimpleQueue_empty_76__D: p::FnDef = p::FnDef {
    name: "empty",
    qualname: "_PySimpleQueue.empty",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _PySimpleQueue_qsize_77(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::_queue)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PySimpleQueue_qsize_77__v(a: &mut [Val]) -> R {
    _PySimpleQueue_qsize_77(std::mem::take(&mut a[0]))
}
static _PySimpleQueue_qsize_77__D: p::FnDef = p::FnDef {
    name: "qsize",
    qualname: "_PySimpleQueue.qsize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
