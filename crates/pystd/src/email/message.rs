//! `email.message`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.message";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1)]));
    crate::quopri::__init()?;
    crate::email::__init()?;
    crate::email::utils::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::_policybase::__init()?;
    __set(1, crate::email::_policybase::g__compat32()?);
    crate::email::__init()?;
    crate::email::charset::__init()?;
    crate::email::__init()?;
    crate::email::_encoded_words::__init()?;
    __set(2, crate::email::charset::g__Charset()?);
    __set(3, __k(2));
    __set(4, p::re::compile(Args::from([__k(3)]))?);
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Message___init___31__D,
                Message___init___31__v,
                vec![Val::Unbound, crate::email::_policybase::g__compat32()?],
            ),
        );
        ns.set(S::__str__, p::Func::plain(&Message___str___40__D, Message___str___40__v, vec![]));
        ns.set(
            S::as_string,
            p::Func::plain(
                &Message_as_string_41__D,
                Message_as_string_41__v,
                vec![Val::Unbound, Val::Bool(false), Val::Int(0i64), Val::None],
            ),
        );
        ns.set(S::__bytes__, p::Func::plain(&Message___bytes___42__D, Message___bytes___42__v, vec![]));
        ns.set(
            S::as_bytes,
            p::Func::plain(
                &Message_as_bytes_43__D,
                Message_as_bytes_43__v,
                vec![Val::Unbound, Val::Bool(false), Val::None],
            ),
        );
        ns.set(S::is_multipart, p::Func::plain(&Message_is_multipart_44__D, Message_is_multipart_44__v, vec![]));
        ns.set(S::set_unixfrom, p::Func::plain(&Message_set_unixfrom_45__D, Message_set_unixfrom_45__v, vec![]));
        ns.set(S::get_unixfrom, p::Func::plain(&Message_get_unixfrom_47__D, Message_get_unixfrom_47__v, vec![]));
        ns.set(S::attach, p::Func::plain(&Message_attach_48__D, Message_attach_48__v, vec![]));
        ns.set(
            S::get_payload,
            p::Func::plain(
                &Message_get_payload_53__D,
                Message_get_payload_53__v,
                vec![Val::Unbound, Val::None, Val::Bool(false)],
            ),
        );
        ns.set(
            S::set_payload,
            p::Func::plain(
                &Message_set_payload_72__D,
                Message_set_payload_72__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::set_charset, p::Func::plain(&Message_set_charset_76__D, Message_set_charset_76__v, vec![]));
        ns.set(S::get_charset, p::Func::plain(&Message_get_charset_87__D, Message_get_charset_87__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&Message___len___88__D, Message___len___88__v, vec![]));
        ns.set(S::__getitem__, p::Func::plain(&Message___getitem___89__D, Message___getitem___89__v, vec![]));
        ns.set(S::__setitem__, p::Func::plain(&Message___setitem___90__D, Message___setitem___90__v, vec![]));
        ns.set(S::__delitem__, p::Func::plain(&Message___delitem___96__D, Message___delitem___96__v, vec![]));
        ns.set(S::__contains__, p::Func::plain(&Message___contains___103__D, Message___contains___103__v, vec![]));
        ns.set(S::__iter__, p::Func::plain(&Message___iter___109__D, Message___iter___109__v, vec![]));
        ns.set(S::keys, p::Func::plain(&Message_keys_115__D, Message_keys_115__v, vec![]));
        ns.set(S::values, p::Func::plain(&Message_values_121__D, Message_values_121__v, vec![]));
        ns.set(S::items, p::Func::plain(&Message_items_127__D, Message_items_127__v, vec![]));
        ns.set(
            S::get,
            p::Func::plain(&Message_get_133__D, Message_get_133__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(S::set_raw, p::Func::plain(&Message_set_raw_139__D, Message_set_raw_139__v, vec![]));
        ns.set(S::raw_items, p::Func::plain(&Message_raw_items_140__D, Message_raw_items_140__v, vec![]));
        ns.set(
            S::get_all,
            p::Func::plain(
                &Message_get_all_141__D,
                Message_get_all_141__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::add_header, p::Func::plain(&Message_add_header_147__D, Message_add_header_147__v, vec![]));
        ns.set(
            S::replace_header,
            p::Func::plain(&Message_replace_header_154__D, Message_replace_header_154__v, vec![]),
        );
        ns.set(
            S::get_content_type,
            p::Func::plain(&Message_get_content_type_164__D, Message_get_content_type_164__v, vec![]),
        );
        ns.set(
            S::get_content_maintype,
            p::Func::plain(&Message_get_content_maintype_165__D, Message_get_content_maintype_165__v, vec![]),
        );
        ns.set(
            S::get_content_subtype,
            p::Func::plain(&Message_get_content_subtype_166__D, Message_get_content_subtype_166__v, vec![]),
        );
        ns.set(
            S::get_default_type,
            p::Func::plain(&Message_get_default_type_167__D, Message_get_default_type_167__v, vec![]),
        );
        ns.set(
            S::set_default_type,
            p::Func::plain(&Message_set_default_type_168__D, Message_set_default_type_168__v, vec![]),
        );
        ns.set(
            S::_get_params_preserve,
            p::Func::plain(&Message__get_params_preserve_170__D, Message__get_params_preserve_170__v, vec![]),
        );
        ns.set(
            S::get_params,
            p::Func::plain(
                &Message_get_params_180__D,
                Message_get_params_180__v,
                vec![Val::Unbound, Val::None, __k(40), Val::Bool(true)],
            ),
        );
        ns.set(
            S::get_param,
            p::Func::plain(
                &Message_get_param_186__D,
                Message_get_param_186__v,
                vec![Val::Unbound, Val::Unbound, Val::None, __k(40), Val::Bool(true)],
            ),
        );
        ns.set(
            S::set_param,
            p::Func::plain(
                &Message_set_param_192__D,
                Message_set_param_192__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    __k(35),
                    Val::Bool(true),
                    Val::None,
                    __k(9),
                    Val::Bool(false),
                ],
            ),
        );
        ns.set(
            S::del_param,
            p::Func::plain(
                &Message_del_param_199__D,
                Message_del_param_199__v,
                vec![Val::Unbound, Val::Unbound, __k(40), Val::Bool(true)],
            ),
        );
        ns.set(
            S::set_type,
            p::Func::plain(
                &Message_set_type_206__D,
                Message_set_type_206__v,
                vec![Val::Unbound, Val::Unbound, __k(35), Val::Bool(true)],
            ),
        );
        ns.set(
            S::get_filename,
            p::Func::plain(&Message_get_filename_215__D, Message_get_filename_215__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::get_boundary,
            p::Func::plain(&Message_get_boundary_216__D, Message_get_boundary_216__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::set_boundary, p::Func::plain(&Message_set_boundary_217__D, Message_set_boundary_217__v, vec![]));
        ns.set(
            S::get_content_charset,
            p::Func::plain(
                &Message_get_content_charset_234__D,
                Message_get_content_charset_234__v,
                vec![Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::get_charsets,
            p::Func::plain(&Message_get_charsets_242__D, Message_get_charsets_242__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::get_content_disposition,
            p::Func::plain(&Message_get_content_disposition_246__D, Message_get_content_disposition_246__v, vec![]),
        );
        crate::email::__init()?;
        crate::email::iterators::__init()?;
        ns.set(S::walk, crate::email::iterators::walk__f());
        let made = p::build_class("Message", "Message", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&MIMEPart___init___247__D, MIMEPart___init___247__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::as_string,
            p::Func::plain(
                &MIMEPart_as_string_248__D,
                MIMEPart_as_string_248__v,
                vec![Val::Unbound, Val::Bool(false), Val::None, Val::None],
            ),
        );
        ns.set(S::__str__, p::Func::plain(&MIMEPart___str___249__D, MIMEPart___str___249__v, vec![]));
        ns.set(S::is_attachment, p::Func::plain(&MIMEPart_is_attachment_250__D, MIMEPart_is_attachment_250__v, vec![]));
        ns.set(S::_find_body, p::Func::plain(&MIMEPart__find_body_251__D, MIMEPart__find_body_251__v, vec![]));
        ns.set(
            S::get_body,
            p::Func::plain(&MIMEPart_get_body_261__D, MIMEPart_get_body_261__v, vec![Val::Unbound, __k(55)]),
        );
        ns.set(S::_body_types, p::literal_set(&__k(56))?);
        ns.set(
            S::iter_attachments,
            p::Func::plain(&MIMEPart_iter_attachments_267__D, MIMEPart_iter_attachments_267__v, vec![]),
        );
        ns.set(S::iter_parts, p::Func::plain(&MIMEPart_iter_parts_283__D, MIMEPart_iter_parts_283__v, vec![]));
        ns.set(
            S::get_content,
            p::Func::plain(
                &MIMEPart_get_content_284__D,
                MIMEPart_get_content_284__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        ns.set(
            S::set_content,
            p::Func::plain(
                &MIMEPart_set_content_286__D,
                MIMEPart_set_content_286__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        ns.set(
            S::_make_multipart,
            p::Func::plain(&MIMEPart__make_multipart_288__D, MIMEPart__make_multipart_288__v, vec![]),
        );
        ns.set(
            S::make_related,
            p::Func::plain(&MIMEPart_make_related_300__D, MIMEPart_make_related_300__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::make_alternative,
            p::Func::plain(
                &MIMEPart_make_alternative_301__D,
                MIMEPart_make_alternative_301__v,
                vec![Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::make_mixed,
            p::Func::plain(&MIMEPart_make_mixed_302__D, MIMEPart_make_mixed_302__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::_add_multipart,
            p::Func::plain(
                &MIMEPart__add_multipart_303__D,
                MIMEPart__add_multipart_303__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        ns.set(S::add_related, p::Func::plain(&MIMEPart_add_related_306__D, MIMEPart_add_related_306__v, vec![]));
        ns.set(
            S::add_alternative,
            p::Func::plain(&MIMEPart_add_alternative_308__D, MIMEPart_add_alternative_308__v, vec![]),
        );
        ns.set(
            S::add_attachment,
            p::Func::plain(&MIMEPart_add_attachment_310__D, MIMEPart_add_attachment_310__v, vec![]),
        );
        ns.set(S::clear, p::Func::plain(&MIMEPart_clear_312__D, MIMEPart_clear_312__v, vec![]));
        ns.set(S::clear_content, p::Func::plain(&MIMEPart_clear_content_315__D, MIMEPart_clear_content_315__v, vec![]));
        let made = p::build_class("MIMEPart", "MIMEPart", __NAME, vec![__g(5)?], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::set_content,
            p::Func::plain(&EmailMessage_set_content_323__D, EmailMessage_set_content_323__v, vec![]),
        );
        let made = p::build_class("EmailMessage", "EmailMessage", __NAME, vec![__g(6)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1])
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
pub fn g__compat32() -> R {
    __g(1)
}
pub fn g__Charset() -> R {
    __g(2)
}
pub fn g__SEMISPACE() -> R {
    __g(3)
}
pub fn g__tspecials() -> R {
    __g(4)
}
pub fn g__Message() -> R {
    __g(5)
}
pub fn g__MIMEPart() -> R {
    __g(6)
}
pub fn g__EmailMessage() -> R {
    __g(7)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "binascii" => p::codecs::binascii::module(),
        "re" => p::re::module(),
        "quopri" => crate::quopri::module(),
        "BytesIO" => __k(68),
        "StringIO" => __k(69),
        "utils" => crate::email::utils::module(),
        "errors" => crate::email::errors::module(),
        "_charset" => crate::email::charset::module(),
        "decode_b" => crate::email::_encoded_words::decode_b__f(),
        "_splitparam" => _splitparam__f(),
        "_formatparam" => _formatparam__f(),
        "_parseparam" => _parseparam__f(),
        "_unquotevalue" => _unquotevalue__f(),
        "_decode_uu" => _decode_uu__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(13); static __K: p::Globals = p::Globals::new(70); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Message"),
    || Val::str("EmailMessage"),
    || Val::str("; "),
    || Val::str("[ \\(\\)<>@,;:\\\\\"/\\[\\]\\?=]"),
    || Val::str(";"),
    || Val::str("*"),
    || Val::str("%s=%s"),
    || Val::str("ascii"),
    || Val::str("utf-8"),
    || Val::str(""),
    || Val::str("%s=\"%s\""),
    || Val::str("\""),
    || Val::str("\\\""),
    || Val::str("="),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || Val::bytes(b"begin "),
    || Val::bytes(b" "),
    || Val::str("`begin` line not found"),
    || Val::str("Truncated input"),
    || Val::bytes(b" \x09\x0d\x0a\x0c"),
    || Val::bytes(b"end"),
    || p::native_attr(&p::codecs::binascii::module(), S::a2b_uu),
    || p::native_attr(&p::codecs::binascii::module(), S::Error),
    || Val::bytes(b""),
    || Val::str("text/plain"),
    || Val::str("Attach is not valid on a message with a non-multipart payload"),
    || Val::str("Expected list, got %s"),
    || Val::str("content-transfer-encoding"),
    || Val::str("surrogateescape"),
    || Val::str("replace"),
    || Val::str("raw-unicode-escape"),
    || Val::tuple([Val::str("x-uuencode"), Val::str("uuencode"), Val::str("uue"), Val::str("x-uue")]),
    || Val::str("charset"),
    || Val::str("MIME-Version"),
    || Val::str("1.0"),
    || Val::str("Content-Type"),
    || Val::str("Content-Transfer-Encoding"),
    || Val::str("There may be at most {} {} headers in a message"),
    || Val::str("_"),
    || Val::str("-"),
    || Val::str("content-type"),
    || Val::str("/"),
    || p::tval(T::ValueError),
    || Val::str("mime-version"),
    || Val::str("filename"),
    || Val::str("content-disposition"),
    || Val::str("name"),
    || Val::str("us-ascii"),
    || Val::str("boundary"),
    || Val::str("No Content-Type header found"),
    || Val::str("\"%s\""),
    || Val::str("attachment"),
    || Val::str("related"),
    || Val::str("start"),
    || Val::str("content-id"),
    || Val::tuple([Val::str("related"), Val::str("html"), Val::str("plain")]),
    || {
        p::const_set([
            Val::tuple([Val::str("text"), Val::str("html")]),
            Val::tuple([Val::str("text"), Val::str("plain")]),
            Val::tuple([Val::str("multipart"), Val::str("related")]),
            Val::tuple([Val::str("multipart"), Val::str("alternative")]),
        ])
    },
    || Val::str("Cannot convert {} to {}"),
    || Val::str("content-"),
    || Val::str("multipart/"),
    || Val::tuple([Val::str("alternative"), Val::str("mixed")]),
    || Val::str("alternative"),
    || Val::tuple([Val::str("mixed")]),
    || Val::str("mixed"),
    || Val::tuple([]),
    || Val::str("make_"),
    || Val::str("Content-Disposition"),
    || Val::str("inline"),
    || p::native_attr(&p::io::module(), S::BytesIO),
    || p::native_attr(&p::io::module(), S::StringIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "compat32",
    "Charset",
    "SEMISPACE",
    "tspecials",
    "Message",
    "MIMEPart",
    "EmailMessage",
    "_splitparam",
    "_formatparam",
    "_parseparam",
    "_unquotevalue",
    "_decode_uu",
];
pub fn _splitparam(mut param: Val) -> R {
    let mut a = Val::Unbound;
    let mut sep = Val::Unbound;
    let mut b = Val::Unbound;
    let t1_ = p::call_method(&Val::Str(p::str(&param)?), S::partition, Args::from([__k(4)]))?;
    let [t2_, t3_, t4_] = p::unpack::<3>(&t1_)?;
    a = t2_;
    sep = t3_;
    b = t4_;
    if !p::truthy(&sep)? {
        return Ok(Val::tuple([p::call_method(&a, S::strip, Args::default())?, Val::None]));
    }
    return Ok(Val::tuple([
        p::call_method(&a, S::strip, Args::default())?,
        p::call_method(&b, S::strip, Args::default())?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitparam__v(a: &mut [Val]) -> R {
    _splitparam(std::mem::take(&mut a[0]))
}
static _splitparam__D: p::FnDef =
    p::FnDef { name: "_splitparam", qualname: "_splitparam", module: __NAME, params: &[(S::param, p::Kind::Normal)] };
pub fn _splitparam__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&_splitparam__D, _splitparam__v, vec![]))
}
pub fn _formatparam(mut param: Val, mut value: Val, mut quote: Val) -> R {
    if (!value.is_none() && p::gt(p::len(&value)?, 0i64)?) {
        if p::is_a(&value, T::Tuple) {
            p::augment(p::Op::Add, __k(5), &mut param)?;
            value =
                crate::email::utils::encode_rfc2231(p::at(&value, 2i64)?, p::at(&value, 0i64)?, p::at(&value, 1i64)?)?;
            return Ok(p::modulo(&__k(6), &Val::tuple([param.clone(), value.clone()]))?);
        } else {
            let r6_: R<()> = 'try5_: {
                p::t!('try5_, p::call_method(&value, S::encode, Args::from([__k(7)])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r6_ {
                Ok(()) => {}
                Err(e7_) => {
                    if e7_.is(T::UnicodeEncodeError) {
                        p::augment(p::Op::Add, __k(5), &mut param)?;
                        value = crate::email::utils::encode_rfc2231(value.clone(), __k(8), __k(9))?;
                        return Ok(p::modulo(&__k(6), &Val::tuple([param.clone(), value.clone()]))?);
                    } else {
                        return Err(e7_);
                    }
                }
            }
        }
        if (p::truthy(&quote)? || p::truthy(&p::call_method(&__g(4)?, S::search, Args::from([value.clone()]))?)?) {
            return Ok(p::modulo(
                &__k(10),
                &Val::tuple([param.clone(), crate::email::_parseaddr::quote(value.clone())?]),
            )?);
        } else {
            return Ok(p::modulo(&__k(6), &Val::tuple([param.clone(), value.clone()]))?);
        }
    } else {
        return Ok(param.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _formatparam__v(a: &mut [Val]) -> R {
    _formatparam(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _formatparam__D: p::FnDef = p::FnDef {
    name: "_formatparam",
    qualname: "_formatparam",
    module: __NAME,
    params: &[(S::param, p::Kind::Normal), (S::value, p::Kind::Normal), (S::quote, p::Kind::Normal)],
};
pub fn _formatparam__f() -> Val {
    p::cached(&__G, 9, || {
        p::Func::plain(&_formatparam__D, _formatparam__v, vec![Val::Unbound, Val::None, Val::Bool(true)])
    })
}
pub fn _parseparam(mut s: Val) -> R {
    let mut plist = Val::Unbound;
    let mut start = Val::Unbound;
    let mut end = Val::Unbound;
    let mut ind = Val::Unbound;
    let mut diff = Val::Unbound;
    let mut i = Val::Unbound;
    let mut f = Val::Unbound;
    s = p::add(&__k(4), &Val::Str(p::str(&s)?))?;
    plist = Val::list(vec![]);
    start = Val::Int(0i64);
    'l8_: while p::eq(&p::call_method(&s, S::find, Args::from([__k(4), start.clone()]))?, &start)? {
        p::augment(p::Op::Add, Val::Int(1i64), &mut start)?;
        end = p::call_method(&s, S::find, Args::from([__k(4), start.clone()]))?;
        let t9_ = start.clone();
        let t10_ = Val::Int(0i64);
        ind = t9_;
        diff = t10_;
        'l11_: while p::gt(&end, 0i64)? {
            p::augment(
                p::Op::Add,
                p::sub(
                    &p::call_method(&s, S::count, Args::from([__k(11), ind.clone(), end.clone()]))?,
                    &p::call_method(&s, S::count, Args::from([__k(12), ind.clone(), end.clone()]))?,
                )?,
                &mut diff,
            )?;
            if p::eq(&p::modulo(&diff, 2i64)?, 0i64)? {
                break 'l11_;
            }
            let t12_ = ind.clone();
            let t13_ = p::call_method(&s, S::find, Args::from([__k(4), p::add(&end, 1i64)?]))?;
            end = t12_;
            ind = t13_;
        }
        if p::lt(&end, 0i64)? {
            end = Val::Int(p::len(&s)?);
        }
        i = p::call_method(&s, S::find, Args::from([__k(13), start.clone(), end.clone()]))?;
        if p::eq(&i, (-1i64))? {
            f = p::slice(&s, &start, &end, &Val::None)?;
        } else {
            f = p::add(
                &p::add(
                    &p::call_method(
                        &p::call_method(&p::slice(&s, &start, &i, &Val::None)?, S::rstrip, Args::default())?,
                        S::lower,
                        Args::default(),
                    )?,
                    &__k(13),
                )?,
                &p::call_method(&p::slice(&s, &p::add(&i, 1i64)?, &end, &Val::None)?, S::lstrip, Args::default())?,
            )?;
        }
        p::call_method(&plist, S::append, Args::from([p::call_method(&f, S::strip, Args::default())?]))?;
        start = end.clone();
    }
    return Ok(plist.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parseparam__v(a: &mut [Val]) -> R {
    _parseparam(std::mem::take(&mut a[0]))
}
static _parseparam__D: p::FnDef =
    p::FnDef { name: "_parseparam", qualname: "_parseparam", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn _parseparam__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&_parseparam__D, _parseparam__v, vec![]))
}
pub fn _unquotevalue(mut value: Val) -> R {
    if p::is_a(&value, T::Tuple) {
        return Ok(Val::tuple([
            p::at(&value, 0i64)?,
            p::at(&value, 1i64)?,
            crate::email::utils::unquote(p::at(&value, 2i64)?)?,
        ]));
    } else {
        return Ok(crate::email::utils::unquote(value.clone())?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unquotevalue__v(a: &mut [Val]) -> R {
    _unquotevalue(std::mem::take(&mut a[0]))
}
static _unquotevalue__D: p::FnDef = p::FnDef {
    name: "_unquotevalue",
    qualname: "_unquotevalue",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn _unquotevalue__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&_unquotevalue__D, _unquotevalue__v, vec![]))
}
pub fn _decode_uu(mut encoded: Val) -> R {
    let mut decoded_lines = Val::Unbound;
    let mut encoded_lines_iter = Val::Unbound;
    let mut line = Val::Unbound;
    let mut mode = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut path = Val::Unbound;
    let mut decoded_line = Val::Unbound;
    let mut nbytes = Val::Unbound;
    decoded_lines = Val::list(vec![]);
    encoded_lines_iter = p::call(&__k(14), Args::from([p::call_method(&encoded, S::splitlines, Args::default())?]))?;
    let mut it14_ = p::iter(&encoded_lines_iter)?;
    'e17_: {
        'l16_: while let Some(t15_) = it14_.next()? {
            line = t15_;
            if p::truthy(&p::call_method(&line, S::startswith, Args::from([__k(15)]))?)? {
                let t18_ = p::call_method(
                    &p::call_method(&line, S::removeprefix, Args::from([__k(15)]))?,
                    S::partition,
                    Args::from([__k(16)]),
                )?;
                let [t19_, t20_, t21_] = p::unpack::<3>(&t18_)?;
                mode = t19_;
                __ = t20_;
                path = t21_;
                let r23_: R<()> = 'try22_: {
                    p::t!('try22_, p::construct(T::Int, Args::from([mode.clone()]).with(S::base, Val::Int(8i64))));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r23_ {
                    Ok(()) => {
                        break 'e17_;
                    }
                    Err(e24_) => {
                        if e24_.is(T::ValueError) {
                            continue 'l16_;
                        } else {
                            return Err(e24_);
                        }
                    }
                }
            }
        }
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(17)]))?);
            return Err(e);
        }
    }
    let mut it25_ = p::iter(&encoded_lines_iter)?;
    'l27_: while let Some(t26_) = it25_.next()? {
        line = t26_;
        if !p::truthy(&line)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(18)]))?);
                return Err(e);
            }
        } else {
            if p::eq(&p::call_method(&line, S::strip, Args::from([__k(19)]))?, &__k(20))? {
                break 'l27_;
            }
        }
        let r29_: R<()> = 'try28_: {
            decoded_line = p::t!('try28_, p::call(&__k(21), Args::from([line.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r29_ {
            Ok(()) => {}
            Err(e30_) => {
                if e30_.matches(&__k(22))? {
                    nbytes = p::floordiv(
                        &p::add(&p::mul(&p::bitand(&p::sub(&p::at(&line, 0i64)?, 32i64)?, 63i64)?, 4i64)?, 5i64)?,
                        3i64,
                    )?;
                    decoded_line = p::call(&__k(21), Args::from([p::slice(&line, &Val::None, &nbytes, &Val::None)?]))?;
                } else {
                    return Err(e30_);
                }
            }
        }
        p::call_method(&decoded_lines, S::append, Args::from([decoded_line.clone()]))?;
    }
    return Ok(p::call_method(&__k(23), S::join, Args::from([decoded_lines.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _decode_uu__v(a: &mut [Val]) -> R {
    _decode_uu(std::mem::take(&mut a[0]))
}
static _decode_uu__D: p::FnDef =
    p::FnDef { name: "_decode_uu", qualname: "_decode_uu", module: __NAME, params: &[(S::encoded, p::Kind::Normal)] };
pub fn _decode_uu__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&_decode_uu__D, _decode_uu__v, vec![]))
}
pub fn Message___init___31(mut self_: Val, mut policy: Val) -> R {
    let t32_ = policy.clone();
    p::set_attr(&self_, S::policy, t32_)?;
    let t33_ = Val::list(vec![]);
    p::set_attr(&self_, S::_headers, t33_)?;
    let t34_ = Val::None;
    p::set_attr(&self_, S::_unixfrom, t34_)?;
    let t35_ = Val::None;
    p::set_attr(&self_, S::_payload, t35_)?;
    let t36_ = Val::None;
    p::set_attr(&self_, S::_charset, t36_)?;
    let t37_ = Val::None;
    p::set_attr(&self_, S::preamble, t37_.clone())?;
    p::set_attr(&self_, S::epilogue, t37_)?;
    let t38_ = Val::list(vec![]);
    p::set_attr(&self_, S::defects, t38_)?;
    let t39_ = __k(24);
    p::set_attr(&self_, S::_default_type, t39_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___init___31__v(a: &mut [Val]) -> R {
    Message___init___31(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message___init___31__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Message.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::policy, p::Kind::Normal)],
};
pub fn Message___str___40(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::as_string, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___str___40__v(a: &mut [Val]) -> R {
    Message___str___40(std::mem::take(&mut a[0]))
}
static Message___str___40__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Message.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message_as_string_41(mut self_: Val, mut unixfrom: Val, mut maxheaderlen: Val, mut policy: Val) -> R {
    let mut fp = Val::Unbound;
    let mut g = Val::Unbound;
    crate::email::__init()?;
    crate::email::generator::__init()?;
    policy = (if policy.is_none() { p::attr(&self_, S::policy)? } else { policy.clone() });
    fp = p::io::StringIO(Args::default())?;
    g = p::call(
        &crate::email::generator::g__Generator()?,
        Args::from([fp.clone()])
            .with(S::mangle_from_, Val::Bool(false))
            .with(S::maxheaderlen, maxheaderlen.clone())
            .with(S::policy, policy.clone()),
    )?;
    p::call_method(&g, S::flatten, Args::from([self_.clone()]).with(S::unixfrom, unixfrom.clone()))?;
    return Ok(p::call_method(&fp, S::getvalue, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_as_string_41__v(a: &mut [Val]) -> R {
    Message_as_string_41(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Message_as_string_41__D: p::FnDef = p::FnDef {
    name: "as_string",
    qualname: "Message.as_string",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::unixfrom, p::Kind::Normal),
        (S::maxheaderlen, p::Kind::Normal),
        (S::policy, p::Kind::Normal),
    ],
};
pub fn Message___bytes___42(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::as_bytes, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___bytes___42__v(a: &mut [Val]) -> R {
    Message___bytes___42(std::mem::take(&mut a[0]))
}
static Message___bytes___42__D: p::FnDef = p::FnDef {
    name: "__bytes__",
    qualname: "Message.__bytes__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_as_bytes_43(mut self_: Val, mut unixfrom: Val, mut policy: Val) -> R {
    let mut fp = Val::Unbound;
    let mut g = Val::Unbound;
    crate::email::__init()?;
    crate::email::generator::__init()?;
    policy = (if policy.is_none() { p::attr(&self_, S::policy)? } else { policy.clone() });
    fp = p::io::BytesIO(Args::default())?;
    g = p::call(
        &crate::email::generator::g__BytesGenerator()?,
        Args::from([fp.clone()]).with(S::mangle_from_, Val::Bool(false)).with(S::policy, policy.clone()),
    )?;
    p::call_method(&g, S::flatten, Args::from([self_.clone()]).with(S::unixfrom, unixfrom.clone()))?;
    return Ok(p::call_method(&fp, S::getvalue, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_as_bytes_43__v(a: &mut [Val]) -> R {
    Message_as_bytes_43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_as_bytes_43__D: p::FnDef = p::FnDef {
    name: "as_bytes",
    qualname: "Message.as_bytes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::unixfrom, p::Kind::Normal), (S::policy, p::Kind::Normal)],
};
pub fn Message_is_multipart_44(mut self_: Val) -> R {
    return Ok(Val::Bool(p::is_a(&p::attr(&self_, S::_payload)?, T::List)));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_is_multipart_44__v(a: &mut [Val]) -> R {
    Message_is_multipart_44(std::mem::take(&mut a[0]))
}
static Message_is_multipart_44__D: p::FnDef = p::FnDef {
    name: "is_multipart",
    qualname: "Message.is_multipart",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_set_unixfrom_45(mut self_: Val, mut unixfrom: Val) -> R {
    let t46_ = unixfrom.clone();
    p::set_attr(&self_, S::_unixfrom, t46_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_unixfrom_45__v(a: &mut [Val]) -> R {
    Message_set_unixfrom_45(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_set_unixfrom_45__D: p::FnDef = p::FnDef {
    name: "set_unixfrom",
    qualname: "Message.set_unixfrom",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::unixfrom, p::Kind::Normal)],
};
pub fn Message_get_unixfrom_47(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_unixfrom)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_unixfrom_47__v(a: &mut [Val]) -> R {
    Message_get_unixfrom_47(std::mem::take(&mut a[0]))
}
static Message_get_unixfrom_47__D: p::FnDef = p::FnDef {
    name: "get_unixfrom",
    qualname: "Message.get_unixfrom",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_attach_48(mut self_: Val, mut payload: Val) -> R {
    if p::attr(&self_, S::_payload)?.is_none() {
        let t49_ = Val::list(vec![payload.clone()]);
        p::set_attr(&self_, S::_payload, t49_)?;
    } else {
        let r51_: R<()> = 'try50_: {
            p::t!('try50_, p::call_method(&p::t!('try50_, p::attr(&self_, S::_payload)), S::append, Args::from([payload.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r51_ {
            Ok(()) => {}
            Err(e52_) => {
                if e52_.is(T::AttributeError) {
                    {
                        let e = p::raised(p::construct(T::TypeError, Args::from([__k(25)]))?).during(&e52_);
                        return Err(e);
                    }
                } else {
                    return Err(e52_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_attach_48__v(a: &mut [Val]) -> R {
    Message_attach_48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_attach_48__D: p::FnDef = p::FnDef {
    name: "attach",
    qualname: "Message.attach",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::payload, p::Kind::Normal)],
};
pub fn Message_get_payload_53(mut self_: Val, mut i: Val, mut decode: Val) -> R {
    let mut payload = Val::Unbound;
    let mut cte = Val::Unbound;
    let mut bpayload = Val::Unbound;
    let mut value = Val::Unbound;
    let mut defects = Val::Unbound;
    let mut defect = Val::Unbound;
    if p::truthy(&p::call_method(&self_, S::is_multipart, Args::default())?)? {
        if p::truthy(&decode)? {
            return Ok(Val::None);
        }
        if i.is_none() {
            return Ok(p::attr(&self_, S::_payload)?);
        } else {
            return Ok(p::getitem(&p::attr(&self_, S::_payload)?, &i)?);
        }
    }
    if (!i.is_none() && !p::is_a(&p::attr(&self_, S::_payload)?, T::List)) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(26), &Val::Class(p::class_of(&p::attr(&self_, S::_payload)?)))?]),
            )?);
            return Err(e);
        }
    }
    payload = p::attr(&self_, S::_payload)?;
    cte = p::call_method(&self_, S::get, Args::from([__k(27), __k(9)]))?;
    if p::has_attr(&cte, S::cte)? {
        cte = p::attr(&cte, S::cte)?;
    } else {
        cte = p::call_method(
            &p::call_method(&Val::Str(p::str(&cte)?), S::strip, Args::default())?,
            S::lower,
            Args::default(),
        )?;
    }
    if !p::truthy(&decode)? {
        if (p::is_a(&payload, T::Str) && p::truthy(&crate::email::utils::_has_surrogates(payload.clone())?)?) {
            let r55_: R<()> = 'try54_: {
                bpayload = p::t!('try54_, p::call_method(&payload, S::encode, Args::from([__k(7), __k(28)])));
                let r58_: R<()> = 'try57_: {
                    payload = p::t!('try57_, p::call_method(&bpayload, S::decode, Args::from([p::t!('try57_, p::call_method(&self_, S::get_content_charset, Args::from([__k(7)]))), __k(29)])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r58_ {
                    Ok(()) => {}
                    Err(e59_) => {
                        if e59_.is(T::LookupError) {
                            payload =
                                p::t!('try54_, p::call_method(&bpayload, S::decode, Args::from([__k(7), __k(29)])));
                        } else {
                            break 'try54_ Err(e59_);
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r55_ {
                Ok(()) => {}
                Err(e56_) => {
                    if e56_.is(T::UnicodeEncodeError) {
                    } else {
                        return Err(e56_);
                    }
                }
            }
        }
        return Ok(payload.clone());
    }
    if p::is_a(&payload, T::Str) {
        let r61_: R<()> = 'try60_: {
            bpayload = p::t!('try60_, p::call_method(&payload, S::encode, Args::from([__k(7), __k(28)])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r61_ {
            Ok(()) => {}
            Err(e62_) => {
                if e62_.is(T::UnicodeEncodeError) {
                    bpayload = p::call_method(&payload, S::encode, Args::from([__k(30)]))?;
                } else {
                    return Err(e62_);
                }
            }
        }
    }
    if p::eq_str(&cte, "quoted-printable")? {
        return Ok(crate::quopri::decodestring((*p::bound(&bpayload, "bpayload")?).clone(), Val::Bool(false))?);
    } else {
        if p::eq_str(&cte, "base64")? {
            let t63_ = crate::email::_encoded_words::decode_b(p::call_method(
                &__k(23),
                S::join,
                Args::from([p::call_method(&(*p::bound(&bpayload, "bpayload")?), S::splitlines, Args::default())?]),
            )?)?;
            let [t64_, t65_] = p::unpack::<2>(&t63_)?;
            value = t64_;
            defects = t65_;
            let mut it66_ = p::iter(&defects)?;
            'l68_: while let Some(t67_) = it66_.next()? {
                defect = t67_;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([self_.clone(), defect.clone()]),
                )?;
            }
            return Ok(value.clone());
        } else {
            if p::contains(&__k(31), &cte)? {
                let r70_: R<()> = 'try69_: {
                    return Ok(p::t!('try69_, _decode_uu((*p::t!('try69_, p::bound(&bpayload, "bpayload"))).clone())));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r70_ {
                    Ok(()) => {}
                    Err(e71_) => {
                        if e71_.is(T::ValueError) {
                            return Ok((*p::bound(&bpayload, "bpayload")?).clone());
                        } else {
                            return Err(e71_);
                        }
                    }
                }
            }
        }
    }
    if p::is_a(&payload, T::Str) {
        return Ok((*p::bound(&bpayload, "bpayload")?).clone());
    }
    return Ok(payload.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_payload_53__v(a: &mut [Val]) -> R {
    Message_get_payload_53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_get_payload_53__D: p::FnDef = p::FnDef {
    name: "get_payload",
    qualname: "Message.get_payload",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::decode, p::Kind::Normal)],
};
pub fn Message_set_payload_72(mut self_: Val, mut payload: Val, mut charset: Val) -> R {
    if p::has_attr(&payload, S::encode)? {
        if charset.is_none() {
            let t73_ = payload.clone();
            p::set_attr(&self_, S::_payload, t73_)?;
            return Ok(Val::None);
        }
        if !p::isinstance(&charset, &__g(2)?)? {
            charset = p::call(&__g(2)?, Args::from([charset.clone()]))?;
        }
        payload = p::call_method(&payload, S::encode, Args::from([p::attr(&charset, S::output_charset)?, __k(28)]))?;
    }
    if p::has_attr(&payload, S::decode)? {
        let t74_ = p::call_method(&payload, S::decode, Args::from([__k(7), __k(28)]))?;
        p::set_attr(&self_, S::_payload, t74_)?;
    } else {
        let t75_ = payload.clone();
        p::set_attr(&self_, S::_payload, t75_)?;
    }
    if !charset.is_none() {
        p::call_method(&self_, S::set_charset, Args::from([charset.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_payload_72__v(a: &mut [Val]) -> R {
    Message_set_payload_72(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_set_payload_72__D: p::FnDef = p::FnDef {
    name: "set_payload",
    qualname: "Message.set_payload",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::payload, p::Kind::Normal), (S::charset, p::Kind::Normal)],
};
pub fn Message_set_charset_76(mut self_: Val, mut charset: Val) -> R {
    let mut cte = Val::Unbound;
    let mut payload = Val::Unbound;
    if charset.is_none() {
        p::call_method(&self_, S::del_param, Args::from([__k(32)]))?;
        let t77_ = Val::None;
        p::set_attr(&self_, S::_charset, t77_)?;
        return Ok(Val::None);
    }
    if !p::isinstance(&charset, &__g(2)?)? {
        charset = p::call(&__g(2)?, Args::from([charset.clone()]))?;
    }
    let t78_ = charset.clone();
    p::set_attr(&self_, S::_charset, t78_)?;
    if !p::contains(&self_, &__k(33))? {
        p::call_method(&self_, S::add_header, Args::from([__k(33), __k(34)]))?;
    }
    if !p::contains(&self_, &__k(35))? {
        p::call_method(
            &self_,
            S::add_header,
            Args::from([__k(35), __k(24)])
                .with(S::charset, p::call_method(&charset, S::get_output_charset, Args::default())?),
        )?;
    } else {
        p::call_method(
            &self_,
            S::set_param,
            Args::from([__k(32), p::call_method(&charset, S::get_output_charset, Args::default())?]),
        )?;
    }
    if p::ne(&charset, &p::call_method(&charset, S::get_output_charset, Args::default())?)? {
        let t79_ = p::call_method(&charset, S::body_encode, Args::from([p::attr(&self_, S::_payload)?]))?;
        p::set_attr(&self_, S::_payload, t79_)?;
    }
    if !p::contains(&self_, &__k(36))? {
        cte = p::call_method(&charset, S::get_body_encoding, Args::default())?;
        let r81_: R<()> = 'try80_: {
            p::t!('try80_, p::call(&cte, Args::from([self_.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r81_ {
            Ok(()) => {}
            Err(e82_) => {
                if e82_.is(T::TypeError) {
                    payload = p::attr(&self_, S::_payload)?;
                    if p::truthy(&payload)? {
                        let r84_: R<()> = 'try83_: {
                            payload =
                                p::t!('try83_, p::call_method(&payload, S::encode, Args::from([__k(7), __k(28)])));
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r84_ {
                            Ok(()) => {}
                            Err(e85_) => {
                                if e85_.is(T::UnicodeError) {
                                    payload = p::call_method(
                                        &payload,
                                        S::encode,
                                        Args::from([p::attr(&charset, S::output_charset)?]),
                                    )?;
                                } else {
                                    return Err(e85_);
                                }
                            }
                        }
                    }
                    let t86_ = p::call_method(&charset, S::body_encode, Args::from([payload.clone()]))?;
                    p::set_attr(&self_, S::_payload, t86_)?;
                    p::call_method(&self_, S::add_header, Args::from([__k(36), cte.clone()]))?;
                } else {
                    return Err(e82_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_charset_76__v(a: &mut [Val]) -> R {
    Message_set_charset_76(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_set_charset_76__D: p::FnDef = p::FnDef {
    name: "set_charset",
    qualname: "Message.set_charset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::charset, p::Kind::Normal)],
};
pub fn Message_get_charset_87(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_charset)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_charset_87__v(a: &mut [Val]) -> R {
    Message_get_charset_87(std::mem::take(&mut a[0]))
}
static Message_get_charset_87__D: p::FnDef = p::FnDef {
    name: "get_charset",
    qualname: "Message.get_charset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message___len___88(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::_headers)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___len___88__v(a: &mut [Val]) -> R {
    Message___len___88(std::mem::take(&mut a[0]))
}
static Message___len___88__D: p::FnDef =
    p::FnDef { name: "__len__", qualname: "Message.__len__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message___getitem___89(mut self_: Val, mut name: Val) -> R {
    return Ok(p::call_method(&self_, S::get, Args::from([name.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___getitem___89__v(a: &mut [Val]) -> R {
    Message___getitem___89(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message___getitem___89__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "Message.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Message___setitem___90(mut self_: Val, mut name: Val, mut val: Val) -> R {
    let mut max_count = Val::Unbound;
    let mut lname = Val::Unbound;
    let mut found = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    max_count = p::call_method(&p::attr(&self_, S::policy)?, S::header_max_count, Args::from([name.clone()]))?;
    if p::truthy(&max_count)? {
        lname = p::call_method(&name, S::lower, Args::default())?;
        found = Val::Int(0i64);
        let mut it91_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        'l93_: while let Some(t92_) = it91_.next()? {
            let [t94_, t95_] = p::unpack::<2>(&t92_)?;
            k = t94_;
            v = t95_;
            if p::eq(&p::call_method(&k, S::lower, Args::default())?, &lname)? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut found)?;
                if p::ge(&found, &max_count)? {
                    {
                        let e = p::raised(p::construct(
                            T::ValueError,
                            Args::from([p::call_method(
                                &__k(37),
                                S::format,
                                Args::from([max_count.clone(), name.clone()]),
                            )?]),
                        )?);
                        return Err(e);
                    }
                }
            }
        }
    }
    p::call_method(
        &p::attr(&self_, S::_headers)?,
        S::append,
        Args::from([p::call_method(
            &p::attr(&self_, S::policy)?,
            S::header_store_parse,
            Args::from([name.clone(), val.clone()]),
        )?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___setitem___90__v(a: &mut [Val]) -> R {
    Message___setitem___90(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message___setitem___90__D: p::FnDef = p::FnDef {
    name: "__setitem__",
    qualname: "Message.__setitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::val, p::Kind::Normal)],
};
pub fn Message___delitem___96(mut self_: Val, mut name: Val) -> R {
    let mut newheaders = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    name = p::call_method(&name, S::lower, Args::default())?;
    newheaders = Val::list(vec![]);
    let mut it97_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l99_: while let Some(t98_) = it97_.next()? {
        let [t100_, t101_] = p::unpack::<2>(&t98_)?;
        k = t100_;
        v = t101_;
        if p::ne(&p::call_method(&k, S::lower, Args::default())?, &name)? {
            p::call_method(&newheaders, S::append, Args::from([Val::tuple([k.clone(), v.clone()])]))?;
        }
    }
    let t102_ = newheaders.clone();
    p::set_attr(&self_, S::_headers, t102_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___delitem___96__v(a: &mut [Val]) -> R {
    Message___delitem___96(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message___delitem___96__D: p::FnDef = p::FnDef {
    name: "__delitem__",
    qualname: "Message.__delitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Message___contains___103(mut self_: Val, mut name: Val) -> R {
    let mut name_lower = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    name_lower = p::call_method(&name, S::lower, Args::default())?;
    let mut it104_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l106_: while let Some(t105_) = it104_.next()? {
        let [t107_, t108_] = p::unpack::<2>(&t105_)?;
        k = t107_;
        v = t108_;
        if p::eq(&name_lower, &p::call_method(&k, S::lower, Args::default())?)? {
            return Ok(Val::Bool(true));
        }
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message___contains___103__v(a: &mut [Val]) -> R {
    Message___contains___103(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message___contains___103__D: p::FnDef = p::FnDef {
    name: "__contains__",
    qualname: "Message.__contains__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Message___iter___109(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut field = Val::Unbound;
        let mut value = Val::Unbound;
        let mut it110_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        'l112_: while let Some(t111_) = it110_.next()? {
            let [t113_, t114_] = p::unpack::<2>(&t111_)?;
            field = t113_;
            value = t114_;
            y__.give(field.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Message___iter___109__v(a: &mut [Val]) -> R {
    Message___iter___109(std::mem::take(&mut a[0]))
}
static Message___iter___109__D: p::FnDef =
    p::FnDef { name: "__iter__", qualname: "Message.__iter__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message_keys_115(mut self_: Val) -> R {
    return Ok({
        let mut v116_: Vec<Val> = vec![];
        let mut it117_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        while let Some(t118_) = it117_.next()? {
            let mut k = Val::Unbound;
            let mut v = Val::Unbound;
            let [t119_, t120_] = p::unpack::<2>(&t118_)?;
            k = t119_;
            v = t120_;
            v116_.push(k.clone());
        }
        Val::list(v116_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_keys_115__v(a: &mut [Val]) -> R {
    Message_keys_115(std::mem::take(&mut a[0]))
}
static Message_keys_115__D: p::FnDef =
    p::FnDef { name: "keys", qualname: "Message.keys", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message_values_121(mut self_: Val) -> R {
    return Ok({
        let mut v122_: Vec<Val> = vec![];
        let mut it123_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        while let Some(t124_) = it123_.next()? {
            let mut k = Val::Unbound;
            let mut v = Val::Unbound;
            let [t125_, t126_] = p::unpack::<2>(&t124_)?;
            k = t125_;
            v = t126_;
            v122_.push(p::call_method(
                &p::attr(&self_, S::policy)?,
                S::header_fetch_parse,
                Args::from([k.clone(), v.clone()]),
            )?);
        }
        Val::list(v122_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_values_121__v(a: &mut [Val]) -> R {
    Message_values_121(std::mem::take(&mut a[0]))
}
static Message_values_121__D: p::FnDef =
    p::FnDef { name: "values", qualname: "Message.values", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message_items_127(mut self_: Val) -> R {
    return Ok({
        let mut v128_: Vec<Val> = vec![];
        let mut it129_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        while let Some(t130_) = it129_.next()? {
            let mut k = Val::Unbound;
            let mut v = Val::Unbound;
            let [t131_, t132_] = p::unpack::<2>(&t130_)?;
            k = t131_;
            v = t132_;
            v128_.push(Val::tuple([
                k.clone(),
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::header_fetch_parse,
                    Args::from([k.clone(), v.clone()]),
                )?,
            ]));
        }
        Val::list(v128_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_items_127__v(a: &mut [Val]) -> R {
    Message_items_127(std::mem::take(&mut a[0]))
}
static Message_items_127__D: p::FnDef =
    p::FnDef { name: "items", qualname: "Message.items", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Message_get_133(mut self_: Val, mut name: Val, mut failobj: Val) -> R {
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    name = p::call_method(&name, S::lower, Args::default())?;
    let mut it134_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l136_: while let Some(t135_) = it134_.next()? {
        let [t137_, t138_] = p::unpack::<2>(&t135_)?;
        k = t137_;
        v = t138_;
        if p::eq(&p::call_method(&k, S::lower, Args::default())?, &name)? {
            return Ok(p::call_method(
                &p::attr(&self_, S::policy)?,
                S::header_fetch_parse,
                Args::from([k.clone(), v.clone()]),
            )?);
        }
    }
    return Ok(failobj.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_133__v(a: &mut [Val]) -> R {
    Message_get_133(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_get_133__D: p::FnDef = p::FnDef {
    name: "get",
    qualname: "Message.get",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_set_raw_139(mut self_: Val, mut name: Val, mut value: Val) -> R {
    p::call_method(&p::attr(&self_, S::_headers)?, S::append, Args::from([Val::tuple([name.clone(), value.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_raw_139__v(a: &mut [Val]) -> R {
    Message_set_raw_139(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_set_raw_139__D: p::FnDef = p::FnDef {
    name: "set_raw",
    qualname: "Message.set_raw",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Message_raw_items_140(mut self_: Val) -> R {
    return Ok(p::call(
        &__k(14),
        Args::from([p::call_method(&p::attr(&self_, S::_headers)?, S::copy, Args::default())?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_raw_items_140__v(a: &mut [Val]) -> R {
    Message_raw_items_140(std::mem::take(&mut a[0]))
}
static Message_raw_items_140__D: p::FnDef = p::FnDef {
    name: "raw_items",
    qualname: "Message.raw_items",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_get_all_141(mut self_: Val, mut name: Val, mut failobj: Val) -> R {
    let mut values = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    values = Val::list(vec![]);
    name = p::call_method(&name, S::lower, Args::default())?;
    let mut it142_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l144_: while let Some(t143_) = it142_.next()? {
        let [t145_, t146_] = p::unpack::<2>(&t143_)?;
        k = t145_;
        v = t146_;
        if p::eq(&p::call_method(&k, S::lower, Args::default())?, &name)? {
            p::call_method(
                &values,
                S::append,
                Args::from([p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::header_fetch_parse,
                    Args::from([k.clone(), v.clone()]),
                )?]),
            )?;
        }
    }
    if !p::truthy(&values)? {
        return Ok(failobj.clone());
    }
    return Ok(values.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_all_141__v(a: &mut [Val]) -> R {
    Message_get_all_141(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_get_all_141__D: p::FnDef = p::FnDef {
    name: "get_all",
    qualname: "Message.get_all",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_add_header_147(mut self_: Val, mut _name: Val, mut _value: Val, mut _params: Val) -> R {
    let mut parts = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    parts = Val::list(vec![]);
    let mut it148_ = p::iter(&p::call_method(&_params, S::items, Args::default())?)?;
    'l150_: while let Some(t149_) = it148_.next()? {
        let [t151_, t152_] = p::unpack::<2>(&t149_)?;
        k = t151_;
        v = t152_;
        if v.is_none() {
            p::call_method(
                &parts,
                S::append,
                Args::from([p::call_method(&k, S::replace, Args::from([__k(38), __k(39)]))?]),
            )?;
        } else {
            p::call_method(
                &parts,
                S::append,
                Args::from([_formatparam(
                    p::call_method(&k, S::replace, Args::from([__k(38), __k(39)]))?,
                    v.clone(),
                    Val::Bool(true),
                )?]),
            )?;
        }
    }
    if !_value.is_none() {
        p::call_method(&parts, S::insert, Args::from([Val::Int(0i64), _value.clone()]))?;
    }
    let t153_ = p::call_method(&__g(3)?, S::join, Args::from([parts.clone()]))?;
    p::setitem(&self_, &_name, t153_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_add_header_147__v(a: &mut [Val]) -> R {
    Message_add_header_147(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Message_add_header_147__D: p::FnDef = p::FnDef {
    name: "add_header",
    qualname: "Message.add_header",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_name, p::Kind::Normal),
        (S::_value, p::Kind::Normal),
        (S::_params, p::Kind::Keywords),
    ],
};
pub fn Message_replace_header_154(mut self_: Val, mut _name: Val, mut _value: Val) -> R {
    let mut i = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    _name = p::call_method(&_name, S::lower, Args::default())?;
    let mut it155_ = p::builtins::zip(Args::from([
        p::construct(T::Range, Args::from([Val::Int(p::len(&p::attr(&self_, S::_headers)?)?)]))?,
        p::attr(&self_, S::_headers)?,
    ]))?;
    'e158_: {
        'l157_: while let Some(t156_) = it155_.next()? {
            let [t159_, t160_] = p::unpack::<2>(&t156_)?;
            i = t159_;
            let [t161_, t162_] = p::unpack::<2>(&t160_)?;
            k = t161_;
            v = t162_;
            if p::eq(&p::call_method(&k, S::lower, Args::default())?, &_name)? {
                let t163_ = p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::header_store_parse,
                    Args::from([k.clone(), _value.clone()]),
                )?;
                p::setitem(&p::attr(&self_, S::_headers)?, &i, t163_)?;
                break 'e158_;
            }
        }
        {
            let e = p::raised(p::construct(T::KeyError, Args::from([_name.clone()]))?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_replace_header_154__v(a: &mut [Val]) -> R {
    Message_replace_header_154(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message_replace_header_154__D: p::FnDef = p::FnDef {
    name: "replace_header",
    qualname: "Message.replace_header",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::_name, p::Kind::Normal), (S::_value, p::Kind::Normal)],
};
pub fn Message_get_content_type_164(mut self_: Val) -> R {
    let mut missing = Val::Unbound;
    let mut value = Val::Unbound;
    let mut ctype = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    value = p::call_method(&self_, S::get, Args::from([__k(40), missing.clone()]))?;
    if p::same(&value, &missing) {
        return Ok(p::call_method(&self_, S::get_default_type, Args::default())?);
    }
    ctype = p::call_method(&p::at(&_splitparam(value.clone())?, 0i64)?, S::lower, Args::default())?;
    if p::ne(&p::call_method(&ctype, S::count, Args::from([__k(41)]))?, 1i64)? {
        return Ok(__k(24));
    }
    return Ok(ctype.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_content_type_164__v(a: &mut [Val]) -> R {
    Message_get_content_type_164(std::mem::take(&mut a[0]))
}
static Message_get_content_type_164__D: p::FnDef = p::FnDef {
    name: "get_content_type",
    qualname: "Message.get_content_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_get_content_maintype_165(mut self_: Val) -> R {
    let mut ctype = Val::Unbound;
    ctype = p::call_method(&self_, S::get_content_type, Args::default())?;
    return Ok(p::at(&p::call_method(&ctype, S::split, Args::from([__k(41)]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_content_maintype_165__v(a: &mut [Val]) -> R {
    Message_get_content_maintype_165(std::mem::take(&mut a[0]))
}
static Message_get_content_maintype_165__D: p::FnDef = p::FnDef {
    name: "get_content_maintype",
    qualname: "Message.get_content_maintype",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_get_content_subtype_166(mut self_: Val) -> R {
    let mut ctype = Val::Unbound;
    ctype = p::call_method(&self_, S::get_content_type, Args::default())?;
    return Ok(p::at(&p::call_method(&ctype, S::split, Args::from([__k(41)]))?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_content_subtype_166__v(a: &mut [Val]) -> R {
    Message_get_content_subtype_166(std::mem::take(&mut a[0]))
}
static Message_get_content_subtype_166__D: p::FnDef = p::FnDef {
    name: "get_content_subtype",
    qualname: "Message.get_content_subtype",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_get_default_type_167(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_default_type)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_default_type_167__v(a: &mut [Val]) -> R {
    Message_get_default_type_167(std::mem::take(&mut a[0]))
}
static Message_get_default_type_167__D: p::FnDef = p::FnDef {
    name: "get_default_type",
    qualname: "Message.get_default_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Message_set_default_type_168(mut self_: Val, mut ctype: Val) -> R {
    let t169_ = ctype.clone();
    p::set_attr(&self_, S::_default_type, t169_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_default_type_168__v(a: &mut [Val]) -> R {
    Message_set_default_type_168(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_set_default_type_168__D: p::FnDef = p::FnDef {
    name: "set_default_type",
    qualname: "Message.set_default_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::ctype, p::Kind::Normal)],
};
pub fn Message__get_params_preserve_170(mut self_: Val, mut failobj: Val, mut header: Val) -> R {
    let mut missing = Val::Unbound;
    let mut value = Val::Unbound;
    let mut params = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut name = Val::Unbound;
    let mut val = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    value = p::call_method(&self_, S::get, Args::from([header.clone(), missing.clone()]))?;
    if p::same(&value, &missing) {
        return Ok(failobj.clone());
    }
    params = Val::list(vec![]);
    let mut it171_ = p::iter(&_parseparam(value.clone())?)?;
    'l173_: while let Some(t172_) = it171_.next()? {
        p_ = t172_;
        let r175_: R<()> = 'try174_: {
            let t177_ = p::t!('try174_, p::call_method(&p_, S::split, Args::from([__k(13), Val::Int(1i64)])));
            let [t178_, t179_] = p::t!('try174_, p::unpack::<2>(&t177_));
            name = t178_;
            val = t179_;
            name = p::t!('try174_, p::call_method(&name, S::strip, Args::default()));
            val = p::t!('try174_, p::call_method(&val, S::strip, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r175_ {
            Ok(()) => {}
            Err(e176_) => {
                if e176_.is(T::ValueError) {
                    name = p::call_method(&p_, S::strip, Args::default())?;
                    val = __k(9);
                } else {
                    return Err(e176_);
                }
            }
        }
        p::call_method(&params, S::append, Args::from([Val::tuple([name.clone(), val.clone()])]))?;
    }
    params = crate::email::utils::decode_params(params.clone())?;
    return Ok(params.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message__get_params_preserve_170__v(a: &mut [Val]) -> R {
    Message__get_params_preserve_170(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Message__get_params_preserve_170__D: p::FnDef = p::FnDef {
    name: "_get_params_preserve",
    qualname: "Message._get_params_preserve",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::failobj, p::Kind::Normal), (S::header, p::Kind::Normal)],
};
pub fn Message_get_params_180(mut self_: Val, mut failobj: Val, mut header: Val, mut unquote: Val) -> R {
    let mut missing = Val::Unbound;
    let mut params = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    params = p::call_method(&self_, S::_get_params_preserve, Args::from([missing.clone(), header.clone()]))?;
    if p::same(&params, &missing) {
        return Ok(failobj.clone());
    }
    if p::truthy(&unquote)? {
        return Ok({
            let mut v181_: Vec<Val> = vec![];
            let mut it182_ = p::iter(&params)?;
            while let Some(t183_) = it182_.next()? {
                let mut k = Val::Unbound;
                let mut v = Val::Unbound;
                let [t184_, t185_] = p::unpack::<2>(&t183_)?;
                k = t184_;
                v = t185_;
                v181_.push(Val::tuple([k.clone(), _unquotevalue(v.clone())?]));
            }
            Val::list(v181_)
        });
    } else {
        return Ok(params.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_params_180__v(a: &mut [Val]) -> R {
    Message_get_params_180(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Message_get_params_180__D: p::FnDef = p::FnDef {
    name: "get_params",
    qualname: "Message.get_params",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::failobj, p::Kind::Normal),
        (S::header, p::Kind::Normal),
        (S::unquote, p::Kind::Normal),
    ],
};
pub fn Message_get_param_186(mut self_: Val, mut param: Val, mut failobj: Val, mut header: Val, mut unquote: Val) -> R {
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    if !p::contains(&self_, &header)? {
        return Ok(failobj.clone());
    }
    let mut it187_ =
        p::iter(&p::call_method(&self_, S::_get_params_preserve, Args::from([failobj.clone(), header.clone()]))?)?;
    'l189_: while let Some(t188_) = it187_.next()? {
        let [t190_, t191_] = p::unpack::<2>(&t188_)?;
        k = t190_;
        v = t191_;
        if p::eq(&p::call_method(&k, S::lower, Args::default())?, &p::call_method(&param, S::lower, Args::default())?)?
        {
            if p::truthy(&unquote)? {
                return Ok(_unquotevalue(v.clone())?);
            } else {
                return Ok(v.clone());
            }
        }
    }
    return Ok(failobj.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_param_186__v(a: &mut [Val]) -> R {
    Message_get_param_186(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Message_get_param_186__D: p::FnDef = p::FnDef {
    name: "get_param",
    qualname: "Message.get_param",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::param, p::Kind::Normal),
        (S::failobj, p::Kind::Normal),
        (S::header, p::Kind::Normal),
        (S::unquote, p::Kind::Normal),
    ],
};
pub fn Message_set_param_192(
    mut self_: Val,
    mut param: Val,
    mut value: Val,
    mut header: Val,
    mut requote: Val,
    mut charset: Val,
    mut language: Val,
    mut replace: Val,
) -> R {
    let mut ctype = Val::Unbound;
    let mut old_param = Val::Unbound;
    let mut old_value = Val::Unbound;
    let mut append_param = Val::Unbound;
    if (!p::is_a(&value, T::Tuple) && p::truthy(&charset)?) {
        value = Val::tuple([charset.clone(), language.clone(), value.clone()]);
    }
    if (!p::contains(&self_, &header)?
        && p::eq_str(&p::call_method(&header, S::lower, Args::default())?, "content-type")?)
    {
        ctype = __k(24);
    } else {
        ctype = p::call_method(&self_, S::get, Args::from([header.clone()]))?;
    }
    if !p::truthy(&p::call_method(&self_, S::get_param, Args::from([param.clone()]).with(S::header, header.clone()))?)?
    {
        if !p::truthy(&ctype)? {
            ctype = _formatparam(param.clone(), value.clone(), requote.clone())?;
        } else {
            ctype = p::call_method(
                &__g(3)?,
                S::join,
                Args::from([Val::list(vec![
                    ctype.clone(),
                    _formatparam(param.clone(), value.clone(), requote.clone())?,
                ])]),
            )?;
        }
    } else {
        ctype = __k(9);
        let mut it193_ = p::iter(&p::call_method(
            &self_,
            S::get_params,
            Args::default().with(S::header, header.clone()).with(S::unquote, requote.clone()),
        )?)?;
        'l195_: while let Some(t194_) = it193_.next()? {
            let [t196_, t197_] = p::unpack::<2>(&t194_)?;
            old_param = t196_;
            old_value = t197_;
            append_param = __k(9);
            if p::eq(
                &p::call_method(&old_param, S::lower, Args::default())?,
                &p::call_method(&param, S::lower, Args::default())?,
            )? {
                append_param = _formatparam(param.clone(), value.clone(), requote.clone())?;
            } else {
                append_param = _formatparam(old_param.clone(), old_value.clone(), requote.clone())?;
            }
            if !p::truthy(&ctype)? {
                ctype = append_param.clone();
            } else {
                ctype = p::call_method(
                    &__g(3)?,
                    S::join,
                    Args::from([Val::list(vec![ctype.clone(), append_param.clone()])]),
                )?;
            }
        }
    }
    if p::ne(&ctype, &p::call_method(&self_, S::get, Args::from([header.clone()]))?)? {
        if p::truthy(&replace)? {
            p::call_method(&self_, S::replace_header, Args::from([header.clone(), ctype.clone()]))?;
        } else {
            p::delitem(&self_, &header.clone())?;
            let t198_ = ctype.clone();
            p::setitem(&self_, &header, t198_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_param_192__v(a: &mut [Val]) -> R {
    Message_set_param_192(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
    )
}
static Message_set_param_192__D: p::FnDef = p::FnDef {
    name: "set_param",
    qualname: "Message.set_param",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::param, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::header, p::Kind::Normal),
        (S::requote, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::language, p::Kind::Normal),
        (S::replace, p::Kind::Normal),
    ],
};
pub fn Message_del_param_199(mut self_: Val, mut param: Val, mut header: Val, mut requote: Val) -> R {
    let mut new_ctype = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut v = Val::Unbound;
    if !p::contains(&self_, &header)? {
        return Ok(Val::None);
    }
    new_ctype = __k(9);
    let mut it200_ = p::iter(&p::call_method(
        &self_,
        S::get_params,
        Args::default().with(S::header, header.clone()).with(S::unquote, requote.clone()),
    )?)?;
    'l202_: while let Some(t201_) = it200_.next()? {
        let [t203_, t204_] = p::unpack::<2>(&t201_)?;
        p_ = t203_;
        v = t204_;
        if p::ne(&p::call_method(&p_, S::lower, Args::default())?, &p::call_method(&param, S::lower, Args::default())?)?
        {
            if !p::truthy(&new_ctype)? {
                new_ctype = _formatparam(p_.clone(), v.clone(), requote.clone())?;
            } else {
                new_ctype = p::call_method(
                    &__g(3)?,
                    S::join,
                    Args::from([Val::list(vec![
                        new_ctype.clone(),
                        _formatparam(p_.clone(), v.clone(), requote.clone())?,
                    ])]),
                )?;
            }
        }
    }
    if p::ne(&new_ctype, &p::call_method(&self_, S::get, Args::from([header.clone()]))?)? {
        p::delitem(&self_, &header.clone())?;
        let t205_ = new_ctype.clone();
        p::setitem(&self_, &header, t205_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_del_param_199__v(a: &mut [Val]) -> R {
    Message_del_param_199(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Message_del_param_199__D: p::FnDef = p::FnDef {
    name: "del_param",
    qualname: "Message.del_param",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::param, p::Kind::Normal),
        (S::header, p::Kind::Normal),
        (S::requote, p::Kind::Normal),
    ],
};
pub fn Message_set_type_206(mut self_: Val, mut r#type: Val, mut header: Val, mut requote: Val) -> R {
    let mut params = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut v = Val::Unbound;
    if !p::eq(&p::call_method(&r#type, S::count, Args::from([__k(41)]))?, 1i64)? {
        {
            let e = p::raised(__k(42));
            return Err(e);
        }
    }
    if p::eq_str(&p::call_method(&header, S::lower, Args::default())?, "content-type")? {
        p::delitem(&self_, &__k(43))?;
        let t207_ = __k(34);
        p::setitem(&self_, &__k(33), t207_)?;
    }
    if !p::contains(&self_, &header)? {
        let t208_ = r#type.clone();
        p::setitem(&self_, &header, t208_)?;
        return Ok(Val::None);
    }
    params = p::call_method(
        &self_,
        S::get_params,
        Args::default().with(S::header, header.clone()).with(S::unquote, requote.clone()),
    )?;
    p::delitem(&self_, &header.clone())?;
    let t209_ = r#type.clone();
    p::setitem(&self_, &header, t209_)?;
    let mut it210_ = p::iter(&p::slice(&params, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    'l212_: while let Some(t211_) = it210_.next()? {
        let [t213_, t214_] = p::unpack::<2>(&t211_)?;
        p_ = t213_;
        v = t214_;
        p::call_method(&self_, S::set_param, Args::from([p_.clone(), v.clone(), header.clone(), requote.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_type_206__v(a: &mut [Val]) -> R {
    Message_set_type_206(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Message_set_type_206__D: p::FnDef = p::FnDef {
    name: "set_type",
    qualname: "Message.set_type",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::r#type, p::Kind::Normal),
        (S::header, p::Kind::Normal),
        (S::requote, p::Kind::Normal),
    ],
};
pub fn Message_get_filename_215(mut self_: Val, mut failobj: Val) -> R {
    let mut missing = Val::Unbound;
    let mut filename = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    filename = p::call_method(&self_, S::get_param, Args::from([__k(44), missing.clone(), __k(45)]))?;
    if p::same(&filename, &missing) {
        filename = p::call_method(&self_, S::get_param, Args::from([__k(46), missing.clone(), __k(40)]))?;
    }
    if p::same(&filename, &missing) {
        return Ok(failobj.clone());
    }
    return Ok(p::call_method(
        &crate::email::utils::collapse_rfc2231_value(filename.clone(), __k(29), __k(47))?,
        S::strip,
        Args::default(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_filename_215__v(a: &mut [Val]) -> R {
    Message_get_filename_215(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_get_filename_215__D: p::FnDef = p::FnDef {
    name: "get_filename",
    qualname: "Message.get_filename",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_get_boundary_216(mut self_: Val, mut failobj: Val) -> R {
    let mut missing = Val::Unbound;
    let mut boundary = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    boundary = p::call_method(&self_, S::get_param, Args::from([__k(48), missing.clone()]))?;
    if p::same(&boundary, &missing) {
        return Ok(failobj.clone());
    }
    return Ok(p::call_method(
        &crate::email::utils::collapse_rfc2231_value(boundary.clone(), __k(29), __k(47))?,
        S::rstrip,
        Args::default(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_boundary_216__v(a: &mut [Val]) -> R {
    Message_get_boundary_216(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_get_boundary_216__D: p::FnDef = p::FnDef {
    name: "get_boundary",
    qualname: "Message.get_boundary",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_set_boundary_217(mut self_: Val, mut boundary: Val) -> R {
    let mut missing = Val::Unbound;
    let mut params = Val::Unbound;
    let mut newparams = Val::Unbound;
    let mut foundp = Val::Unbound;
    let mut pk = Val::Unbound;
    let mut pv = Val::Unbound;
    let mut newheaders = Val::Unbound;
    let mut h = Val::Unbound;
    let mut v = Val::Unbound;
    let mut parts = Val::Unbound;
    let mut k = Val::Unbound;
    let mut val = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    params = p::call_method(&self_, S::_get_params_preserve, Args::from([missing.clone(), __k(40)]))?;
    if p::same(&params, &missing) {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(49)]))?);
            return Err(e);
        }
    }
    newparams = Val::list(vec![]);
    foundp = Val::Bool(false);
    let mut it218_ = p::iter(&params)?;
    'l220_: while let Some(t219_) = it218_.next()? {
        let [t221_, t222_] = p::unpack::<2>(&t219_)?;
        pk = t221_;
        pv = t222_;
        if p::eq_str(&p::call_method(&pk, S::lower, Args::default())?, "boundary")? {
            p::call_method(
                &newparams,
                S::append,
                Args::from([Val::tuple([__k(48), p::modulo(&__k(50), &boundary)?])]),
            )?;
            foundp = Val::Bool(true);
        } else {
            p::call_method(&newparams, S::append, Args::from([Val::tuple([pk.clone(), pv.clone()])]))?;
        }
    }
    if !p::truthy(&foundp)? {
        p::call_method(&newparams, S::append, Args::from([Val::tuple([__k(48), p::modulo(&__k(50), &boundary)?])]))?;
    }
    newheaders = Val::list(vec![]);
    let mut it223_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l225_: while let Some(t224_) = it223_.next()? {
        let [t226_, t227_] = p::unpack::<2>(&t224_)?;
        h = t226_;
        v = t227_;
        if p::eq_str(&p::call_method(&h, S::lower, Args::default())?, "content-type")? {
            parts = Val::list(vec![]);
            let mut it228_ = p::iter(&newparams)?;
            'l230_: while let Some(t229_) = it228_.next()? {
                let [t231_, t232_] = p::unpack::<2>(&t229_)?;
                k = t231_;
                v = t232_;
                if p::eq_str(&v, "")? {
                    p::call_method(&parts, S::append, Args::from([k.clone()]))?;
                } else {
                    p::call_method(
                        &parts,
                        S::append,
                        Args::from([p::modulo(&__k(6), &Val::tuple([k.clone(), v.clone()]))?]),
                    )?;
                }
            }
            val = p::call_method(&__g(3)?, S::join, Args::from([parts.clone()]))?;
            p::call_method(
                &newheaders,
                S::append,
                Args::from([p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::header_store_parse,
                    Args::from([h.clone(), val.clone()]),
                )?]),
            )?;
        } else {
            p::call_method(&newheaders, S::append, Args::from([Val::tuple([h.clone(), v.clone()])]))?;
        }
    }
    let t233_ = newheaders.clone();
    p::set_attr(&self_, S::_headers, t233_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_set_boundary_217__v(a: &mut [Val]) -> R {
    Message_set_boundary_217(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_set_boundary_217__D: p::FnDef = p::FnDef {
    name: "set_boundary",
    qualname: "Message.set_boundary",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::boundary, p::Kind::Normal)],
};
pub fn Message_get_content_charset_234(mut self_: Val, mut failobj: Val) -> R {
    let mut missing = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut pcharset = Val::Unbound;
    let mut as_bytes = Val::Unbound;
    missing = p::construct(T::Object, Args::default())?;
    charset = p::call_method(&self_, S::get_param, Args::from([__k(32), missing.clone()]))?;
    if p::same(&charset, &missing) {
        return Ok(failobj.clone());
    }
    if p::is_a(&charset, T::Tuple) {
        pcharset = {
            let t235_ = p::at(&charset, 0i64)?;
            if !p::truthy(&t235_)? { __k(47) } else { t235_ }
        };
        let r237_: R<()> = 'try236_: {
            as_bytes = p::t!('try236_, p::call_method(&p::t!('try236_, p::at(&charset, 2i64)), S::encode, Args::from([__k(30)])));
            charset = p::t!('try236_, p::construct(T::Str, Args::from([as_bytes.clone(), pcharset.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r237_ {
            Ok(()) => {}
            Err(e238_) => {
                if (e238_.is(T::LookupError) || e238_.is(T::UnicodeError)) {
                    charset = p::at(&charset, 2i64)?;
                } else {
                    return Err(e238_);
                }
            }
        }
    }
    let r240_: R<()> = 'try239_: {
        p::t!('try239_, p::call_method(&charset, S::encode, Args::from([__k(47)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r240_ {
        Ok(()) => {}
        Err(e241_) => {
            if e241_.is(T::UnicodeError) {
                return Ok(failobj.clone());
            } else {
                return Err(e241_);
            }
        }
    }
    return Ok(p::call_method(&charset, S::lower, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_content_charset_234__v(a: &mut [Val]) -> R {
    Message_get_content_charset_234(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_get_content_charset_234__D: p::FnDef = p::FnDef {
    name: "get_content_charset",
    qualname: "Message.get_content_charset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_get_charsets_242(mut self_: Val, mut failobj: Val) -> R {
    return Ok({
        let mut v243_: Vec<Val> = vec![];
        let mut it244_ = p::iter(&p::call_method(&self_, S::walk, Args::default())?)?;
        while let Some(t245_) = it244_.next()? {
            let mut part = Val::Unbound;
            part = t245_;
            v243_.push(p::call_method(&part, S::get_content_charset, Args::from([failobj.clone()]))?);
        }
        Val::list(v243_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_charsets_242__v(a: &mut [Val]) -> R {
    Message_get_charsets_242(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Message_get_charsets_242__D: p::FnDef = p::FnDef {
    name: "get_charsets",
    qualname: "Message.get_charsets",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::failobj, p::Kind::Normal)],
};
pub fn Message_get_content_disposition_246(mut self_: Val) -> R {
    let mut value = Val::Unbound;
    let mut c_d = Val::Unbound;
    value = p::call_method(&self_, S::get, Args::from([__k(45)]))?;
    if value.is_none() {
        return Ok(Val::None);
    }
    c_d = p::call_method(&p::at(&_splitparam(value.clone())?, 0i64)?, S::lower, Args::default())?;
    return Ok(c_d.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Message_get_content_disposition_246__v(a: &mut [Val]) -> R {
    Message_get_content_disposition_246(std::mem::take(&mut a[0]))
}
static Message_get_content_disposition_246__D: p::FnDef = p::FnDef {
    name: "get_content_disposition",
    qualname: "Message.get_content_disposition",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEPart___init___247(mut self_: Val, mut policy: Val) -> R {
    if policy.is_none() {
        crate::email::__init()?;
        crate::email::policy::__init()?;
        policy = crate::email::policy::g__default()?;
    }
    p::super_call(&__g(6)?, &self_, S::__init__, Args::from([policy.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart___init___247__v(a: &mut [Val]) -> R {
    MIMEPart___init___247(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMEPart___init___247__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEPart.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::policy, p::Kind::Normal)],
};
pub fn MIMEPart_as_string_248(mut self_: Val, mut unixfrom: Val, mut maxheaderlen: Val, mut policy: Val) -> R {
    policy = (if policy.is_none() { p::attr(&self_, S::policy)? } else { policy.clone() });
    if maxheaderlen.is_none() {
        maxheaderlen = p::attr(&policy, S::max_line_length)?;
    }
    return Ok(p::super_call(
        &__g(6)?,
        &self_,
        S::as_string,
        Args::from([unixfrom.clone(), maxheaderlen.clone(), policy.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_as_string_248__v(a: &mut [Val]) -> R {
    MIMEPart_as_string_248(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static MIMEPart_as_string_248__D: p::FnDef = p::FnDef {
    name: "as_string",
    qualname: "MIMEPart.as_string",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::unixfrom, p::Kind::Normal),
        (S::maxheaderlen, p::Kind::Normal),
        (S::policy, p::Kind::Normal),
    ],
};
pub fn MIMEPart___str___249(mut self_: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::as_string,
        Args::default().with(
            S::policy,
            p::call_method(&p::attr(&self_, S::policy)?, S::clone, Args::default().with(S::utf8, Val::Bool(true)))?,
        ),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart___str___249__v(a: &mut [Val]) -> R {
    MIMEPart___str___249(std::mem::take(&mut a[0]))
}
static MIMEPart___str___249__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "MIMEPart.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn MIMEPart_is_attachment_250(mut self_: Val) -> R {
    let mut c_d = Val::Unbound;
    c_d = p::call_method(&self_, S::get, Args::from([__k(45)]))?;
    return Ok((if c_d.is_none() {
        Val::Bool(false)
    } else {
        p::eq_v(&p::attr(&c_d, S::content_disposition)?, &__k(51))?
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_is_attachment_250__v(a: &mut [Val]) -> R {
    MIMEPart_is_attachment_250(std::mem::take(&mut a[0]))
}
static MIMEPart_is_attachment_250__D: p::FnDef = p::FnDef {
    name: "is_attachment",
    qualname: "MIMEPart.is_attachment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEPart__find_body_251(mut self_: Val, mut part: Val, mut preferencelist: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut maintype = Val::Unbound;
        let mut subtype = Val::Unbound;
        let mut subpart = Val::Unbound;
        let mut candidate = Val::Unbound;
        let mut start = Val::Unbound;
        let mut subparts = Val::Unbound;
        if p::truthy(&p::call_method(&part, S::is_attachment, Args::default())?)? {
            return Ok(Val::None);
        }
        let t252_ = p::call_method(
            &p::call_method(&part, S::get_content_type, Args::default())?,
            S::split,
            Args::from([__k(41)]),
        )?;
        let [t253_, t254_] = p::unpack::<2>(&t252_)?;
        maintype = t253_;
        subtype = t254_;
        if p::eq_str(&maintype, "text")? {
            if p::contains(&preferencelist, &subtype)? {
                y__.give(Val::tuple([
                    p::call_method(&preferencelist, S::index, Args::from([subtype.clone()]))?,
                    part.clone(),
                ]))
                .await?;
            }
            return Ok(Val::None);
        }
        if (!p::eq_str(&maintype, "multipart")?
            || !p::truthy(&p::call_method(&self_, S::is_multipart, Args::default())?)?)
        {
            return Ok(Val::None);
        }
        if !p::eq_str(&subtype, "related")? {
            let mut it255_ = p::iter(&p::call_method(&part, S::iter_parts, Args::default())?)?;
            'l257_: while let Some(t256_) = it255_.next()? {
                subpart = t256_;
                y__.from(&p::call_method(
                    &self_,
                    S::_find_body,
                    Args::from([subpart.clone(), preferencelist.clone()]),
                )?)
                .await?;
            }
            return Ok(Val::None);
        }
        if p::contains(&preferencelist, &__k(52))? {
            y__.give(Val::tuple([p::call_method(&preferencelist, S::index, Args::from([__k(52)]))?, part.clone()]))
                .await?;
        }
        candidate = Val::None;
        start = p::call_method(&part, S::get_param, Args::from([__k(53)]))?;
        if p::truthy(&start)? {
            let mut it258_ = p::iter(&p::call_method(&part, S::iter_parts, Args::default())?)?;
            'l260_: while let Some(t259_) = it258_.next()? {
                subpart = t259_;
                if p::eq(&p::getitem(&subpart, &__k(54))?, &start)? {
                    candidate = subpart.clone();
                    break 'l260_;
                }
            }
        }
        if candidate.is_none() {
            subparts = p::call_method(&part, S::get_payload, Args::default())?;
            candidate = (if p::truthy(&subparts)? { p::at(&subparts, 0i64)? } else { Val::None });
        }
        if !candidate.is_none() {
            y__.from(&p::call_method(&self_, S::_find_body, Args::from([candidate.clone(), preferencelist.clone()]))?)
                .await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn MIMEPart__find_body_251__v(a: &mut [Val]) -> R {
    MIMEPart__find_body_251(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEPart__find_body_251__D: p::FnDef = p::FnDef {
    name: "_find_body",
    qualname: "MIMEPart._find_body",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::part, p::Kind::Normal), (S::preferencelist, p::Kind::Normal)],
};
pub fn MIMEPart_get_body_261(mut self_: Val, mut preferencelist: Val) -> R {
    let mut best_prio = Val::Unbound;
    let mut body = Val::Unbound;
    let mut prio = Val::Unbound;
    let mut part = Val::Unbound;
    best_prio = Val::Int(p::len(&preferencelist)?);
    body = Val::None;
    let mut it262_ =
        p::iter(&p::call_method(&self_, S::_find_body, Args::from([self_.clone(), preferencelist.clone()]))?)?;
    'l264_: while let Some(t263_) = it262_.next()? {
        let [t265_, t266_] = p::unpack::<2>(&t263_)?;
        prio = t265_;
        part = t266_;
        if p::lt(&prio, &best_prio)? {
            best_prio = prio.clone();
            body = part.clone();
            if p::eq(&prio, 0i64)? {
                break 'l264_;
            }
        }
    }
    return Ok(body.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_get_body_261__v(a: &mut [Val]) -> R {
    MIMEPart_get_body_261(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMEPart_get_body_261__D: p::FnDef = p::FnDef {
    name: "get_body",
    qualname: "MIMEPart.get_body",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::preferencelist, p::Kind::Normal)],
};
pub fn MIMEPart_iter_attachments_267(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut maintype = Val::Unbound;
        let mut subtype = Val::Unbound;
        let mut payload = Val::Unbound;
        let mut parts = Val::Unbound;
        let mut start = Val::Unbound;
        let mut found = Val::Unbound;
        let mut attachments = Val::Unbound;
        let mut part = Val::Unbound;
        let mut seen = Val::Unbound;
        let t268_ = p::call_method(
            &p::call_method(&self_, S::get_content_type, Args::default())?,
            S::split,
            Args::from([__k(41)]),
        )?;
        let [t269_, t270_] = p::unpack::<2>(&t268_)?;
        maintype = t269_;
        subtype = t270_;
        if (!p::eq_str(&maintype, "multipart")? || p::eq_str(&subtype, "alternative")?) {
            return Ok(Val::None);
        }
        payload = p::call_method(&self_, S::get_payload, Args::default())?;
        let r272_: R<()> = 'try271_: {
            parts = p::t!('try271_, p::call_method(&payload, S::copy, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r272_ {
            Ok(()) => {}
            Err(e273_) => {
                if e273_.is(T::AttributeError) {
                    return Ok(Val::None);
                } else {
                    return Err(e273_);
                }
            }
        }
        if (p::eq_str(&maintype, "multipart")? && p::eq_str(&subtype, "related")?) {
            start = p::call_method(&self_, S::get_param, Args::from([__k(53)]))?;
            if p::truthy(&start)? {
                found = Val::Bool(false);
                attachments = Val::list(vec![]);
                let mut it274_ = p::iter(&parts)?;
                'l276_: while let Some(t275_) = it274_.next()? {
                    part = t275_;
                    if p::eq(&p::call_method(&part, S::get, Args::from([__k(54)]))?, &start)? {
                        found = Val::Bool(true);
                    } else {
                        p::call_method(&attachments, S::append, Args::from([part.clone()]))?;
                    }
                }
                if p::truthy(&found)? {
                    y__.from(&attachments).await?;
                    return Ok(Val::None);
                }
            }
            p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?;
            y__.from(&parts).await?;
            return Ok(Val::None);
        }
        seen = Val::list(vec![]);
        let mut it277_ = p::iter(&parts)?;
        'l279_: while let Some(t278_) = it277_.next()? {
            part = t278_;
            let t280_ = p::call_method(
                &p::call_method(&part, S::get_content_type, Args::default())?,
                S::split,
                Args::from([__k(41)]),
            )?;
            let [t281_, t282_] = p::unpack::<2>(&t280_)?;
            maintype = t281_;
            subtype = t282_;
            if (p::contains(&p::attr(&self_, S::_body_types)?, &Val::tuple([maintype.clone(), subtype.clone()]))?
                && !p::truthy(&p::call_method(&part, S::is_attachment, Args::default())?)?
                && !p::contains(&seen, &subtype)?)
            {
                p::call_method(&seen, S::append, Args::from([subtype.clone()]))?;
                continue 'l279_;
            }
            y__.give(part.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn MIMEPart_iter_attachments_267__v(a: &mut [Val]) -> R {
    MIMEPart_iter_attachments_267(std::mem::take(&mut a[0]))
}
static MIMEPart_iter_attachments_267__D: p::FnDef = p::FnDef {
    name: "iter_attachments",
    qualname: "MIMEPart.iter_attachments",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEPart_iter_parts_283(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        if p::truthy(&p::call_method(&self_, S::is_multipart, Args::default())?)? {
            y__.from(&p::call_method(&self_, S::get_payload, Args::default())?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn MIMEPart_iter_parts_283__v(a: &mut [Val]) -> R {
    MIMEPart_iter_parts_283(std::mem::take(&mut a[0]))
}
static MIMEPart_iter_parts_283__D: p::FnDef = p::FnDef {
    name: "iter_parts",
    qualname: "MIMEPart.iter_parts",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEPart_get_content_284(mut self_: Val, mut args: Val, mut content_manager: Val, mut kw: Val) -> R {
    if content_manager.is_none() {
        content_manager = p::attr(&p::attr(&self_, S::policy)?, S::content_manager)?;
    }
    return Ok(p::call_method(&content_manager, S::get_content, {
        let mut a285_ = Args::default();
        a285_.push(self_.clone());
        a285_.extend(&args)?;
        a285_.extend_kw(&kw)?;
        a285_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_get_content_284__v(a: &mut [Val]) -> R {
    MIMEPart_get_content_284(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static MIMEPart_get_content_284__D: p::FnDef = p::FnDef {
    name: "get_content",
    qualname: "MIMEPart.get_content",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::content_manager, p::Kind::KeywordOnly),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn MIMEPart_set_content_286(mut self_: Val, mut args: Val, mut content_manager: Val, mut kw: Val) -> R {
    if content_manager.is_none() {
        content_manager = p::attr(&p::attr(&self_, S::policy)?, S::content_manager)?;
    }
    p::call_method(&content_manager, S::set_content, {
        let mut a287_ = Args::default();
        a287_.push(self_.clone());
        a287_.extend(&args)?;
        a287_.extend_kw(&kw)?;
        a287_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_set_content_286__v(a: &mut [Val]) -> R {
    MIMEPart_set_content_286(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static MIMEPart_set_content_286__D: p::FnDef = p::FnDef {
    name: "set_content",
    qualname: "MIMEPart.set_content",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::content_manager, p::Kind::KeywordOnly),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn MIMEPart__make_multipart_288(
    mut self_: Val,
    mut subtype: Val,
    mut disallowed_subtypes: Val,
    mut boundary: Val,
) -> R {
    let mut existing_subtype = Val::Unbound;
    let mut keep_headers = Val::Unbound;
    let mut part_headers = Val::Unbound;
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let mut part = Val::Unbound;
    if p::eq_str(&p::call_method(&self_, S::get_content_maintype, Args::default())?, "multipart")? {
        existing_subtype = p::call_method(&self_, S::get_content_subtype, Args::default())?;
        disallowed_subtypes = p::add(&disallowed_subtypes, &Val::tuple([subtype.clone()]))?;
        if p::contains(&disallowed_subtypes, &existing_subtype)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::call_method(
                        &__k(57),
                        S::format,
                        Args::from([existing_subtype.clone(), subtype.clone()]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    keep_headers = Val::list(vec![]);
    part_headers = Val::list(vec![]);
    let mut it289_ = p::iter(&p::attr(&self_, S::_headers)?)?;
    'l291_: while let Some(t290_) = it289_.next()? {
        let [t292_, t293_] = p::unpack::<2>(&t290_)?;
        name = t292_;
        value = t293_;
        if p::truthy(&p::call_method(
            &p::call_method(&name, S::lower, Args::default())?,
            S::startswith,
            Args::from([__k(58)]),
        )?)? {
            p::call_method(&part_headers, S::append, Args::from([Val::tuple([name.clone(), value.clone()])]))?;
        } else {
            p::call_method(&keep_headers, S::append, Args::from([Val::tuple([name.clone(), value.clone()])]))?;
        }
    }
    if p::truthy(&part_headers)? {
        part = p::call(&Val::Class(p::class_of(&self_)), Args::default().with(S::policy, p::attr(&self_, S::policy)?))?;
        let t294_ = part_headers.clone();
        p::set_attr(&part, S::_headers, t294_)?;
        let t295_ = p::attr(&self_, S::_payload)?;
        p::set_attr(&part, S::_payload, t295_)?;
        let t296_ = Val::list(vec![part.clone()]);
        p::set_attr(&self_, S::_payload, t296_)?;
    } else {
        let t297_ = Val::list(vec![]);
        p::set_attr(&self_, S::_payload, t297_)?;
    }
    let t298_ = keep_headers.clone();
    p::set_attr(&self_, S::_headers, t298_)?;
    let t299_ = p::add(&__k(59), &subtype)?;
    p::setitem(&self_, &__k(35), t299_)?;
    if !boundary.is_none() {
        p::call_method(&self_, S::set_param, Args::from([__k(48), boundary.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart__make_multipart_288__v(a: &mut [Val]) -> R {
    MIMEPart__make_multipart_288(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static MIMEPart__make_multipart_288__D: p::FnDef = p::FnDef {
    name: "_make_multipart",
    qualname: "MIMEPart._make_multipart",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::subtype, p::Kind::Normal),
        (S::disallowed_subtypes, p::Kind::Normal),
        (S::boundary, p::Kind::Normal),
    ],
};
pub fn MIMEPart_make_related_300(mut self_: Val, mut boundary: Val) -> R {
    p::call_method(&self_, S::_make_multipart, Args::from([__k(52), __k(60), boundary.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_make_related_300__v(a: &mut [Val]) -> R {
    MIMEPart_make_related_300(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMEPart_make_related_300__D: p::FnDef = p::FnDef {
    name: "make_related",
    qualname: "MIMEPart.make_related",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::boundary, p::Kind::Normal)],
};
pub fn MIMEPart_make_alternative_301(mut self_: Val, mut boundary: Val) -> R {
    p::call_method(&self_, S::_make_multipart, Args::from([__k(61), __k(62), boundary.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_make_alternative_301__v(a: &mut [Val]) -> R {
    MIMEPart_make_alternative_301(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMEPart_make_alternative_301__D: p::FnDef = p::FnDef {
    name: "make_alternative",
    qualname: "MIMEPart.make_alternative",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::boundary, p::Kind::Normal)],
};
pub fn MIMEPart_make_mixed_302(mut self_: Val, mut boundary: Val) -> R {
    p::call_method(&self_, S::_make_multipart, Args::from([__k(63), __k(64), boundary.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_make_mixed_302__v(a: &mut [Val]) -> R {
    MIMEPart_make_mixed_302(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMEPart_make_mixed_302__D: p::FnDef = p::FnDef {
    name: "make_mixed",
    qualname: "MIMEPart.make_mixed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::boundary, p::Kind::Normal)],
};
pub fn MIMEPart__add_multipart_303(mut self_: Val, mut _subtype: Val, mut args: Val, mut _disp: Val, mut kw: Val) -> R {
    let mut part = Val::Unbound;
    if (!p::eq_str(&p::call_method(&self_, S::get_content_maintype, Args::default())?, "multipart")?
        || p::ne(&p::call_method(&self_, S::get_content_subtype, Args::default())?, &_subtype)?)
    {
        p::call(&p::builtins::getattr(Args::from([self_.clone(), p::add(&__k(65), &_subtype)?]))?, Args::default())?;
    }
    part = p::call(&Val::Class(p::class_of(&self_)), Args::default().with(S::policy, p::attr(&self_, S::policy)?))?;
    p::call_method(&part, S::set_content, {
        let mut a304_ = Args::default();
        a304_.extend(&args)?;
        a304_.extend_kw(&kw)?;
        a304_
    })?;
    if (p::truthy(&_disp)? && !p::contains(&part, &__k(45))?) {
        let t305_ = _disp.clone();
        p::setitem(&part, &__k(66), t305_)?;
    }
    p::call_method(&self_, S::attach, Args::from([part.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart__add_multipart_303__v(a: &mut [Val]) -> R {
    MIMEPart__add_multipart_303(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static MIMEPart__add_multipart_303__D: p::FnDef = p::FnDef {
    name: "_add_multipart",
    qualname: "MIMEPart._add_multipart",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::_disp, p::Kind::KeywordOnly),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn MIMEPart_add_related_306(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::call_method(&self_, S::_add_multipart, {
        let mut a307_ = Args::default();
        a307_.push(__k(52));
        a307_.extend(&args)?;
        a307_ = a307_.with(S::_disp, __k(67));
        a307_.extend_kw(&kw)?;
        a307_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_add_related_306__v(a: &mut [Val]) -> R {
    MIMEPart_add_related_306(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEPart_add_related_306__D: p::FnDef = p::FnDef {
    name: "add_related",
    qualname: "MIMEPart.add_related",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn MIMEPart_add_alternative_308(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::call_method(&self_, S::_add_multipart, {
        let mut a309_ = Args::default();
        a309_.push(__k(61));
        a309_.extend(&args)?;
        a309_.extend_kw(&kw)?;
        a309_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_add_alternative_308__v(a: &mut [Val]) -> R {
    MIMEPart_add_alternative_308(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEPart_add_alternative_308__D: p::FnDef = p::FnDef {
    name: "add_alternative",
    qualname: "MIMEPart.add_alternative",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn MIMEPart_add_attachment_310(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::call_method(&self_, S::_add_multipart, {
        let mut a311_ = Args::default();
        a311_.push(__k(63));
        a311_.extend(&args)?;
        a311_ = a311_.with(S::_disp, __k(51));
        a311_.extend_kw(&kw)?;
        a311_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_add_attachment_310__v(a: &mut [Val]) -> R {
    MIMEPart_add_attachment_310(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEPart_add_attachment_310__D: p::FnDef = p::FnDef {
    name: "add_attachment",
    qualname: "MIMEPart.add_attachment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn MIMEPart_clear_312(mut self_: Val) -> R {
    let t313_ = Val::list(vec![]);
    p::set_attr(&self_, S::_headers, t313_)?;
    let t314_ = Val::None;
    p::set_attr(&self_, S::_payload, t314_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_clear_312__v(a: &mut [Val]) -> R {
    MIMEPart_clear_312(std::mem::take(&mut a[0]))
}
static MIMEPart_clear_312__D: p::FnDef =
    p::FnDef { name: "clear", qualname: "MIMEPart.clear", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn MIMEPart_clear_content_315(mut self_: Val) -> R {
    let t316_ = {
        let mut v317_: Vec<Val> = vec![];
        let mut it318_ = p::iter(&p::attr(&self_, S::_headers)?)?;
        while let Some(t319_) = it318_.next()? {
            let mut n = Val::Unbound;
            let mut v = Val::Unbound;
            let [t320_, t321_] = p::unpack::<2>(&t319_)?;
            n = t320_;
            v = t321_;
            if !!p::truthy(&p::call_method(
                &p::call_method(&n, S::lower, Args::default())?,
                S::startswith,
                Args::from([__k(58)]),
            )?)? {
                continue;
            }
            v317_.push(Val::tuple([n.clone(), v.clone()]));
        }
        Val::list(v317_)
    };
    p::set_attr(&self_, S::_headers, t316_)?;
    let t322_ = Val::None;
    p::set_attr(&self_, S::_payload, t322_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEPart_clear_content_315__v(a: &mut [Val]) -> R {
    MIMEPart_clear_content_315(std::mem::take(&mut a[0]))
}
static MIMEPart_clear_content_315__D: p::FnDef = p::FnDef {
    name: "clear_content",
    qualname: "MIMEPart.clear_content",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn EmailMessage_set_content_323(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::super_call(&__g(7)?, &self_, S::set_content, {
        let mut a324_ = Args::default();
        a324_.extend(&args)?;
        a324_.extend_kw(&kw)?;
        a324_
    })?;
    if !p::contains(&self_, &__k(33))? {
        let t325_ = __k(34);
        p::setitem(&self_, &__k(33), t325_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailMessage_set_content_323__v(a: &mut [Val]) -> R {
    EmailMessage_set_content_323(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static EmailMessage_set_content_323__D: p::FnDef = p::FnDef {
    name: "set_content",
    qualname: "EmailMessage.set_content",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
