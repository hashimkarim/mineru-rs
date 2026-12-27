//! `textwrap`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "textwrap";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5)]));
    __set(1, __k(6));
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::unicode_whitespace_trans,
            p::call_method(
                &__k(7),
                S::fromkeys,
                Args::from([p::call(&__k(8), Args::from([__k(9), __g(1)?]))?, p::builtins::ord(&__k(10))?]),
            )?,
        );
        ns.set(S::word_punct, __k(11));
        ns.set(S::letter, __k(12));
        ns.set(S::whitespace, p::modulo(&__k(13), &p::re::escape(Args::from([__g(1)?]))?)?);
        ns.set(
            S::nowhitespace,
            p::add(&__k(14), &p::slice(&p::bound_in(&ns, S::whitespace)?, &Val::Int(1i64), &Val::None, &Val::None)?)?,
        );
        ns.set(
            S::wordsep_re,
            p::re::compile(Args::from([
                p::modulo(&__k(19), &{
                    let mut d1_ = p::Dict::with_capacity(4);
                    d1_.insert(__k(15), p::bound_in(&ns, S::word_punct)?)?;
                    d1_.insert(__k(16), p::bound_in(&ns, S::letter)?)?;
                    d1_.insert(__k(17), p::bound_in(&ns, S::whitespace)?)?;
                    d1_.insert(__k(18), p::bound_in(&ns, S::nowhitespace)?)?;
                    Val::dict(d1_)
                })?,
                __k(20),
            ]))?,
        );
        ns.remove(S::word_punct);
        ns.remove(S::letter);
        ns.remove(S::nowhitespace);
        ns.set(
            S::wordsep_simple_re,
            p::re::compile(Args::from([p::modulo(&__k(21), &p::bound_in(&ns, S::whitespace)?)?]))?,
        );
        ns.remove(S::whitespace);
        ns.set(S::sentence_end_re, p::re::compile(Args::from([__k(22)]))?);
        ns.set(
            S::__init__,
            p::Func::plain(
                &TextWrapper___init___2__D,
                TextWrapper___init___2__v,
                vec![
                    Val::Unbound,
                    Val::Int(70i64),
                    __k(23),
                    __k(23),
                    Val::Bool(true),
                    Val::Bool(true),
                    Val::Bool(false),
                    Val::Bool(true),
                    Val::Bool(true),
                    Val::Bool(true),
                    Val::Int(8i64),
                    Val::None,
                    __k(24),
                ],
            ),
        );
        ns.set(
            S::_munge_whitespace,
            p::Func::plain(&TextWrapper__munge_whitespace_15__D, TextWrapper__munge_whitespace_15__v, vec![]),
        );
        ns.set(S::_split, p::Func::plain(&TextWrapper__split_16__D, TextWrapper__split_16__v, vec![]));
        ns.set(
            S::_fix_sentence_endings,
            p::Func::plain(&TextWrapper__fix_sentence_endings_20__D, TextWrapper__fix_sentence_endings_20__v, vec![]),
        );
        ns.set(
            S::_handle_long_word,
            p::Func::plain(&TextWrapper__handle_long_word_23__D, TextWrapper__handle_long_word_23__v, vec![]),
        );
        ns.set(
            S::_wrap_chunks,
            p::Func::plain(&TextWrapper__wrap_chunks_29__D, TextWrapper__wrap_chunks_29__v, vec![]),
        );
        ns.set(
            S::_split_chunks,
            p::Func::plain(&TextWrapper__split_chunks_35__D, TextWrapper__split_chunks_35__v, vec![]),
        );
        ns.set(S::wrap, p::Func::plain(&TextWrapper_wrap_36__D, TextWrapper_wrap_36__v, vec![]));
        ns.set(S::fill, p::Func::plain(&TextWrapper_fill_37__D, TextWrapper_fill_37__v, vec![]));
        let made = p::build_class("TextWrapper", "TextWrapper", __NAME, vec![], ns)?;
        made
    });
    __set(3, p::re::compile(Args::from([__k(30), __k(31)]))?);
    __set(4, p::re::compile(Args::from([__k(32), __k(31)]))?);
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
pub fn g____all__() -> R {
    __g(0)
}
pub fn g___whitespace() -> R {
    __g(1)
}
pub fn g__TextWrapper() -> R {
    __g(2)
}
pub fn g___whitespace_only_re() -> R {
    __g(3)
}
pub fn g___leading_whitespace_re() -> R {
    __g(4)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "wrap" => wrap__f(),
        "fill" => fill__f(),
        "shorten" => shorten__f(),
        "dedent" => dedent__f(),
        "indent" => indent__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(10); static __K: p::Globals = p::Globals::new(37); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("TextWrapper"),
    || Val::str("wrap"),
    || Val::str("fill"),
    || Val::str("dedent"),
    || Val::str("indent"),
    || Val::str("shorten"),
    || Val::str("\t\n\u{b}\u{c}\r "),
    || p::tval(T::Dict),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::builtins::function(S::ord).unwrap_or_default(),
    || Val::str(" "),
    || Val::str("[\\w!\"\\'&.,?]"),
    || Val::str("[^\\d\\W]"),
    || Val::str("[%s]"),
    || Val::str("[^"),
    || Val::str("wp"),
    || Val::str("lt"),
    || Val::str("ws"),
    || Val::str("nws"),
    || {
        Val::str(
            "\n        ( # any whitespace\n          %(ws)s+\n        | # em-dash between words\n          (?<=%(wp)s) -{2,} (?=\\w)\n        | # word, possibly hyphenated\n          %(nws)s+? (?:\n            # hyphenated word\n              -(?: (?<=%(lt)s{2}-) | (?<=%(lt)s-%(lt)s-))\n              (?= %(lt)s -? %(lt)s)\n            | # end of word\n              (?=%(ws)s|\\Z)\n            | # em-dash\n              (?<=%(wp)s) (?=-{2,}\\w)\n            )\n        )",
        )
    },
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || Val::str("(%s+)"),
    || Val::str("[a-z][\\.\\!\\?][\\\"\\']?\\Z"),
    || Val::str(""),
    || Val::str(" [...]"),
    || Val::str("  "),
    || Val::str("-"),
    || Val::str("invalid width %r (must be > 0)"),
    || Val::str("placeholder too large for max width"),
    || p::builtins::function(S::len).unwrap_or_default(),
    || Val::str("^[ \t]+$"),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || Val::str("(^[ \t]*)(?:[^ \t\n])"),
    || p::builtins::function(S::zip).unwrap_or_default(),
    || Val::str("\n"),
    || Val::str("line = %r, margin = %r"),
    || Val::str("(?m)^"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "_whitespace",
    "TextWrapper",
    "_whitespace_only_re",
    "_leading_whitespace_re",
    "wrap",
    "fill",
    "shorten",
    "dedent",
    "indent",
];
pub fn TextWrapper___init___2(
    mut self_: Val,
    mut width: Val,
    mut initial_indent: Val,
    mut subsequent_indent: Val,
    mut expand_tabs: Val,
    mut replace_whitespace: Val,
    mut fix_sentence_endings: Val,
    mut break_long_words: Val,
    mut drop_whitespace: Val,
    mut break_on_hyphens: Val,
    mut tabsize: Val,
    mut max_lines: Val,
    mut placeholder: Val,
) -> R {
    let t3_ = width.clone();
    p::set_attr(&self_, S::width, t3_)?;
    let t4_ = initial_indent.clone();
    p::set_attr(&self_, S::initial_indent, t4_)?;
    let t5_ = subsequent_indent.clone();
    p::set_attr(&self_, S::subsequent_indent, t5_)?;
    let t6_ = expand_tabs.clone();
    p::set_attr(&self_, S::expand_tabs, t6_)?;
    let t7_ = replace_whitespace.clone();
    p::set_attr(&self_, S::replace_whitespace, t7_)?;
    let t8_ = fix_sentence_endings.clone();
    p::set_attr(&self_, S::fix_sentence_endings, t8_)?;
    let t9_ = break_long_words.clone();
    p::set_attr(&self_, S::break_long_words, t9_)?;
    let t10_ = drop_whitespace.clone();
    p::set_attr(&self_, S::drop_whitespace, t10_)?;
    let t11_ = break_on_hyphens.clone();
    p::set_attr(&self_, S::break_on_hyphens, t11_)?;
    let t12_ = tabsize.clone();
    p::set_attr(&self_, S::tabsize, t12_)?;
    let t13_ = max_lines.clone();
    p::set_attr(&self_, S::max_lines, t13_)?;
    let t14_ = placeholder.clone();
    p::set_attr(&self_, S::placeholder, t14_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper___init___2__v(a: &mut [Val]) -> R {
    TextWrapper___init___2(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
        std::mem::take(&mut a[9]),
        std::mem::take(&mut a[10]),
        std::mem::take(&mut a[11]),
        std::mem::take(&mut a[12]),
    )
}
static TextWrapper___init___2__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "TextWrapper.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::width, p::Kind::Normal),
        (S::initial_indent, p::Kind::Normal),
        (S::subsequent_indent, p::Kind::Normal),
        (S::expand_tabs, p::Kind::Normal),
        (S::replace_whitespace, p::Kind::Normal),
        (S::fix_sentence_endings, p::Kind::Normal),
        (S::break_long_words, p::Kind::Normal),
        (S::drop_whitespace, p::Kind::Normal),
        (S::break_on_hyphens, p::Kind::Normal),
        (S::tabsize, p::Kind::Normal),
        (S::max_lines, p::Kind::KeywordOnly),
        (S::placeholder, p::Kind::KeywordOnly),
    ],
};
pub fn TextWrapper__munge_whitespace_15(mut self_: Val, mut text: Val) -> R {
    if p::truthy(&p::attr(&self_, S::expand_tabs)?)? {
        text = p::call_method(&text, S::expandtabs, Args::from([p::attr(&self_, S::tabsize)?]))?;
    }
    if p::truthy(&p::attr(&self_, S::replace_whitespace)?)? {
        text = p::call_method(&text, S::translate, Args::from([p::attr(&self_, S::unicode_whitespace_trans)?]))?;
    }
    return Ok(text.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__munge_whitespace_15__v(a: &mut [Val]) -> R {
    TextWrapper__munge_whitespace_15(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper__munge_whitespace_15__D: p::FnDef = p::FnDef {
    name: "_munge_whitespace",
    qualname: "TextWrapper._munge_whitespace",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TextWrapper__split_16(mut self_: Val, mut text: Val) -> R {
    let mut chunks = Val::Unbound;
    if p::same(&p::attr(&self_, S::break_on_hyphens)?, &Val::Bool(true)) {
        chunks = p::call_method(&p::attr(&self_, S::wordsep_re)?, S::split, Args::from([text.clone()]))?;
    } else {
        chunks = p::call_method(&p::attr(&self_, S::wordsep_simple_re)?, S::split, Args::from([text.clone()]))?;
    }
    chunks = {
        let mut v17_: Vec<Val> = vec![];
        let mut it18_ = p::iter(&chunks)?;
        while let Some(t19_) = it18_.next()? {
            let mut c = Val::Unbound;
            c = t19_;
            if !p::truthy(&c)? {
                continue;
            }
            v17_.push(c.clone());
        }
        Val::list(v17_)
    };
    return Ok(chunks.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__split_16__v(a: &mut [Val]) -> R {
    TextWrapper__split_16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper__split_16__D: p::FnDef = p::FnDef {
    name: "_split",
    qualname: "TextWrapper._split",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TextWrapper__fix_sentence_endings_20(mut self_: Val, mut chunks: Val) -> R {
    let mut i = Val::Unbound;
    let mut patsearch = Val::Unbound;
    i = Val::Int(0i64);
    patsearch = p::attr(&p::attr(&self_, S::sentence_end_re)?, S::search)?;
    'l21_: while p::lt(&i, &p::sub(p::len(&chunks)?, 1i64)?)? {
        if (p::eq_str(&p::getitem(&chunks, &p::add(&i, 1i64)?)?, " ")?
            && p::truthy(&p::call(&patsearch, Args::from([p::getitem(&chunks, &i)?]))?)?)
        {
            let t22_ = __k(25);
            p::setitem(&chunks, &p::add(&i, 1i64)?, t22_)?;
            p::augment(p::Op::Add, Val::Int(2i64), &mut i)?;
        } else {
            p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__fix_sentence_endings_20__v(a: &mut [Val]) -> R {
    TextWrapper__fix_sentence_endings_20(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper__fix_sentence_endings_20__D: p::FnDef = p::FnDef {
    name: "_fix_sentence_endings",
    qualname: "TextWrapper._fix_sentence_endings",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::chunks, p::Kind::Normal)],
};
pub fn TextWrapper__handle_long_word_23(
    mut self_: Val,
    mut reversed_chunks: Val,
    mut cur_line: Val,
    mut cur_len: Val,
    mut width: Val,
) -> R {
    let mut space_left = Val::Unbound;
    let mut end = Val::Unbound;
    let mut chunk = Val::Unbound;
    let mut hyphen = Val::Unbound;
    if p::lt(&width, 1i64)? {
        space_left = Val::Int(1i64);
    } else {
        space_left = p::sub(&width, &cur_len)?;
    }
    if p::truthy(&p::attr(&self_, S::break_long_words)?)? {
        end = space_left.clone();
        chunk = p::at(&reversed_chunks, (-1i64))?;
        if (p::truthy(&p::attr(&self_, S::break_on_hyphens)?)? && p::gt(p::len(&chunk)?, &space_left)?) {
            hyphen = p::call_method(&chunk, S::rfind, Args::from([__k(26), Val::Int(0i64), space_left.clone()]))?;
            if (p::gt(&hyphen, 0i64)?
                && 'any25_: {
                    let mut it26_ = p::iter(&p::slice(&chunk, &Val::None, &hyphen, &Val::None)?)?;
                    while let Some(t27_) = it26_.next()? {
                        let mut c = Val::Unbound;
                        c = t27_;
                        if !p::eq_str(&c, "-")? {
                            break 'any25_ true;
                        }
                    }
                    false
                })
            {
                end = p::add(&hyphen, 1i64)?;
            }
        }
        p::call_method(&cur_line, S::append, Args::from([p::slice(&chunk, &Val::None, &end, &Val::None)?]))?;
        let t28_ = p::slice(&chunk, &end, &Val::None, &Val::None)?;
        p::setitem(&reversed_chunks, &Val::Int((-1i64)), t28_)?;
    } else {
        if !p::truthy(&cur_line)? {
            p::call_method(
                &cur_line,
                S::append,
                Args::from([p::call_method(&reversed_chunks, S::pop, Args::default())?]),
            )?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__handle_long_word_23__v(a: &mut [Val]) -> R {
    TextWrapper__handle_long_word_23(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static TextWrapper__handle_long_word_23__D: p::FnDef = p::FnDef {
    name: "_handle_long_word",
    qualname: "TextWrapper._handle_long_word",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::reversed_chunks, p::Kind::Normal),
        (S::cur_line, p::Kind::Normal),
        (S::cur_len, p::Kind::Normal),
        (S::width, p::Kind::Normal),
    ],
};
pub fn TextWrapper__wrap_chunks_29(mut self_: Val, mut chunks: Val) -> R {
    let mut lines = Val::Unbound;
    let mut indent = Val::Unbound;
    let mut cur_line = Val::Unbound;
    let mut cur_len = Val::Unbound;
    let mut width = Val::Unbound;
    let mut l = Val::Unbound;
    let mut prev_line = Val::Unbound;
    lines = Val::list(vec![]);
    if p::le(&p::attr(&self_, S::width)?, 0i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(27), &p::attr(&self_, S::width)?)?]),
            )?);
            return Err(e);
        }
    }
    if !p::attr(&self_, S::max_lines)?.is_none() {
        if p::gt(&p::attr(&self_, S::max_lines)?, 1i64)? {
            indent = p::attr(&self_, S::subsequent_indent)?;
        } else {
            indent = p::attr(&self_, S::initial_indent)?;
        }
        if p::gt(
            &p::add(
                p::len(&indent)?,
                p::len(&p::call_method(&p::attr(&self_, S::placeholder)?, S::lstrip, Args::default())?)?,
            )?,
            &p::attr(&self_, S::width)?,
        )? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(28)]))?);
                return Err(e);
            }
        }
    }
    p::call_method(&chunks, S::reverse, Args::default())?;
    'l30_: while p::truthy(&chunks)? {
        cur_line = Val::list(vec![]);
        cur_len = Val::Int(0i64);
        if p::truthy(&lines)? {
            indent = p::attr(&self_, S::subsequent_indent)?;
        } else {
            indent = p::attr(&self_, S::initial_indent)?;
        }
        width = p::sub(&p::attr(&self_, S::width)?, p::len(&indent)?)?;
        if (p::truthy(&p::attr(&self_, S::drop_whitespace)?)?
            && p::eq_str(&p::call_method(&p::at(&chunks, (-1i64))?, S::strip, Args::default())?, "")?
            && p::truthy(&lines)?)
        {
            p::delitem(&chunks, &Val::Int((-1i64)))?;
        }
        'l31_: while p::truthy(&chunks)? {
            l = Val::Int(p::len(&p::at(&chunks, (-1i64))?)?);
            if p::le(&p::add(&cur_len, &l)?, &width)? {
                p::call_method(&cur_line, S::append, Args::from([p::call_method(&chunks, S::pop, Args::default())?]))?;
                p::augment(p::Op::Add, l.clone(), &mut cur_len)?;
            } else {
                break 'l31_;
            }
        }
        if (p::truthy(&chunks)? && p::gt(p::len(&p::at(&chunks, (-1i64))?)?, &width)?) {
            p::call_method(
                &self_,
                S::_handle_long_word,
                Args::from([chunks.clone(), cur_line.clone(), cur_len.clone(), width.clone()]),
            )?;
            cur_len =
                p::builtins::sum(p::iter(&p::call(&__k(8), Args::from([__k(29), cur_line.clone()]))?)?, Val::Int(0))?;
        }
        if (p::truthy(&p::attr(&self_, S::drop_whitespace)?)?
            && p::truthy(&cur_line)?
            && p::eq_str(&p::call_method(&p::at(&cur_line, (-1i64))?, S::strip, Args::default())?, "")?)
        {
            p::augment(p::Op::Sub, Val::Int(p::len(&p::at(&cur_line, (-1i64))?)?), &mut cur_len)?;
            p::delitem(&cur_line, &Val::Int((-1i64)))?;
        }
        if p::truthy(&cur_line)? {
            if (p::attr(&self_, S::max_lines)?.is_none()
                || p::lt(&p::add(p::len(&lines)?, 1i64)?, &p::attr(&self_, S::max_lines)?)?
                || ((!p::truthy(&chunks)?
                    || (p::truthy(&p::attr(&self_, S::drop_whitespace)?)?
                        && p::eq(p::len(&chunks)?, 1i64)?
                        && !p::truthy(&p::call_method(&p::at(&chunks, 0i64)?, S::strip, Args::default())?)?))
                    && p::le(&cur_len, &width)?))
            {
                p::call_method(&lines, S::append, Args::from([p::add(&indent, &p::strs::join("", &cur_line)?)?]))?;
            } else {
                'e33_: {
                    'l32_: while p::truthy(&cur_line)? {
                        if (p::truthy(&p::call_method(&p::at(&cur_line, (-1i64))?, S::strip, Args::default())?)?
                            && p::le(&p::add(&cur_len, p::len(&p::attr(&self_, S::placeholder)?)?)?, &width)?)
                        {
                            p::call_method(&cur_line, S::append, Args::from([p::attr(&self_, S::placeholder)?]))?;
                            p::call_method(
                                &lines,
                                S::append,
                                Args::from([p::add(&indent, &p::strs::join("", &cur_line)?)?]),
                            )?;
                            break 'e33_;
                        }
                        p::augment(p::Op::Sub, Val::Int(p::len(&p::at(&cur_line, (-1i64))?)?), &mut cur_len)?;
                        p::delitem(&cur_line, &Val::Int((-1i64)))?;
                    }
                    if p::truthy(&lines)? {
                        prev_line = p::call_method(&p::at(&lines, (-1i64))?, S::rstrip, Args::default())?;
                        if p::le(
                            &p::add(p::len(&prev_line)?, p::len(&p::attr(&self_, S::placeholder)?)?)?,
                            &p::attr(&self_, S::width)?,
                        )? {
                            let t34_ = p::add(&prev_line, &p::attr(&self_, S::placeholder)?)?;
                            p::setitem(&lines, &Val::Int((-1i64)), t34_)?;
                            break 'l30_;
                        }
                    }
                    p::call_method(
                        &lines,
                        S::append,
                        Args::from([p::add(
                            &indent,
                            &p::call_method(&p::attr(&self_, S::placeholder)?, S::lstrip, Args::default())?,
                        )?]),
                    )?;
                }
                break 'l30_;
            }
        }
    }
    return Ok(lines.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__wrap_chunks_29__v(a: &mut [Val]) -> R {
    TextWrapper__wrap_chunks_29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper__wrap_chunks_29__D: p::FnDef = p::FnDef {
    name: "_wrap_chunks",
    qualname: "TextWrapper._wrap_chunks",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::chunks, p::Kind::Normal)],
};
pub fn TextWrapper__split_chunks_35(mut self_: Val, mut text: Val) -> R {
    text = p::call_method(&self_, S::_munge_whitespace, Args::from([text.clone()]))?;
    return Ok(p::call_method(&self_, S::_split, Args::from([text.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper__split_chunks_35__v(a: &mut [Val]) -> R {
    TextWrapper__split_chunks_35(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper__split_chunks_35__D: p::FnDef = p::FnDef {
    name: "_split_chunks",
    qualname: "TextWrapper._split_chunks",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TextWrapper_wrap_36(mut self_: Val, mut text: Val) -> R {
    let mut chunks = Val::Unbound;
    chunks = p::call_method(&self_, S::_split_chunks, Args::from([text.clone()]))?;
    if p::truthy(&p::attr(&self_, S::fix_sentence_endings)?)? {
        p::call_method(&self_, S::_fix_sentence_endings, Args::from([chunks.clone()]))?;
    }
    return Ok(p::call_method(&self_, S::_wrap_chunks, Args::from([chunks.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper_wrap_36__v(a: &mut [Val]) -> R {
    TextWrapper_wrap_36(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper_wrap_36__D: p::FnDef = p::FnDef {
    name: "wrap",
    qualname: "TextWrapper.wrap",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TextWrapper_fill_37(mut self_: Val, mut text: Val) -> R {
    return Ok(p::strs::join("\n", &p::call_method(&self_, S::wrap, Args::from([text.clone()]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TextWrapper_fill_37__v(a: &mut [Val]) -> R {
    TextWrapper_fill_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TextWrapper_fill_37__D: p::FnDef = p::FnDef {
    name: "fill",
    qualname: "TextWrapper.fill",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn wrap(mut text: Val, mut width: Val, mut kwargs: Val) -> R {
    let mut w = Val::Unbound;
    w = p::call(&__g(2)?, {
        let mut a38_ = Args::default();
        a38_ = a38_.with(S::width, width.clone());
        a38_.extend_kw(&kwargs)?;
        a38_
    })?;
    return Ok(p::call_method(&w, S::wrap, Args::from([text.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn wrap__v(a: &mut [Val]) -> R {
    wrap(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static wrap__D: p::FnDef = p::FnDef {
    name: "wrap",
    qualname: "wrap",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::width, p::Kind::Normal), (S::kwargs, p::Kind::Keywords)],
};
pub fn wrap__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&wrap__D, wrap__v, vec![Val::Unbound, Val::Int(70i64), Val::Unbound]))
}
pub fn fill(mut text: Val, mut width: Val, mut kwargs: Val) -> R {
    let mut w = Val::Unbound;
    w = p::call(&__g(2)?, {
        let mut a39_ = Args::default();
        a39_ = a39_.with(S::width, width.clone());
        a39_.extend_kw(&kwargs)?;
        a39_
    })?;
    return Ok(p::call_method(&w, S::fill, Args::from([text.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn fill__v(a: &mut [Val]) -> R {
    fill(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static fill__D: p::FnDef = p::FnDef {
    name: "fill",
    qualname: "fill",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::width, p::Kind::Normal), (S::kwargs, p::Kind::Keywords)],
};
pub fn fill__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&fill__D, fill__v, vec![Val::Unbound, Val::Int(70i64), Val::Unbound]))
}
pub fn shorten(mut text: Val, mut width: Val, mut kwargs: Val) -> R {
    let mut w = Val::Unbound;
    w = p::call(&__g(2)?, {
        let mut a40_ = Args::default();
        a40_ = a40_.with(S::width, width.clone());
        a40_ = a40_.with(S::max_lines, Val::Int(1i64));
        a40_.extend_kw(&kwargs)?;
        a40_
    })?;
    return Ok(p::call_method(
        &w,
        S::fill,
        Args::from([p::strs::join(
            " ",
            &p::call_method(&p::call_method(&text, S::strip, Args::default())?, S::split, Args::default())?,
        )?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn shorten__v(a: &mut [Val]) -> R {
    shorten(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static shorten__D: p::FnDef = p::FnDef {
    name: "shorten",
    qualname: "shorten",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::width, p::Kind::Normal), (S::kwargs, p::Kind::Keywords)],
};
pub fn shorten__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&shorten__D, shorten__v, vec![]))
}
pub fn dedent(mut text: Val) -> R {
    let mut margin = Val::Unbound;
    let mut indents = Val::Unbound;
    let mut indent = Val::Unbound;
    let mut i = Val::Unbound;
    let mut x = Val::Unbound;
    let mut y = Val::Unbound;
    let mut line = Val::Unbound;
    margin = Val::None;
    text = p::call_method(&__g(3)?, S::sub, Args::from([__k(23), text.clone()]))?;
    indents = p::call_method(&__g(4)?, S::findall, Args::from([text.clone()]))?;
    let mut it41_ = p::iter(&indents)?;
    'l43_: while let Some(t42_) = it41_.next()? {
        indent = t42_;
        if margin.is_none() {
            margin = indent.clone();
        } else {
            if p::truthy(&p::call_method(&indent, S::startswith, Args::from([margin.clone()]))?)? {
            } else {
                if p::truthy(&p::call_method(&margin, S::startswith, Args::from([indent.clone()]))?)? {
                    margin = indent.clone();
                } else {
                    let mut it44_ = p::builtins::enumerate(
                        &p::call(&__k(33), Args::from([margin.clone(), indent.clone()]))?,
                        &Val::Unbound,
                    )?;
                    'l46_: while let Some(t45_) = it44_.next()? {
                        let [t47_, t48_] = p::unpack::<2>(&t45_)?;
                        i = t47_;
                        let [t49_, t50_] = p::unpack::<2>(&t48_)?;
                        x = t49_;
                        y = t50_;
                        if p::ne(&x, &y)? {
                            margin = p::slice(&margin, &Val::None, &i, &Val::None)?;
                            break 'l46_;
                        }
                    }
                }
            }
        }
    }
    if ((0i64 != 0) && p::truthy(&margin)?) {
        let mut it51_ = p::iter(&p::call_method(&text, S::split, Args::from([__k(34)]))?)?;
        'l53_: while let Some(t52_) = it51_.next()? {
            line = t52_;
            if !(!p::truthy(&line)? || p::truthy(&p::call_method(&line, S::startswith, Args::from([margin.clone()]))?)?)
            {
                return Err(p::raised(
                    p::construct(
                        T::AssertionError,
                        Args::from([p::modulo(&__k(35), &Val::tuple([line.clone(), margin.clone()]))?]),
                    )
                    .unwrap_or_else(|e| e.val()),
                ));
            }
        }
    }
    if p::truthy(&margin)? {
        text = p::re::sub(Args::from([p::add(&__k(36), &margin)?, __k(23), text.clone()]))?;
    }
    return Ok(text.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn dedent__v(a: &mut [Val]) -> R {
    dedent(std::mem::take(&mut a[0]))
}
static dedent__D: p::FnDef =
    p::FnDef { name: "dedent", qualname: "dedent", module: __NAME, params: &[(S::text, p::Kind::Normal)] };
pub fn dedent__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&dedent__D, dedent__v, vec![]))
}
pub fn indent_predicate_54(mut line: Val) -> R {
    return Ok(p::call_method(&line, S::strip, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn indent_predicate_54__v(a: &mut [Val]) -> R {
    indent_predicate_54(std::mem::take(&mut a[0]))
}
static indent_predicate_54__D: p::FnDef = p::FnDef {
    name: "predicate",
    qualname: "indent.<locals>.predicate",
    module: __NAME,
    params: &[(S::line, p::Kind::Normal)],
};
static indent_prefixed_lines_55__D: p::FnDef =
    p::FnDef { name: "prefixed_lines", qualname: "indent.<locals>.prefixed_lines", module: __NAME, params: &[] };
pub fn indent(mut text: Val, mut prefix: Val, mut predicate: Val) -> R {
    let predicate = p::Cell::new(predicate);
    let mut prefixed_lines = Val::Unbound;
    if predicate.get("predicate")?.is_none() {
        predicate.set(p::Func::plain(&indent_predicate_54__D, indent_predicate_54__v, vec![]));
    }
    prefixed_lines = {
        let predicate = predicate.clone();
        let prefix = prefix.clone();
        let text = text.clone();
        p::Func::closure(
            &indent_prefixed_lines_55__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut predicate = predicate.clone();
                let mut prefix = prefix.clone();
                let mut text = text.clone();
                Ok(p::generator(async move |y__: p::Yield| -> R {
                    let mut line = Val::Unbound;
                    let mut it56_ = p::iter(&p::call_method(&text, S::splitlines, Args::from([Val::Bool(true)]))?)?;
                    'l58_: while let Some(t57_) = it56_.next()? {
                        line = t57_;
                        y__.give(
                            (if p::truthy(&p::call(&predicate.get("predicate")?, Args::from([line.clone()]))?)? {
                                p::add(&prefix, &line)?
                            } else {
                                line.clone()
                            }),
                        )
                        .await?;
                    }
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                }))
            },
            vec![],
        )
    };
    return Ok(p::strs::join("", &p::call(&prefixed_lines, Args::default())?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn indent__v(a: &mut [Val]) -> R {
    indent(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static indent__D: p::FnDef = p::FnDef {
    name: "indent",
    qualname: "indent",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::prefix, p::Kind::Normal), (S::predicate, p::Kind::Normal)],
};
pub fn indent__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&indent__D, indent__v, vec![Val::Unbound, Val::Unbound, Val::None]))
}
