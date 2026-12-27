//! `xml.etree.ElementTree`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "xml.etree.ElementTree";
fn __part0() -> R<()> {
    __set(
        0,
        Val::list(vec![
            __k(0),
            __k(1),
            __k(2),
            __k(3),
            __k(4),
            __k(5),
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            __k(12),
            __k(13),
            __k(14),
            __k(15),
            __k(16),
            __k(17),
            __k(18),
            __k(19),
            __k(20),
            __k(21),
            __k(22),
            __k(23),
            __k(24),
            __k(25),
        ]),
    );
    __set(1, __k(26));
    crate::xml::__init()?;
    crate::xml::etree::__init()?;
    crate::xml::etree::ElementPath::__init()?;
    __set(2, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("ParseError", "ParseError", __NAME, vec![__k(27)], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::tag, Val::None);
        ns.set(S::attrib, Val::None);
        ns.set(S::text, Val::None);
        ns.set(S::tail, Val::None);
        ns.set(
            S::__init__,
            p::Func::plain(
                &Element___init___1__D,
                Element___init___1__v,
                vec![Val::Unbound, Val::Unbound, Val::dict(Default::default()), Val::Unbound],
            ),
        );
        ns.set(S::__repr__, p::Func::plain(&Element___repr___6__D, Element___repr___6__v, vec![]));
        ns.set(S::makeelement, p::Func::plain(&Element_makeelement_7__D, Element_makeelement_7__v, vec![]));
        ns.set(S::__copy__, p::Func::plain(&Element___copy___8__D, Element___copy___8__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&Element___len___12__D, Element___len___12__v, vec![]));
        ns.set(S::__bool__, p::Func::plain(&Element___bool___13__D, Element___bool___13__v, vec![]));
        ns.set(S::__getitem__, p::Func::plain(&Element___getitem___14__D, Element___getitem___14__v, vec![]));
        ns.set(S::__setitem__, p::Func::plain(&Element___setitem___15__D, Element___setitem___15__v, vec![]));
        ns.set(S::__delitem__, p::Func::plain(&Element___delitem___20__D, Element___delitem___20__v, vec![]));
        ns.set(S::append, p::Func::plain(&Element_append_21__D, Element_append_21__v, vec![]));
        ns.set(S::extend, p::Func::plain(&Element_extend_22__D, Element_extend_22__v, vec![]));
        ns.set(S::insert, p::Func::plain(&Element_insert_26__D, Element_insert_26__v, vec![]));
        ns.set(
            S::_assert_is_element,
            p::Func::plain(&Element__assert_is_element_27__D, Element__assert_is_element_27__v, vec![]),
        );
        ns.set(S::remove, p::Func::plain(&Element_remove_28__D, Element_remove_28__v, vec![]));
        ns.set(
            S::find,
            p::Func::plain(&Element_find_29__D, Element_find_29__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::findtext,
            p::Func::plain(
                &Element_findtext_30__D,
                Element_findtext_30__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::findall,
            p::Func::plain(&Element_findall_31__D, Element_findall_31__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::iterfind,
            p::Func::plain(
                &Element_iterfind_32__D,
                Element_iterfind_32__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::clear, p::Func::plain(&Element_clear_33__D, Element_clear_33__v, vec![]));
        ns.set(
            S::get,
            p::Func::plain(&Element_get_36__D, Element_get_36__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(S::set, p::Func::plain(&Element_set_37__D, Element_set_37__v, vec![]));
        ns.set(S::keys, p::Func::plain(&Element_keys_39__D, Element_keys_39__v, vec![]));
        ns.set(S::items, p::Func::plain(&Element_items_40__D, Element_items_40__v, vec![]));
        ns.set(S::iter, p::Func::plain(&Element_iter_41__D, Element_iter_41__v, vec![Val::Unbound, Val::None]));
        ns.set(S::itertext, p::Func::plain(&Element_itertext_45__D, Element_itertext_45__v, vec![]));
        let made = p::build_class("Element", "Element", __NAME, vec![], ns)?;
        made
    });
    __set(20, Val::dict(Default::default()));
    __set(4, ProcessingInstruction__f());
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&QName___init___53__D, QName___init___53__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(S::__str__, p::Func::plain(&QName___str___55__D, QName___str___55__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&QName___repr___56__D, QName___repr___56__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&QName___hash___57__D, QName___hash___57__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&QName___le___58__D, QName___le___58__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&QName___lt___59__D, QName___lt___59__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&QName___ge___60__D, QName___ge___60__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&QName___gt___61__D, QName___gt___61__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&QName___eq___62__D, QName___eq___62__v, vec![]));
        let made = p::build_class("QName", "QName", __NAME, vec![], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &ElementTree___init___63__D,
                ElementTree___init___63__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(S::getroot, p::Func::plain(&ElementTree_getroot_65__D, ElementTree_getroot_65__v, vec![]));
        ns.set(S::_setroot, p::Func::plain(&ElementTree__setroot_66__D, ElementTree__setroot_66__v, vec![]));
        ns.set(
            S::parse,
            p::Func::plain(
                &ElementTree_parse_68__D,
                ElementTree_parse_68__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::iter, p::Func::plain(&ElementTree_iter_75__D, ElementTree_iter_75__v, vec![Val::Unbound, Val::None]));
        ns.set(
            S::find,
            p::Func::plain(
                &ElementTree_find_76__D,
                ElementTree_find_76__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::findtext,
            p::Func::plain(
                &ElementTree_findtext_77__D,
                ElementTree_findtext_77__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::findall,
            p::Func::plain(
                &ElementTree_findall_78__D,
                ElementTree_findall_78__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::iterfind,
            p::Func::plain(
                &ElementTree_iterfind_79__D,
                ElementTree_iterfind_79__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::write,
            p::Func::plain(
                &ElementTree_write_80__D,
                ElementTree_write_80__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None, Val::None, Val::Bool(true)],
            ),
        );
        ns.set(S::write_c14n, p::Func::plain(&ElementTree_write_c14n_90__D, ElementTree_write_c14n_90__v, vec![]));
        let made = p::build_class("ElementTree", "ElementTree", __NAME, vec![], ns)?;
        made
    });
    __set(
        7,
        p::itertools::contextlib::contextmanager(Args::from([p::Func::plain(
            &_get_writer_91__D,
            _get_writer_91__v,
            vec![],
        )]))?,
    );
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(8, p::literal_set(&__k(69))?);
    __set(9, {
        let mut d170_ = p::Dict::with_capacity(3);
        d170_.insert(__k(40), _serialize_xml__f())?;
        d170_.insert(__k(70), _serialize_html__f())?;
        d170_.insert(__k(71), _serialize_text__f())?;
        Val::dict(d170_)
    });
    __set(10, {
        let mut d177_ = p::Dict::with_capacity(7);
        d177_.insert(__k(74), __k(40))?;
        d177_.insert(__k(75), __k(70))?;
        d177_.insert(__k(76), __k(77))?;
        d177_.insert(__k(78), __k(79))?;
        d177_.insert(__k(80), __k(81))?;
        d177_.insert(__k(82), __k(83))?;
        d177_.insert(__k(84), __k(85))?;
        Val::dict(d177_)
    });
    let t178_ = __g(10)?;
    p::set_attr(&register_namespace__f(), S::_namespace_map, t178_)?;
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_ListDataStream___init___188__D, _ListDataStream___init___188__v, vec![]));
        ns.set(S::writable, p::Func::plain(&_ListDataStream_writable_190__D, _ListDataStream_writable_190__v, vec![]));
        ns.set(S::seekable, p::Func::plain(&_ListDataStream_seekable_191__D, _ListDataStream_seekable_191__v, vec![]));
        ns.set(S::write, p::Func::plain(&_ListDataStream_write_192__D, _ListDataStream_write_192__v, vec![]));
        ns.set(S::tell, p::Func::plain(&_ListDataStream_tell_193__D, _ListDataStream_tell_193__v, vec![]));
        let made = p::build_class("_ListDataStream", "_ListDataStream", __NAME, vec![__k(47)], ns)?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &XMLPullParser___init___212__D,
                XMLPullParser___init___212__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(S::feed, p::Func::plain(&XMLPullParser_feed_216__D, XMLPullParser_feed_216__v, vec![]));
        ns.set(
            S::_close_and_return_root,
            p::Func::plain(
                &XMLPullParser__close_and_return_root_220__D,
                XMLPullParser__close_and_return_root_220__v,
                vec![],
            ),
        );
        ns.set(S::close, p::Func::plain(&XMLPullParser_close_222__D, XMLPullParser_close_222__v, vec![]));
        ns.set(
            S::read_events,
            p::Func::plain(&XMLPullParser_read_events_223__D, XMLPullParser_read_events_223__v, vec![]),
        );
        ns.set(S::flush, p::Func::plain(&XMLPullParser_flush_225__D, XMLPullParser_flush_225__v, vec![]));
        let made = p::build_class("XMLPullParser", "XMLPullParser", __NAME, vec![], ns)?;
        made
    });
    __set(13, XML__f());
    __set(14, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &TreeBuilder___init___233__D,
                TreeBuilder___init___233__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None, Val::Bool(false), Val::Bool(false)],
            ),
        );
        ns.set(S::close, p::Func::plain(&TreeBuilder_close_244__D, TreeBuilder_close_244__v, vec![]));
        ns.set(S::_flush, p::Func::plain(&TreeBuilder__flush_245__D, TreeBuilder__flush_245__v, vec![]));
        ns.set(S::data, p::Func::plain(&TreeBuilder_data_249__D, TreeBuilder_data_249__v, vec![]));
        ns.set(S::start, p::Func::plain(&TreeBuilder_start_250__D, TreeBuilder_start_250__v, vec![]));
        ns.set(S::end, p::Func::plain(&TreeBuilder_end_254__D, TreeBuilder_end_254__v, vec![]));
        ns.set(S::comment, p::Func::plain(&TreeBuilder_comment_257__D, TreeBuilder_comment_257__v, vec![]));
        ns.set(
            S::pi,
            p::Func::plain(&TreeBuilder_pi_258__D, TreeBuilder_pi_258__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::_handle_single,
            p::Func::plain(&TreeBuilder__handle_single_259__D, TreeBuilder__handle_single_259__v, vec![]),
        );
        let made = p::build_class("TreeBuilder", "TreeBuilder", __NAME, vec![], ns)?;
        made
    });
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &XMLParser___init___263__D,
                XMLParser___init___263__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(S::_setevents, p::Func::plain(&XMLParser__setevents_290__D, XMLParser__setevents_290__v, vec![]));
        ns.set(S::_raiseerror, p::Func::plain(&XMLParser__raiseerror_311__D, XMLParser__raiseerror_311__v, vec![]));
        ns.set(S::_fixname, p::Func::plain(&XMLParser__fixname_314__D, XMLParser__fixname_314__v, vec![]));
        ns.set(S::_start_ns, p::Func::plain(&XMLParser__start_ns_319__D, XMLParser__start_ns_319__v, vec![]));
        ns.set(S::_end_ns, p::Func::plain(&XMLParser__end_ns_322__D, XMLParser__end_ns_322__v, vec![]));
        ns.set(S::_start, p::Func::plain(&XMLParser__start_324__D, XMLParser__start_324__v, vec![]));
        ns.set(S::_end, p::Func::plain(&XMLParser__end_329__D, XMLParser__end_329__v, vec![]));
        ns.set(S::_default, p::Func::plain(&XMLParser__default_330__D, XMLParser__default_330__v, vec![]));
        ns.set(S::feed, p::Func::plain(&XMLParser_feed_352__D, XMLParser_feed_352__v, vec![]));
        ns.set(S::close, p::Func::plain(&XMLParser_close_356__D, XMLParser_close_356__v, vec![]));
        ns.set(S::flush, p::Func::plain(&XMLParser_flush_365__D, XMLParser_flush_365__v, vec![]));
        let made = p::build_class("XMLParser", "XMLParser", __NAME, vec![], ns)?;
        made
    });
    __set(16, p::attr(&p::re::compile(Args::from([__k(122), __k(123)]))?, S::r#match)?);
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &C14NWriterTarget___init___373__D,
                C14NWriterTarget___init___373__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::Bool(false),
                    Val::Bool(false),
                    Val::Bool(false),
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                ],
            ),
        );
        ns.set(
            S::_iter_namespaces,
            p::Func::plain(
                &C14NWriterTarget__iter_namespaces_393__D,
                C14NWriterTarget__iter_namespaces_393__v,
                vec![Val::Unbound, Val::Unbound, __k(125)],
            ),
        );
        ns.set(
            S::_resolve_prefix_name,
            p::Func::plain(
                &C14NWriterTarget__resolve_prefix_name_397__D,
                C14NWriterTarget__resolve_prefix_name_397__v,
                vec![],
            ),
        );
        ns.set(
            S::_qname,
            p::Func::plain(
                &C14NWriterTarget__qname_408__D,
                C14NWriterTarget__qname_408__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::data, p::Func::plain(&C14NWriterTarget_data_428__D, C14NWriterTarget_data_428__v, vec![]));
        ns.set(
            S::_flush,
            p::Func::plain(
                &C14NWriterTarget__flush_429__D,
                C14NWriterTarget__flush_429__v,
                vec![Val::Unbound, p::attr(&__k(55), S::join)?],
            ),
        );
        ns.set(
            S::start_ns,
            p::Func::plain(&C14NWriterTarget_start_ns_433__D, C14NWriterTarget_start_ns_433__v, vec![]),
        );
        ns.set(S::start, p::Func::plain(&C14NWriterTarget_start_434__D, C14NWriterTarget_start_434__v, vec![]));
        ns.set(
            S::_start,
            p::Func::plain(
                &C14NWriterTarget__start_438__D,
                C14NWriterTarget__start_438__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::end, p::Func::plain(&C14NWriterTarget_end_475__D, C14NWriterTarget_end_475__v, vec![]));
        ns.set(S::comment, p::Func::plain(&C14NWriterTarget_comment_480__D, C14NWriterTarget_comment_480__v, vec![]));
        ns.set(S::pi, p::Func::plain(&C14NWriterTarget_pi_482__D, C14NWriterTarget_pi_482__v, vec![]));
        let made = p::build_class("C14NWriterTarget", "C14NWriterTarget", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    let r492_: R<()> = 'try491_: {
        __set(18, p::t!('try491_, __g(3)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r492_ {
        Ok(()) => {
            p::call(&__k(133), Args::from([Comment__f(), ProcessingInstruction__f()]))?;
        }
        Err(e493_) => {
            if e493_.is(T::ImportError) {
            } else {
                return Err(e493_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1, __part2])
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
pub fn g__VERSION() -> R {
    __g(1)
}
pub fn g__ParseError() -> R {
    __g(2)
}
pub fn g__Element() -> R {
    __g(3)
}
pub fn g__PI() -> R {
    __g(4)
}
pub fn g__QName() -> R {
    __g(5)
}
pub fn g__ElementTree() -> R {
    __g(6)
}
pub fn g___get_writer() -> R {
    __g(7)
}
pub fn g__HTML_EMPTY() -> R {
    __g(8)
}
pub fn g___serialize() -> R {
    __g(9)
}
pub fn g___namespace_map() -> R {
    __g(10)
}
pub fn g___ListDataStream() -> R {
    __g(11)
}
pub fn g__XMLPullParser() -> R {
    __g(12)
}
pub fn g__fromstring() -> R {
    __g(13)
}
pub fn g__TreeBuilder() -> R {
    __g(14)
}
pub fn g__XMLParser() -> R {
    __g(15)
}
pub fn g___looks_like_prefix_name() -> R {
    __g(16)
}
pub fn g__C14NWriterTarget() -> R {
    __g(17)
}
pub fn g___Element_Py() -> R {
    __g(18)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "sys" => p::os::sys::module(),
        "re" => p::re::module(),
        "warnings" => p::weak::warnings::module(),
        "io" => p::io::module(),
        "collections" => p::collections::module(),
        "contextlib" => p::itertools::contextlib::module(),
        "weakref" => p::weak::module(),
        "ElementPath" => crate::xml::etree::ElementPath::module(),
        "iselement" => iselement__f(),
        "SubElement" => SubElement__f(),
        "Comment" => Comment__f(),
        "ProcessingInstruction" => ProcessingInstruction__f(),
        "_namespaces" => _namespaces__f(),
        "_serialize_xml" => _serialize_xml__f(),
        "_serialize_html" => _serialize_html__f(),
        "_serialize_text" => _serialize_text__f(),
        "register_namespace" => register_namespace__f(),
        "_raise_serialization_error" => _raise_serialization_error__f(),
        "_escape_cdata" => _escape_cdata__f(),
        "_escape_attrib" => _escape_attrib__f(),
        "_escape_attrib_html" => _escape_attrib_html__f(),
        "tostring" => tostring__f(),
        "tostringlist" => tostringlist__f(),
        "dump" => dump__f(),
        "indent" => indent__f(),
        "parse" => parse__f(),
        "iterparse" => iterparse__f(),
        "XML" => XML__f(),
        "XMLID" => XMLID__f(),
        "fromstringlist" => fromstringlist__f(),
        "canonicalize" => canonicalize__f(),
        "_escape_cdata_c14n" => _escape_cdata_c14n__f(),
        "_escape_attrib_c14n" => _escape_attrib_c14n__f(),
        "_set_factories" => __k(133),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(45); static __K: p::Globals = p::Globals::new(134); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Comment"),
    || Val::str("dump"),
    || Val::str("Element"),
    || Val::str("ElementTree"),
    || Val::str("fromstring"),
    || Val::str("fromstringlist"),
    || Val::str("indent"),
    || Val::str("iselement"),
    || Val::str("iterparse"),
    || Val::str("parse"),
    || Val::str("ParseError"),
    || Val::str("PI"),
    || Val::str("ProcessingInstruction"),
    || Val::str("QName"),
    || Val::str("SubElement"),
    || Val::str("tostring"),
    || Val::str("tostringlist"),
    || Val::str("TreeBuilder"),
    || Val::str("VERSION"),
    || Val::str("XML"),
    || Val::str("XMLID"),
    || Val::str("XMLParser"),
    || Val::str("XMLPullParser"),
    || Val::str("register_namespace"),
    || Val::str("canonicalize"),
    || Val::str("C14NWriterTarget"),
    || Val::str("1.3.0"),
    || p::tval(T::SyntaxError),
    || Val::str("attrib must be dict, not %s"),
    || Val::str("<%s %r at %#x>"),
    || {
        Val::str(
            "Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.",
        )
    },
    || p::tval(T::DeprecationWarning),
    || Val::str("expected an Element, not %s"),
    || Val::str(" "),
    || Val::str("{%s}%s"),
    || Val::str("<%s %r>"),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("rb"),
    || Val::str("."),
    || {
        Val::str(
            "This search is broken in 1.3 and earlier, and will be fixed in a future version.  If you rely on the current behaviour, change it to %r",
        )
    },
    || Val::str("xml"),
    || Val::str("unknown method %r"),
    || Val::str("utf-8"),
    || Val::str("us-ascii"),
    || Val::tuple([Val::str("utf-8"), Val::str("us-ascii")]),
    || Val::str("<?xml version='1.0' encoding='%s'?>\n"),
    || Val::str("c14n"),
    || p::native_attr(&p::io::module(), S::BufferedIOBase),
    || p::native_attr(&p::io::module(), S::RawIOBase),
    || p::native_attr(&p::io::module(), S::BufferedWriter),
    || p::native_attr(&p::io::module(), S::TextIOWrapper),
    || Val::str("xmlcharrefreplace"),
    || Val::str("\n"),
    || Val::str("w"),
    || p::native_attr(&p::itertools::contextlib::module(), S::contextmanager),
    || Val::str(""),
    || Val::str("}"),
    || Val::str("ns%d"),
    || Val::str("%s:%s"),
    || Val::str("cannot use non-qualified names with default_namespace option"),
    || Val::str("<!--%s-->"),
    || Val::str("<?%s?>"),
    || Val::str("<"),
    || Val::str(":"),
    || Val::str(" xmlns%s=\"%s\""),
    || Val::str(" %s=\"%s\""),
    || Val::str(">"),
    || Val::str("</"),
    || Val::str(" />"),
    || {
        p::const_set([
            Val::str("br"),
            Val::str("hr"),
            Val::str("col"),
            Val::str("img"),
            Val::str("wbr"),
            Val::str("area"),
            Val::str("base"),
            Val::str("link"),
            Val::str("meta"),
            Val::str("embed"),
            Val::str("frame"),
            Val::str("input"),
            Val::str("param"),
            Val::str("track"),
            Val::str("source"),
            Val::str("isindex"),
            Val::str("basefont"),
        ])
    },
    || Val::str("html"),
    || Val::str("text"),
    || Val::str("ns\\d+$"),
    || Val::str("Prefix format reserved for internal use"),
    || Val::str("http://www.w3.org/XML/1998/namespace"),
    || Val::str("http://www.w3.org/1999/xhtml"),
    || Val::str("http://www.w3.org/1999/02/22-rdf-syntax-ns#"),
    || Val::str("rdf"),
    || Val::str("http://schemas.xmlsoap.org/wsdl/"),
    || Val::str("wsdl"),
    || Val::str("http://www.w3.org/2001/XMLSchema"),
    || Val::str("xs"),
    || Val::str("http://www.w3.org/2001/XMLSchema-instance"),
    || Val::str("xsi"),
    || Val::str("http://purl.org/dc/elements/1.1/"),
    || Val::str("dc"),
    || Val::str("cannot serialize %r (type %s)"),
    || Val::str("&"),
    || Val::str("&amp;"),
    || Val::str("&lt;"),
    || Val::str("&gt;"),
    || Val::str("\""),
    || Val::str("&quot;"),
    || Val::str("\r"),
    || Val::str("&#13;"),
    || Val::str("&#10;"),
    || Val::str("\t"),
    || Val::str("&#09;"),
    || p::native_attr(&p::os::sys::module(), S::stdout),
    || Val::str("unicode"),
    || p::native_attr(&p::typing::collections_abc::module(), S::Iterator),
    || p::native_attr(&p::collections::module(), S::deque),
    || Val::tuple([Val::str("end")]),
    || Val::str("feed() called after end of stream"),
    || Val::str("flush() called after end of stream"),
    || Val::str("id"),
    || Val::str("missing end tags"),
    || Val::str("missing toplevel element"),
    || Val::str("internal error (tail)"),
    || Val::str("internal error (text)"),
    || Val::str("end tag mismatch (expected %s, got %s)"),
    || p::stub("xml.parsers.expat"),
    || p::stub("pyexpat"),
    || Val::str("No module named expat; use SimpleXMLTreeBuilder instead"),
    || Val::str("Expat %d.%d.%d"),
    || Val::str("unknown event %r"),
    || Val::str("{"),
    || Val::str("undefined entity %s: line %d, column %d"),
    || Val::str("The doctype() method of XMLParser is ignored.  Define doctype() method on the TreeBuilder target."),
    || p::tval(T::RuntimeWarning),
    || Val::bytes(b""),
    || Val::str("Either 'xml_data' or 'from_file' must be provided as input"),
    || Val::str("^\\w+:\\w+$"),
    || p::native_attr(&p::re::module(), S::UNICODE),
    || Val::tuple([Val::str("http://www.w3.org/XML/1998/namespace"), Val::str("xml")]),
    || p::builtins::function(S::reversed).unwrap_or_default(),
    || Val::str("xmlns:"),
    || Val::str("xmlns"),
    || Val::str("{http://www.w3.org/XML/1998/namespace}space"),
    || Val::str("preserve"),
    || Val::str("&#xD;"),
    || Val::str("&#x9;"),
    || Val::str("&#xA;"),
    || p::stub("_elementtree._set_factories"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "VERSION",
    "ParseError",
    "Element",
    "PI",
    "QName",
    "ElementTree",
    "_get_writer",
    "HTML_EMPTY",
    "_serialize",
    "_namespace_map",
    "_ListDataStream",
    "XMLPullParser",
    "fromstring",
    "TreeBuilder",
    "XMLParser",
    "_looks_like_prefix_name",
    "C14NWriterTarget",
    "_Element_Py",
    "iselement",
    "SubElement.attrib",
    "SubElement",
    "Comment",
    "ProcessingInstruction",
    "_namespaces",
    "_serialize_xml",
    "_serialize_html",
    "_serialize_text",
    "register_namespace",
    "_raise_serialization_error",
    "_escape_cdata",
    "_escape_attrib",
    "_escape_attrib_html",
    "tostring",
    "tostringlist",
    "dump",
    "indent",
    "parse",
    "iterparse",
    "XML",
    "XMLID",
    "fromstringlist",
    "canonicalize",
    "_escape_cdata_c14n",
    "_escape_attrib_c14n",
];
pub fn iselement(mut element: Val) -> R {
    return Ok(Val::Bool(p::has_attr(&element, S::tag)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn iselement__v(a: &mut [Val]) -> R {
    iselement(std::mem::take(&mut a[0]))
}
static iselement__D: p::FnDef =
    p::FnDef { name: "iselement", qualname: "iselement", module: __NAME, params: &[(S::element, p::Kind::Normal)] };
pub fn iselement__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&iselement__D, iselement__v, vec![]))
}
pub fn Element___init___1(mut self_: Val, mut tag: Val, mut attrib: Val, mut extra: Val) -> R {
    if !p::is_a(&attrib, T::Dict) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(
                    &__k(28),
                    &Val::tuple([p::attr(&p::attr(&attrib, S::__class__)?, S::__name__)?]),
                )?]),
            )?);
            return Err(e);
        }
    }
    let t2_ = tag.clone();
    p::set_attr(&self_, S::tag, t2_)?;
    let t3_ = {
        let mut d4_ = p::Dict::with_capacity(2);
        p::builtins::dict_update(&mut d4_, &attrib)?;
        p::builtins::dict_update(&mut d4_, &extra)?;
        Val::dict(d4_)
    };
    p::set_attr(&self_, S::attrib, t3_)?;
    let t5_ = Val::list(vec![]);
    p::set_attr(&self_, S::_children, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___init___1__v(a: &mut [Val]) -> R {
    Element___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Element___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Element.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::tag, p::Kind::Normal),
        (S::attrib, p::Kind::Normal),
        (S::extra, p::Kind::Keywords),
    ],
};
pub fn Element___repr___6(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(29),
        &Val::tuple([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&self_, S::tag)?,
            p::builtins::id(&self_),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___repr___6__v(a: &mut [Val]) -> R {
    Element___repr___6(std::mem::take(&mut a[0]))
}
static Element___repr___6__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Element.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element_makeelement_7(mut self_: Val, mut tag: Val, mut attrib: Val) -> R {
    return Ok(p::call_method(&self_, S::__class__, Args::from([tag.clone(), attrib.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_makeelement_7__v(a: &mut [Val]) -> R {
    Element_makeelement_7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_makeelement_7__D: p::FnDef = p::FnDef {
    name: "makeelement",
    qualname: "Element.makeelement",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrib, p::Kind::Normal)],
};
pub fn Element___copy___8(mut self_: Val) -> R {
    let mut elem = Val::Unbound;
    elem = p::call_method(&self_, S::makeelement, Args::from([p::attr(&self_, S::tag)?, p::attr(&self_, S::attrib)?]))?;
    let t9_ = p::attr(&self_, S::text)?;
    p::set_attr(&elem, S::text, t9_)?;
    let t10_ = p::attr(&self_, S::tail)?;
    p::set_attr(&elem, S::tail, t10_)?;
    let t11_ = self_.clone();
    p::setitem(&elem, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t11_)?;
    return Ok(elem.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___copy___8__v(a: &mut [Val]) -> R {
    Element___copy___8(std::mem::take(&mut a[0]))
}
static Element___copy___8__D: p::FnDef =
    p::FnDef { name: "__copy__", qualname: "Element.__copy__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element___len___12(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::_children)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___len___12__v(a: &mut [Val]) -> R {
    Element___len___12(std::mem::take(&mut a[0]))
}
static Element___len___12__D: p::FnDef =
    p::FnDef { name: "__len__", qualname: "Element.__len__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element___bool___13(mut self_: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(30), __k(31)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(p::ne_v(p::len(&p::attr(&self_, S::_children)?)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___bool___13__v(a: &mut [Val]) -> R {
    Element___bool___13(std::mem::take(&mut a[0]))
}
static Element___bool___13__D: p::FnDef =
    p::FnDef { name: "__bool__", qualname: "Element.__bool__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element___getitem___14(mut self_: Val, mut index: Val) -> R {
    return Ok(p::getitem(&p::attr(&self_, S::_children)?, &index)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___getitem___14__v(a: &mut [Val]) -> R {
    Element___getitem___14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element___getitem___14__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "Element.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::index, p::Kind::Normal)],
};
pub fn Element___setitem___15(mut self_: Val, mut index: Val, mut element: Val) -> R {
    let mut elt = Val::Unbound;
    if p::is_a(&index, T::Slice) {
        let mut it16_ = p::iter(&element)?;
        'l18_: while let Some(t17_) = it16_.next()? {
            elt = t17_;
            p::call_method(&self_, S::_assert_is_element, Args::from([elt.clone()]))?;
        }
    } else {
        p::call_method(&self_, S::_assert_is_element, Args::from([element.clone()]))?;
    }
    let t19_ = element.clone();
    p::setitem(&p::attr(&self_, S::_children)?, &index, t19_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___setitem___15__v(a: &mut [Val]) -> R {
    Element___setitem___15(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element___setitem___15__D: p::FnDef = p::FnDef {
    name: "__setitem__",
    qualname: "Element.__setitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::index, p::Kind::Normal), (S::element, p::Kind::Normal)],
};
pub fn Element___delitem___20(mut self_: Val, mut index: Val) -> R {
    p::delitem(&p::attr(&self_, S::_children)?, &index.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element___delitem___20__v(a: &mut [Val]) -> R {
    Element___delitem___20(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element___delitem___20__D: p::FnDef = p::FnDef {
    name: "__delitem__",
    qualname: "Element.__delitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::index, p::Kind::Normal)],
};
pub fn Element_append_21(mut self_: Val, mut subelement: Val) -> R {
    p::call_method(&self_, S::_assert_is_element, Args::from([subelement.clone()]))?;
    p::call_method(&p::attr(&self_, S::_children)?, S::append, Args::from([subelement.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_append_21__v(a: &mut [Val]) -> R {
    Element_append_21(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element_append_21__D: p::FnDef = p::FnDef {
    name: "append",
    qualname: "Element.append",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::subelement, p::Kind::Normal)],
};
pub fn Element_extend_22(mut self_: Val, mut elements: Val) -> R {
    let mut element = Val::Unbound;
    let mut it23_ = p::iter(&elements)?;
    'l25_: while let Some(t24_) = it23_.next()? {
        element = t24_;
        p::call_method(&self_, S::_assert_is_element, Args::from([element.clone()]))?;
        p::call_method(&p::attr(&self_, S::_children)?, S::append, Args::from([element.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_extend_22__v(a: &mut [Val]) -> R {
    Element_extend_22(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element_extend_22__D: p::FnDef = p::FnDef {
    name: "extend",
    qualname: "Element.extend",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::elements, p::Kind::Normal)],
};
pub fn Element_insert_26(mut self_: Val, mut index: Val, mut subelement: Val) -> R {
    p::call_method(&self_, S::_assert_is_element, Args::from([subelement.clone()]))?;
    p::call_method(&p::attr(&self_, S::_children)?, S::insert, Args::from([index.clone(), subelement.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_insert_26__v(a: &mut [Val]) -> R {
    Element_insert_26(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_insert_26__D: p::FnDef = p::FnDef {
    name: "insert",
    qualname: "Element.insert",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::index, p::Kind::Normal), (S::subelement, p::Kind::Normal)],
};
pub fn Element__assert_is_element_27(mut self_: Val, mut e: Val) -> R {
    if !p::isinstance(&e, &__g(18)?)? {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(32), &p::attr(&Val::Class(p::class_of(&e)), S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element__assert_is_element_27__v(a: &mut [Val]) -> R {
    Element__assert_is_element_27(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element__assert_is_element_27__D: p::FnDef = p::FnDef {
    name: "_assert_is_element",
    qualname: "Element._assert_is_element",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::e, p::Kind::Normal)],
};
pub fn Element_remove_28(mut self_: Val, mut subelement: Val) -> R {
    p::call_method(&p::attr(&self_, S::_children)?, S::remove, Args::from([subelement.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_remove_28__v(a: &mut [Val]) -> R {
    Element_remove_28(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element_remove_28__D: p::FnDef = p::FnDef {
    name: "remove",
    qualname: "Element.remove",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::subelement, p::Kind::Normal)],
};
pub fn Element_find_29(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    return Ok(crate::xml::etree::ElementPath::find(self_.clone(), path.clone(), namespaces.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_find_29__v(a: &mut [Val]) -> R {
    Element_find_29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_find_29__D: p::FnDef = p::FnDef {
    name: "find",
    qualname: "Element.find",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn Element_findtext_30(mut self_: Val, mut path: Val, mut default: Val, mut namespaces: Val) -> R {
    return Ok(crate::xml::etree::ElementPath::findtext(
        self_.clone(),
        path.clone(),
        default.clone(),
        namespaces.clone(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_findtext_30__v(a: &mut [Val]) -> R {
    Element_findtext_30(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Element_findtext_30__D: p::FnDef = p::FnDef {
    name: "findtext",
    qualname: "Element.findtext",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::default, p::Kind::Normal),
        (S::namespaces, p::Kind::Normal),
    ],
};
pub fn Element_findall_31(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    return Ok(crate::xml::etree::ElementPath::findall(self_.clone(), path.clone(), namespaces.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_findall_31__v(a: &mut [Val]) -> R {
    Element_findall_31(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_findall_31__D: p::FnDef = p::FnDef {
    name: "findall",
    qualname: "Element.findall",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn Element_iterfind_32(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    return Ok(crate::xml::etree::ElementPath::iterfind(self_.clone(), path.clone(), namespaces.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_iterfind_32__v(a: &mut [Val]) -> R {
    Element_iterfind_32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_iterfind_32__D: p::FnDef = p::FnDef {
    name: "iterfind",
    qualname: "Element.iterfind",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn Element_clear_33(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::attrib)?, S::clear, Args::default())?;
    let t34_ = Val::list(vec![]);
    p::set_attr(&self_, S::_children, t34_)?;
    let t35_ = Val::None;
    p::set_attr(&self_, S::text, t35_.clone())?;
    p::set_attr(&self_, S::tail, t35_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_clear_33__v(a: &mut [Val]) -> R {
    Element_clear_33(std::mem::take(&mut a[0]))
}
static Element_clear_33__D: p::FnDef =
    p::FnDef { name: "clear", qualname: "Element.clear", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element_get_36(mut self_: Val, mut key: Val, mut default: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::attrib)?, S::get, Args::from([key.clone(), default.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_get_36__v(a: &mut [Val]) -> R {
    Element_get_36(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_get_36__D: p::FnDef = p::FnDef {
    name: "get",
    qualname: "Element.get",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal), (S::default, p::Kind::Normal)],
};
pub fn Element_set_37(mut self_: Val, mut key: Val, mut value: Val) -> R {
    let t38_ = value.clone();
    p::setitem(&p::attr(&self_, S::attrib)?, &key, t38_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_set_37__v(a: &mut [Val]) -> R {
    Element_set_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Element_set_37__D: p::FnDef = p::FnDef {
    name: "set",
    qualname: "Element.set",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Element_keys_39(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::attrib)?, S::keys, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_keys_39__v(a: &mut [Val]) -> R {
    Element_keys_39(std::mem::take(&mut a[0]))
}
static Element_keys_39__D: p::FnDef =
    p::FnDef { name: "keys", qualname: "Element.keys", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element_items_40(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::attrib)?, S::items, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Element_items_40__v(a: &mut [Val]) -> R {
    Element_items_40(std::mem::take(&mut a[0]))
}
static Element_items_40__D: p::FnDef =
    p::FnDef { name: "items", qualname: "Element.items", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Element_iter_41(mut self_: Val, mut tag: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut e = Val::Unbound;
        if p::eq_str(&tag, "*")? {
            tag = Val::None;
        }
        if (tag.is_none() || p::eq(&p::attr(&self_, S::tag)?, &tag)?) {
            y__.give(self_.clone()).await?;
        }
        let mut it42_ = p::iter(&p::attr(&self_, S::_children)?)?;
        'l44_: while let Some(t43_) = it42_.next()? {
            e = t43_;
            y__.from(&p::call_method(&e, S::iter, Args::from([tag.clone()]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Element_iter_41__v(a: &mut [Val]) -> R {
    Element_iter_41(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Element_iter_41__D: p::FnDef = p::FnDef {
    name: "iter",
    qualname: "Element.iter",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn Element_itertext_45(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut tag = Val::Unbound;
        let mut t = Val::Unbound;
        let mut e = Val::Unbound;
        tag = p::attr(&self_, S::tag)?;
        if (!p::is_a(&tag, T::Str) && !tag.is_none()) {
            return Ok(Val::None);
        }
        t = p::attr(&self_, S::text)?;
        if p::truthy(&t)? {
            y__.give(t.clone()).await?;
        }
        let mut it46_ = p::iter(&self_)?;
        'l48_: while let Some(t47_) = it46_.next()? {
            e = t47_;
            y__.from(&p::call_method(&e, S::itertext, Args::default())?).await?;
            t = p::attr(&e, S::tail)?;
            if p::truthy(&t)? {
                y__.give(t.clone()).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Element_itertext_45__v(a: &mut [Val]) -> R {
    Element_itertext_45(std::mem::take(&mut a[0]))
}
static Element_itertext_45__D: p::FnDef =
    p::FnDef { name: "itertext", qualname: "Element.itertext", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn SubElement(mut parent: Val, mut tag: Val, mut attrib: Val, mut extra: Val) -> R {
    let mut element = Val::Unbound;
    attrib = {
        let mut d49_ = p::Dict::with_capacity(2);
        p::builtins::dict_update(&mut d49_, &attrib)?;
        p::builtins::dict_update(&mut d49_, &extra)?;
        Val::dict(d49_)
    };
    element = p::call_method(&parent, S::makeelement, Args::from([tag.clone(), attrib.clone()]))?;
    p::call_method(&parent, S::append, Args::from([element.clone()]))?;
    return Ok(element.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SubElement__v(a: &mut [Val]) -> R {
    SubElement(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static SubElement__D: p::FnDef = p::FnDef {
    name: "SubElement",
    qualname: "SubElement",
    module: __NAME,
    params: &[
        (S::parent, p::Kind::Normal),
        (S::tag, p::Kind::Normal),
        (S::attrib, p::Kind::Normal),
        (S::extra, p::Kind::Keywords),
    ],
};
pub fn SubElement__f() -> Val {
    p::cached(&__G, 21, || {
        p::Func::plain(
            &SubElement__D,
            SubElement__v,
            vec![Val::Unbound, Val::Unbound, __g(20).unwrap_or_default(), Val::Unbound],
        )
    })
}
pub fn Comment(mut text: Val) -> R {
    let mut element = Val::Unbound;
    element = p::call(&__g(3)?, Args::from([Comment__f()]))?;
    let t50_ = text.clone();
    p::set_attr(&element, S::text, t50_)?;
    return Ok(element.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Comment__v(a: &mut [Val]) -> R {
    Comment(std::mem::take(&mut a[0]))
}
static Comment__D: p::FnDef =
    p::FnDef { name: "Comment", qualname: "Comment", module: __NAME, params: &[(S::text, p::Kind::Normal)] };
pub fn Comment__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&Comment__D, Comment__v, vec![Val::None]))
}
pub fn ProcessingInstruction(mut target: Val, mut text: Val) -> R {
    let mut element = Val::Unbound;
    element = p::call(&__g(3)?, Args::from([ProcessingInstruction__f()]))?;
    let t51_ = target.clone();
    p::set_attr(&element, S::text, t51_)?;
    if p::truthy(&text)? {
        let t52_ = p::add(&p::add(&p::attr(&element, S::text)?, &__k(33))?, &text)?;
        p::set_attr(&element, S::text, t52_)?;
    }
    return Ok(element.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ProcessingInstruction__v(a: &mut [Val]) -> R {
    ProcessingInstruction(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ProcessingInstruction__D: p::FnDef = p::FnDef {
    name: "ProcessingInstruction",
    qualname: "ProcessingInstruction",
    module: __NAME,
    params: &[(S::target, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn ProcessingInstruction__f() -> Val {
    p::cached(&__G, 23, || {
        p::Func::plain(&ProcessingInstruction__D, ProcessingInstruction__v, vec![Val::Unbound, Val::None])
    })
}
pub fn QName___init___53(mut self_: Val, mut text_or_uri: Val, mut tag: Val) -> R {
    if p::truthy(&tag)? {
        text_or_uri = p::modulo(&__k(34), &Val::tuple([text_or_uri.clone(), tag.clone()]))?;
    }
    let t54_ = text_or_uri.clone();
    p::set_attr(&self_, S::text, t54_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___init___53__v(a: &mut [Val]) -> R {
    QName___init___53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static QName___init___53__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "QName.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text_or_uri, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn QName___str___55(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::text)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___str___55__v(a: &mut [Val]) -> R {
    QName___str___55(std::mem::take(&mut a[0]))
}
static QName___str___55__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "QName.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn QName___repr___56(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(35),
        &Val::tuple([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, p::attr(&self_, S::text)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___repr___56__v(a: &mut [Val]) -> R {
    QName___repr___56(std::mem::take(&mut a[0]))
}
static QName___repr___56__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "QName.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn QName___hash___57(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&p::attr(&self_, S::text)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___hash___57__v(a: &mut [Val]) -> R {
    QName___hash___57(std::mem::take(&mut a[0]))
}
static QName___hash___57__D: p::FnDef =
    p::FnDef { name: "__hash__", qualname: "QName.__hash__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn QName___le___58(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(5)?)? {
        return Ok(p::le_v(&p::attr(&self_, S::text)?, &p::attr(&other, S::text)?)?);
    }
    return Ok(p::le_v(&p::attr(&self_, S::text)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___le___58__v(a: &mut [Val]) -> R {
    QName___le___58(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static QName___le___58__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "QName.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn QName___lt___59(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(5)?)? {
        return Ok(p::lt_v(&p::attr(&self_, S::text)?, &p::attr(&other, S::text)?)?);
    }
    return Ok(p::lt_v(&p::attr(&self_, S::text)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___lt___59__v(a: &mut [Val]) -> R {
    QName___lt___59(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static QName___lt___59__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "QName.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn QName___ge___60(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(5)?)? {
        return Ok(p::ge_v(&p::attr(&self_, S::text)?, &p::attr(&other, S::text)?)?);
    }
    return Ok(p::ge_v(&p::attr(&self_, S::text)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___ge___60__v(a: &mut [Val]) -> R {
    QName___ge___60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static QName___ge___60__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "QName.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn QName___gt___61(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(5)?)? {
        return Ok(p::gt_v(&p::attr(&self_, S::text)?, &p::attr(&other, S::text)?)?);
    }
    return Ok(p::gt_v(&p::attr(&self_, S::text)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___gt___61__v(a: &mut [Val]) -> R {
    QName___gt___61(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static QName___gt___61__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "QName.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn QName___eq___62(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(5)?)? {
        return Ok(p::eq_v(&p::attr(&self_, S::text)?, &p::attr(&other, S::text)?)?);
    }
    return Ok(p::eq_v(&p::attr(&self_, S::text)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QName___eq___62__v(a: &mut [Val]) -> R {
    QName___eq___62(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static QName___eq___62__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "QName.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn ElementTree___init___63(mut self_: Val, mut element: Val, mut file: Val) -> R {
    let t64_ = element.clone();
    p::set_attr(&self_, S::_root, t64_)?;
    if p::truthy(&file)? {
        p::call_method(&self_, S::parse, Args::from([file.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree___init___63__v(a: &mut [Val]) -> R {
    ElementTree___init___63(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ElementTree___init___63__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ElementTree.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::element, p::Kind::Normal), (S::file, p::Kind::Normal)],
};
pub fn ElementTree_getroot_65(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_root)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_getroot_65__v(a: &mut [Val]) -> R {
    ElementTree_getroot_65(std::mem::take(&mut a[0]))
}
static ElementTree_getroot_65__D: p::FnDef = p::FnDef {
    name: "getroot",
    qualname: "ElementTree.getroot",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ElementTree__setroot_66(mut self_: Val, mut element: Val) -> R {
    let t67_ = element.clone();
    p::set_attr(&self_, S::_root, t67_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree__setroot_66__v(a: &mut [Val]) -> R {
    ElementTree__setroot_66(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ElementTree__setroot_66__D: p::FnDef = p::FnDef {
    name: "_setroot",
    qualname: "ElementTree._setroot",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::element, p::Kind::Normal)],
};
pub fn ElementTree_parse_68(mut self_: Val, mut source: Val, mut parser: Val) -> R {
    let mut close_source = Val::Unbound;
    let mut data = Val::Unbound;
    close_source = Val::Bool(false);
    if !p::has_attr(&source, S::read)? {
        source = p::call(&__k(36), Args::from([source.clone(), __k(37)]))?;
        close_source = Val::Bool(true);
    }
    let f70_ = 'fin69_: {
        if parser.is_none() {
            parser = p::f!('fin69_, p::call(&p::f!('fin69_, __g(15)), Args::default()));
            if p::f!('fin69_, p::has_attr(&parser, S::_parse_whole)) {
                let t71_ = p::f!('fin69_, p::call_method(&parser, S::_parse_whole, Args::from([source.clone()])));
                p::f!('fin69_, p::set_attr(&self_, S::_root, t71_));
                break 'fin69_ p::Flow::Return(p::f!('fin69_, p::attr(&self_, S::_root)));
            }
        }
        'l73_: while p::f!('fin69_, p::truthy(&{ let t72_ = p::f!('fin69_, p::call_method(&source.clone(), S::read, Args::from([Val::Int(65536i64)]))); data = t72_.clone(); t72_ }))
        {
            p::f!('fin69_, p::call_method(&parser, S::feed, Args::from([data.clone()])));
        }
        let t74_ = p::f!('fin69_, p::call_method(&parser, S::close, Args::default()));
        p::f!('fin69_, p::set_attr(&self_, S::_root, t74_));
        break 'fin69_ p::Flow::Return(p::f!('fin69_, p::attr(&self_, S::_root)));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    if p::truthy(&close_source)? {
        p::call_method(&source, S::close, Args::default())?;
    }
    match f70_ {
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
fn ElementTree_parse_68__v(a: &mut [Val]) -> R {
    ElementTree_parse_68(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ElementTree_parse_68__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "ElementTree.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::source, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn ElementTree_iter_75(mut self_: Val, mut tag: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_root)?, S::iter, Args::from([tag.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_iter_75__v(a: &mut [Val]) -> R {
    ElementTree_iter_75(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ElementTree_iter_75__D: p::FnDef = p::FnDef {
    name: "iter",
    qualname: "ElementTree.iter",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn ElementTree_find_76(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
        path = p::add(&__k(38), &path)?;
        p::weak::warnings::warn(
            Args::from([p::modulo(&__k(39), &path)?, p::no_name("FutureWarning")?]).with(S::stacklevel, Val::Int(2i64)),
        )?;
    }
    return Ok(p::call_method(&p::attr(&self_, S::_root)?, S::find, Args::from([path.clone(), namespaces.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_find_76__v(a: &mut [Val]) -> R {
    ElementTree_find_76(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ElementTree_find_76__D: p::FnDef = p::FnDef {
    name: "find",
    qualname: "ElementTree.find",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn ElementTree_findtext_77(mut self_: Val, mut path: Val, mut default: Val, mut namespaces: Val) -> R {
    if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
        path = p::add(&__k(38), &path)?;
        p::weak::warnings::warn(
            Args::from([p::modulo(&__k(39), &path)?, p::no_name("FutureWarning")?]).with(S::stacklevel, Val::Int(2i64)),
        )?;
    }
    return Ok(p::call_method(
        &p::attr(&self_, S::_root)?,
        S::findtext,
        Args::from([path.clone(), default.clone(), namespaces.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_findtext_77__v(a: &mut [Val]) -> R {
    ElementTree_findtext_77(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ElementTree_findtext_77__D: p::FnDef = p::FnDef {
    name: "findtext",
    qualname: "ElementTree.findtext",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::default, p::Kind::Normal),
        (S::namespaces, p::Kind::Normal),
    ],
};
pub fn ElementTree_findall_78(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
        path = p::add(&__k(38), &path)?;
        p::weak::warnings::warn(
            Args::from([p::modulo(&__k(39), &path)?, p::no_name("FutureWarning")?]).with(S::stacklevel, Val::Int(2i64)),
        )?;
    }
    return Ok(p::call_method(
        &p::attr(&self_, S::_root)?,
        S::findall,
        Args::from([path.clone(), namespaces.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_findall_78__v(a: &mut [Val]) -> R {
    ElementTree_findall_78(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ElementTree_findall_78__D: p::FnDef = p::FnDef {
    name: "findall",
    qualname: "ElementTree.findall",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn ElementTree_iterfind_79(mut self_: Val, mut path: Val, mut namespaces: Val) -> R {
    if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
        path = p::add(&__k(38), &path)?;
        p::weak::warnings::warn(
            Args::from([p::modulo(&__k(39), &path)?, p::no_name("FutureWarning")?]).with(S::stacklevel, Val::Int(2i64)),
        )?;
    }
    return Ok(p::call_method(
        &p::attr(&self_, S::_root)?,
        S::iterfind,
        Args::from([path.clone(), namespaces.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_iterfind_79__v(a: &mut [Val]) -> R {
    ElementTree_iterfind_79(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ElementTree_iterfind_79__D: p::FnDef = p::FnDef {
    name: "iterfind",
    qualname: "ElementTree.iterfind",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn ElementTree_write_80(
    mut self_: Val,
    mut file_or_filename: Val,
    mut encoding: Val,
    mut xml_declaration: Val,
    mut default_namespace: Val,
    mut method: Val,
    mut short_empty_elements: Val,
) -> R {
    let mut write = Val::Unbound;
    let mut declared_encoding = Val::Unbound;
    let mut qnames = Val::Unbound;
    let mut namespaces = Val::Unbound;
    let mut serialize = Val::Unbound;
    if !p::truthy(&method)? {
        method = __k(40);
    } else {
        if !p::contains(&__g(9)?, &method)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(41), &method)?]))?);
                return Err(e);
            }
        }
    }
    if !p::truthy(&encoding)? {
        if p::eq_str(&method, "c14n")? {
            encoding = __k(42);
        } else {
            encoding = __k(43);
        }
    }
    let cm81_ = p::call(&__g(7)?, Args::from([file_or_filename.clone(), encoding.clone()]))?;
    let t84_ = p::enter(&cm81_)?;
    let f83_ = 'fin82_: {
        let [t85_, t86_] = p::f!('fin82_, p::unpack::<2>(&t84_));
        write = t85_;
        declared_encoding = t86_;
        if (p::f!('fin82_, p::eq_str(&method, "xml"))
            && (p::f!('fin82_, p::truthy(&xml_declaration))
                || (xml_declaration.is_none()
                    && !p::f!('fin82_, p::eq_str(&p::f!('fin82_, p::call_method(&encoding, S::lower, Args::default())), "unicode"))
                    && !p::f!('fin82_, p::contains(&__k(44), &p::f!('fin82_, p::call_method(&declared_encoding, S::lower, Args::default())))))))
        {
            p::f!('fin82_, p::call(&write, Args::from([p::f!('fin82_, p::modulo(&__k(45), &Val::tuple([declared_encoding.clone()])))])));
        }
        if p::f!('fin82_, p::eq_str(&method, "text")) {
            p::f!('fin82_, _serialize_text(write.clone(), p::f!('fin82_, p::attr(&self_, S::_root))));
        } else {
            let t87_ =
                p::f!('fin82_, _namespaces(p::f!('fin82_, p::attr(&self_, S::_root)), default_namespace.clone()));
            let [t88_, t89_] = p::f!('fin82_, p::unpack::<2>(&t87_));
            qnames = t88_;
            namespaces = t89_;
            serialize = p::f!('fin82_, p::getitem(&p::f!('fin82_, __g(9)), &method));
            p::f!('fin82_, p::call(&serialize, Args::from([write.clone(), p::f!('fin82_, p::attr(&self_, S::_root)), qnames.clone(), namespaces.clone()]).with(S::short_empty_elements, short_empty_elements.clone())));
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm81_, f83_)? {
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
fn ElementTree_write_80__v(a: &mut [Val]) -> R {
    ElementTree_write_80(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static ElementTree_write_80__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "ElementTree.write",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file_or_filename, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::xml_declaration, p::Kind::Normal),
        (S::default_namespace, p::Kind::Normal),
        (S::method, p::Kind::Normal),
        (S::short_empty_elements, p::Kind::KeywordOnly),
    ],
};
pub fn ElementTree_write_c14n_90(mut self_: Val, mut file: Val) -> R {
    return Ok(p::call_method(&self_, S::write, Args::from([file.clone()]).with(S::method, __k(46)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ElementTree_write_c14n_90__v(a: &mut [Val]) -> R {
    ElementTree_write_c14n_90(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ElementTree_write_c14n_90__D: p::FnDef = p::FnDef {
    name: "write_c14n",
    qualname: "ElementTree.write_c14n",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::file, p::Kind::Normal)],
};
pub fn _get_writer_lambda_101() -> R {
    Ok(Val::Bool(true))
}
fn _get_writer_lambda_101__v(a: &mut [Val]) -> R {
    _get_writer_lambda_101()
}
static _get_writer_lambda_101__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "_get_writer.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn _get_writer_91(mut file_or_filename: Val, mut encoding: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut write = Val::Unbound;
        let mut file = Val::Unbound;
        let mut stack = Val::Unbound;
        let r93_: R<()> = 'try92_: {
            write = p::t!('try92_, p::attr(&file_or_filename, S::write));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r93_ {
            Ok(()) => {
                if p::eq_str(&p::call_method(&encoding, S::lower, Args::default())?, "unicode")? {
                    y__.give(Val::tuple([write.clone(), {
                        let t95_ = p::attr_or(&file_or_filename, S::encoding, Val::None)?;
                        if !p::truthy(&t95_)? { __k(42) } else { t95_ }
                    }]))
                    .await?;
                } else {
                    let cm96_ = p::itertools::contextlib::ExitStack(Args::default())?;
                    let t99_ = p::enter(&cm96_)?;
                    let f98_ = 'fin97_: {
                        stack = t99_;
                        if p::f!('fin97_, p::isinstance(&file_or_filename, &__k(47))) {
                            file = file_or_filename.clone();
                        } else {
                            if p::f!('fin97_, p::isinstance(&file_or_filename, &__k(48))) {
                                file = p::f!('fin97_, p::call(&__k(49), Args::from([file_or_filename.clone()])));
                                p::f!('fin97_, p::call_method(&stack, S::callback, Args::from([p::f!('fin97_, p::attr(&file, S::detach))])));
                            } else {
                                file = p::f!('fin97_, p::call(&__k(47), Args::default()));
                                let t100_ =
                                    p::Func::plain(&_get_writer_lambda_101__D, _get_writer_lambda_101__v, vec![]);
                                p::f!('fin97_, p::set_attr(&file, S::writable, t100_));
                                let t102_ = write.clone();
                                p::f!('fin97_, p::set_attr(&file, S::write, t102_));
                                let r104_: R<()> = 'try103_: {
                                    let t106_ = p::t!('try103_, p::attr(&file_or_filename, S::seekable));
                                    p::t!('try103_, p::set_attr(&file, S::seekable, t106_));
                                    let t107_ = p::t!('try103_, p::attr(&file_or_filename, S::tell));
                                    p::t!('try103_, p::set_attr(&file, S::tell, t107_));
                                    #[allow(unreachable_code)]
                                    Ok(())
                                };
                                match r104_ {
                                    Ok(()) => {}
                                    Err(e105_) => {
                                        if e105_.is(T::AttributeError) {
                                        } else {
                                            break 'fin97_ p::Flow::Raise(e105_);
                                        }
                                    }
                                }
                            }
                        }
                        file = p::f!('fin97_, p::call(&__k(50), Args::from([file.clone()]).with(S::encoding, encoding.clone()).with(S::errors, __k(51)).with(S::newline, __k(52))));
                        p::f!('fin97_, p::call_method(&stack, S::callback, Args::from([p::f!('fin97_, p::attr(&file, S::detach))])));
                        p::f!('fin97_, y__.give(Val::tuple([p::f!('fin97_, p::attr(&file, S::write)), encoding.clone()])).await);
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    match p::leave(&cm96_, f98_)? {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            return Err(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                }
            }
            Err(e94_) => {
                if e94_.is(T::AttributeError) {
                    if p::eq_str(&p::call_method(&encoding, S::lower, Args::default())?, "unicode")? {
                        encoding = __k(42);
                    }
                    let cm108_ = p::call(
                        &__k(36),
                        Args::from([file_or_filename.clone(), __k(53)])
                            .with(S::encoding, encoding.clone())
                            .with(S::errors, __k(51)),
                    )?;
                    let t111_ = p::enter(&cm108_)?;
                    let f110_ = 'fin109_: {
                        file = t111_;
                        p::f!('fin109_, y__.give(Val::tuple([p::f!('fin109_, p::attr(&file, S::write)), encoding.clone()])).await);
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    match p::leave(&cm108_, f110_)? {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            return Err(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                } else {
                    return Err(e94_);
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _get_writer_91__v(a: &mut [Val]) -> R {
    _get_writer_91(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _get_writer_91__D: p::FnDef = p::FnDef {
    name: "_get_writer",
    qualname: "_get_writer",
    module: __NAME,
    params: &[(S::file_or_filename, p::Kind::Normal), (S::encoding, p::Kind::Normal)],
};
static _namespaces_add_qname_114__D: p::FnDef = p::FnDef {
    name: "add_qname",
    qualname: "_namespaces.<locals>.add_qname",
    module: __NAME,
    params: &[(S::qname, p::Kind::Normal)],
};
pub fn _namespaces(mut elem: Val, mut default_namespace: Val) -> R {
    let mut qnames = Val::Unbound;
    let mut namespaces = Val::Unbound;
    let mut add_qname = Val::Unbound;
    let mut tag = Val::Unbound;
    let mut key = Val::Unbound;
    let mut value = Val::Unbound;
    let mut text = Val::Unbound;
    qnames = {
        let mut d112_ = p::Dict::with_capacity(1);
        d112_.insert(Val::None, Val::None)?;
        Val::dict(d112_)
    };
    namespaces = Val::dict(Default::default());
    if p::truthy(&default_namespace)? {
        let t113_ = __k(55);
        p::setitem(&namespaces, &default_namespace, t113_)?;
    }
    add_qname = {
        let default_namespace = default_namespace.clone();
        let namespaces = namespaces.clone();
        let qnames = qnames.clone();
        p::Func::closure(
            &_namespaces_add_qname_114__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut default_namespace = default_namespace.clone();
                let mut namespaces = namespaces.clone();
                let mut qnames = qnames.clone();
                let mut qname = std::mem::take(&mut a__[0]);
                let mut uri = Val::Unbound;
                let mut tag = Val::Unbound;
                let mut prefix = Val::Unbound;
                let r116_: R<()> = 'try115_: {
                    if p::t!('try115_, p::eq_str(&p::t!('try115_, p::slice(&qname, &Val::None, &Val::Int(1i64), &Val::None)), "{"))
                    {
                        let t118_ = p::t!('try115_, p::call_method(&p::t!('try115_, p::slice(&qname, &Val::Int(1i64), &Val::None, &Val::None)), S::rsplit, Args::from([__k(56), Val::Int(1i64)])));
                        let [t119_, t120_] = p::t!('try115_, p::unpack::<2>(&t118_));
                        uri = t119_;
                        tag = t120_;
                        prefix = p::t!('try115_, p::call_method(&namespaces, S::get, Args::from([uri.clone()])));
                        if prefix.is_none() {
                            prefix = p::t!('try115_, p::call_method(&p::t!('try115_, __g(10)), S::get, Args::from([uri.clone()])));
                            if prefix.is_none() {
                                prefix = p::t!('try115_, p::modulo(&__k(57), p::t!('try115_, p::len(&namespaces))));
                            }
                            if !p::t!('try115_, p::eq_str(&prefix, "xml")) {
                                let t121_ = prefix.clone();
                                p::t!('try115_, p::setitem(&namespaces, &uri, t121_));
                            }
                        }
                        if p::t!('try115_, p::truthy(&prefix)) {
                            let t122_ =
                                p::t!('try115_, p::modulo(&__k(58), &Val::tuple([prefix.clone(), tag.clone()])));
                            p::t!('try115_, p::setitem(&qnames, &qname, t122_));
                        } else {
                            let t123_ = tag.clone();
                            p::t!('try115_, p::setitem(&qnames, &qname, t123_));
                        }
                    } else {
                        if p::t!('try115_, p::truthy(&default_namespace)) {
                            {
                                let e = p::raised(p::t!('try115_, p::construct(T::ValueError, Args::from([__k(59)]))));
                                break 'try115_ Err(e);
                            }
                        }
                        let t124_ = qname.clone();
                        p::t!('try115_, p::setitem(&qnames, &qname, t124_));
                    }
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r116_ {
                    Ok(()) => {}
                    Err(e117_) => {
                        if e117_.is(T::TypeError) {
                            _raise_serialization_error(qname.clone())?;
                        } else {
                            return Err(e117_);
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let mut it125_ = p::iter(&p::call_method(&elem, S::iter, Args::default())?)?;
    'l127_: while let Some(t126_) = it125_.next()? {
        elem = t126_;
        tag = p::attr(&elem, S::tag)?;
        if p::isinstance(&tag, &__g(5)?)? {
            if !p::contains(&qnames, &p::attr(&tag, S::text)?)? {
                p::call(&add_qname, Args::from([p::attr(&tag, S::text)?]))?;
            }
        } else {
            if p::is_a(&tag, T::Str) {
                if !p::contains(&qnames, &tag)? {
                    p::call(&add_qname, Args::from([tag.clone()]))?;
                }
            } else {
                if (!tag.is_none() && !p::same(&tag, &Comment__f()) && !p::same(&tag, &__g(4)?)) {
                    _raise_serialization_error(tag.clone())?;
                }
            }
        }
        let mut it128_ = p::iter(&p::call_method(&elem, S::items, Args::default())?)?;
        'l130_: while let Some(t129_) = it128_.next()? {
            let [t131_, t132_] = p::unpack::<2>(&t129_)?;
            key = t131_;
            value = t132_;
            if p::isinstance(&key, &__g(5)?)? {
                key = p::attr(&key, S::text)?;
            }
            if !p::contains(&qnames, &key)? {
                p::call(&add_qname, Args::from([key.clone()]))?;
            }
            if (p::isinstance(&value, &__g(5)?)? && !p::contains(&qnames, &p::attr(&value, S::text)?)?) {
                p::call(&add_qname, Args::from([p::attr(&value, S::text)?]))?;
            }
        }
        text = p::attr(&elem, S::text)?;
        if (p::isinstance(&text, &__g(5)?)? && !p::contains(&qnames, &p::attr(&text, S::text)?)?) {
            p::call(&add_qname, Args::from([p::attr(&text, S::text)?]))?;
        }
    }
    return Ok(Val::tuple([qnames.clone(), namespaces.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _namespaces__v(a: &mut [Val]) -> R {
    _namespaces(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _namespaces__D: p::FnDef = p::FnDef {
    name: "_namespaces",
    qualname: "_namespaces",
    module: __NAME,
    params: &[(S::elem, p::Kind::Normal), (S::default_namespace, p::Kind::Normal)],
};
pub fn _namespaces__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&_namespaces__D, _namespaces__v, vec![Val::Unbound, Val::None]))
}
pub fn _serialize_xml_lambda_138(mut x: Val) -> R {
    Ok(p::at(&x, 1i64)?)
}
fn _serialize_xml_lambda_138__v(a: &mut [Val]) -> R {
    _serialize_xml_lambda_138(std::mem::take(&mut a[0]))
}
static _serialize_xml_lambda_138__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_serialize_xml.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal)],
};
pub fn _serialize_xml(
    mut write: Val,
    mut elem: Val,
    mut qnames: Val,
    mut namespaces: Val,
    mut short_empty_elements: Val,
    mut kwargs: Val,
) -> R {
    let mut tag = Val::Unbound;
    let mut text = Val::Unbound;
    let mut e = Val::Unbound;
    let mut items = Val::Unbound;
    let mut v = Val::Unbound;
    let mut k = Val::Unbound;
    tag = p::attr(&elem, S::tag)?;
    text = p::attr(&elem, S::text)?;
    if p::same(&tag, &Comment__f()) {
        p::call(&write, Args::from([p::modulo(&__k(60), &text)?]))?;
    } else {
        if p::same(&tag, &ProcessingInstruction__f()) {
            p::call(&write, Args::from([p::modulo(&__k(61), &text)?]))?;
        } else {
            tag = p::getitem(&qnames, &tag)?;
            if tag.is_none() {
                if p::truthy(&text)? {
                    p::call(&write, Args::from([_escape_cdata(text.clone())?]))?;
                }
                let mut it133_ = p::iter(&elem)?;
                'l135_: while let Some(t134_) = it133_.next()? {
                    e = t134_;
                    _serialize_xml(
                        write.clone(),
                        e.clone(),
                        qnames.clone(),
                        Val::None,
                        short_empty_elements.clone(),
                        Val::dict(Default::default()),
                    )?;
                }
            } else {
                p::call(&write, Args::from([p::add(&__k(62), &tag)?]))?;
                items = Val::list(p::to_vec(&p::call_method(&elem, S::items, Args::default())?)?);
                if (p::truthy(&items)? || p::truthy(&namespaces)?) {
                    if p::truthy(&namespaces)? {
                        let mut it136_ = p::iter(&p::builtins::sorted(
                            Args::from([p::call_method(&namespaces, S::items, Args::default())?]).with(
                                S::key,
                                p::Func::plain(&_serialize_xml_lambda_138__D, _serialize_xml_lambda_138__v, vec![]),
                            ),
                        )?)?;
                        'l139_: while let Some(t137_) = it136_.next()? {
                            let [t140_, t141_] = p::unpack::<2>(&t137_)?;
                            v = t140_;
                            k = t141_;
                            if p::truthy(&k)? {
                                k = p::add(&__k(63), &k)?;
                            }
                            p::call(
                                &write,
                                Args::from([p::modulo(
                                    &__k(64),
                                    &Val::tuple([k.clone(), _escape_attrib(v.clone())?]),
                                )?]),
                            )?;
                        }
                    }
                    let mut it142_ = p::iter(&items)?;
                    'l144_: while let Some(t143_) = it142_.next()? {
                        let [t145_, t146_] = p::unpack::<2>(&t143_)?;
                        k = t145_;
                        v = t146_;
                        if p::isinstance(&k, &__g(5)?)? {
                            k = p::attr(&k, S::text)?;
                        }
                        if p::isinstance(&v, &__g(5)?)? {
                            v = p::getitem(&qnames, &p::attr(&v, S::text)?)?;
                        } else {
                            v = _escape_attrib(v.clone())?;
                        }
                        p::call(
                            &write,
                            Args::from([p::modulo(&__k(65), &Val::tuple([p::getitem(&qnames, &k)?, v.clone()]))?]),
                        )?;
                    }
                }
                if (p::truthy(&text)? || (p::len(&elem)? != 0) || !p::truthy(&short_empty_elements)?) {
                    p::call(&write, Args::from([__k(66)]))?;
                    if p::truthy(&text)? {
                        p::call(&write, Args::from([_escape_cdata(text.clone())?]))?;
                    }
                    let mut it147_ = p::iter(&elem)?;
                    'l149_: while let Some(t148_) = it147_.next()? {
                        e = t148_;
                        _serialize_xml(
                            write.clone(),
                            e.clone(),
                            qnames.clone(),
                            Val::None,
                            short_empty_elements.clone(),
                            Val::dict(Default::default()),
                        )?;
                    }
                    p::call(&write, Args::from([p::add(&p::add(&__k(67), &tag)?, &__k(66))?]))?;
                } else {
                    p::call(&write, Args::from([__k(68)]))?;
                }
            }
        }
    }
    if p::truthy(&p::attr(&elem, S::tail)?)? {
        p::call(&write, Args::from([_escape_cdata(p::attr(&elem, S::tail)?)?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _serialize_xml__v(a: &mut [Val]) -> R {
    _serialize_xml(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static _serialize_xml__D: p::FnDef = p::FnDef {
    name: "_serialize_xml",
    qualname: "_serialize_xml",
    module: __NAME,
    params: &[
        (S::write, p::Kind::Normal),
        (S::elem, p::Kind::Normal),
        (S::qnames, p::Kind::Normal),
        (S::namespaces, p::Kind::Normal),
        (S::short_empty_elements, p::Kind::Normal),
        (S::kwargs, p::Kind::Keywords),
    ],
};
pub fn _serialize_xml__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&_serialize_xml__D, _serialize_xml__v, vec![]))
}
pub fn _serialize_html_lambda_155(mut x: Val) -> R {
    Ok(p::at(&x, 1i64)?)
}
fn _serialize_html_lambda_155__v(a: &mut [Val]) -> R {
    _serialize_html_lambda_155(std::mem::take(&mut a[0]))
}
static _serialize_html_lambda_155__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_serialize_html.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal)],
};
pub fn _serialize_html(mut write: Val, mut elem: Val, mut qnames: Val, mut namespaces: Val, mut kwargs: Val) -> R {
    let mut tag = Val::Unbound;
    let mut text = Val::Unbound;
    let mut e = Val::Unbound;
    let mut items = Val::Unbound;
    let mut v = Val::Unbound;
    let mut k = Val::Unbound;
    let mut ltag = Val::Unbound;
    tag = p::attr(&elem, S::tag)?;
    text = p::attr(&elem, S::text)?;
    if p::same(&tag, &Comment__f()) {
        p::call(&write, Args::from([p::modulo(&__k(60), &_escape_cdata(text.clone())?)?]))?;
    } else {
        if p::same(&tag, &ProcessingInstruction__f()) {
            p::call(&write, Args::from([p::modulo(&__k(61), &_escape_cdata(text.clone())?)?]))?;
        } else {
            tag = p::getitem(&qnames, &tag)?;
            if tag.is_none() {
                if p::truthy(&text)? {
                    p::call(&write, Args::from([_escape_cdata(text.clone())?]))?;
                }
                let mut it150_ = p::iter(&elem)?;
                'l152_: while let Some(t151_) = it150_.next()? {
                    e = t151_;
                    _serialize_html(
                        write.clone(),
                        e.clone(),
                        qnames.clone(),
                        Val::None,
                        Val::dict(Default::default()),
                    )?;
                }
            } else {
                p::call(&write, Args::from([p::add(&__k(62), &tag)?]))?;
                items = Val::list(p::to_vec(&p::call_method(&elem, S::items, Args::default())?)?);
                if (p::truthy(&items)? || p::truthy(&namespaces)?) {
                    if p::truthy(&namespaces)? {
                        let mut it153_ = p::iter(&p::builtins::sorted(
                            Args::from([p::call_method(&namespaces, S::items, Args::default())?]).with(
                                S::key,
                                p::Func::plain(&_serialize_html_lambda_155__D, _serialize_html_lambda_155__v, vec![]),
                            ),
                        )?)?;
                        'l156_: while let Some(t154_) = it153_.next()? {
                            let [t157_, t158_] = p::unpack::<2>(&t154_)?;
                            v = t157_;
                            k = t158_;
                            if p::truthy(&k)? {
                                k = p::add(&__k(63), &k)?;
                            }
                            p::call(
                                &write,
                                Args::from([p::modulo(
                                    &__k(64),
                                    &Val::tuple([k.clone(), _escape_attrib(v.clone())?]),
                                )?]),
                            )?;
                        }
                    }
                    let mut it159_ = p::iter(&items)?;
                    'l161_: while let Some(t160_) = it159_.next()? {
                        let [t162_, t163_] = p::unpack::<2>(&t160_)?;
                        k = t162_;
                        v = t163_;
                        if p::isinstance(&k, &__g(5)?)? {
                            k = p::attr(&k, S::text)?;
                        }
                        if p::isinstance(&v, &__g(5)?)? {
                            v = p::getitem(&qnames, &p::attr(&v, S::text)?)?;
                        } else {
                            v = _escape_attrib_html(v.clone())?;
                        }
                        p::call(
                            &write,
                            Args::from([p::modulo(&__k(65), &Val::tuple([p::getitem(&qnames, &k)?, v.clone()]))?]),
                        )?;
                    }
                }
                p::call(&write, Args::from([__k(66)]))?;
                ltag = p::call_method(&tag, S::lower, Args::default())?;
                if p::truthy(&text)? {
                    if (p::eq_str(&ltag, "script")? || p::eq_str(&ltag, "style")?) {
                        p::call(&write, Args::from([text.clone()]))?;
                    } else {
                        p::call(&write, Args::from([_escape_cdata(text.clone())?]))?;
                    }
                }
                let mut it164_ = p::iter(&elem)?;
                'l166_: while let Some(t165_) = it164_.next()? {
                    e = t165_;
                    _serialize_html(
                        write.clone(),
                        e.clone(),
                        qnames.clone(),
                        Val::None,
                        Val::dict(Default::default()),
                    )?;
                }
                if !p::contains(&__g(8)?, &ltag)? {
                    p::call(&write, Args::from([p::add(&p::add(&__k(67), &tag)?, &__k(66))?]))?;
                }
            }
        }
    }
    if p::truthy(&p::attr(&elem, S::tail)?)? {
        p::call(&write, Args::from([_escape_cdata(p::attr(&elem, S::tail)?)?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _serialize_html__v(a: &mut [Val]) -> R {
    _serialize_html(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _serialize_html__D: p::FnDef = p::FnDef {
    name: "_serialize_html",
    qualname: "_serialize_html",
    module: __NAME,
    params: &[
        (S::write, p::Kind::Normal),
        (S::elem, p::Kind::Normal),
        (S::qnames, p::Kind::Normal),
        (S::namespaces, p::Kind::Normal),
        (S::kwargs, p::Kind::Keywords),
    ],
};
pub fn _serialize_html__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&_serialize_html__D, _serialize_html__v, vec![]))
}
pub fn _serialize_text(mut write: Val, mut elem: Val) -> R {
    let mut part = Val::Unbound;
    let mut it167_ = p::iter(&p::call_method(&elem, S::itertext, Args::default())?)?;
    'l169_: while let Some(t168_) = it167_.next()? {
        part = t168_;
        p::call(&write, Args::from([part.clone()]))?;
    }
    if p::truthy(&p::attr(&elem, S::tail)?)? {
        p::call(&write, Args::from([p::attr(&elem, S::tail)?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _serialize_text__v(a: &mut [Val]) -> R {
    _serialize_text(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _serialize_text__D: p::FnDef = p::FnDef {
    name: "_serialize_text",
    qualname: "_serialize_text",
    module: __NAME,
    params: &[(S::write, p::Kind::Normal), (S::elem, p::Kind::Normal)],
};
pub fn _serialize_text__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&_serialize_text__D, _serialize_text__v, vec![]))
}
pub fn register_namespace(mut prefix: Val, mut uri: Val) -> R {
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    if p::truthy(&p::re::match_(Args::from([__k(72), prefix.clone()]))?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(73)]))?);
            return Err(e);
        }
    }
    let mut it171_ = p::iter(&Val::list(p::to_vec(&p::call_method(&__g(10)?, S::items, Args::default())?)?))?;
    'l173_: while let Some(t172_) = it171_.next()? {
        let [t174_, t175_] = p::unpack::<2>(&t172_)?;
        k = t174_;
        v = t175_;
        if (p::eq(&k, &uri)? || p::eq(&v, &prefix)?) {
            p::delitem(&__g(10)?, &k.clone())?;
        }
    }
    let t176_ = prefix.clone();
    p::setitem(&__g(10)?, &uri, t176_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn register_namespace__v(a: &mut [Val]) -> R {
    register_namespace(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static register_namespace__D: p::FnDef = p::FnDef {
    name: "register_namespace",
    qualname: "register_namespace",
    module: __NAME,
    params: &[(S::prefix, p::Kind::Normal), (S::uri, p::Kind::Normal)],
};
pub fn register_namespace__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&register_namespace__D, register_namespace__v, vec![]))
}
pub fn _raise_serialization_error(mut text: Val) -> R {
    {
        let e = p::raised(p::construct(
            T::TypeError,
            Args::from([p::modulo(
                &__k(86),
                &Val::tuple([text.clone(), p::attr(&Val::Class(p::class_of(&text)), S::__name__)?]),
            )?]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _raise_serialization_error__v(a: &mut [Val]) -> R {
    _raise_serialization_error(std::mem::take(&mut a[0]))
}
static _raise_serialization_error__D: p::FnDef = p::FnDef {
    name: "_raise_serialization_error",
    qualname: "_raise_serialization_error",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _raise_serialization_error__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_raise_serialization_error__D, _raise_serialization_error__v, vec![]))
}
pub fn _escape_cdata(mut text: Val) -> R {
    let r180_: R<()> = 'try179_: {
        if p::t!('try179_, p::contains(&text, &__k(87))) {
            text = p::t!('try179_, p::call_method(&text, S::replace, Args::from([__k(87), __k(88)])));
        }
        if p::t!('try179_, p::contains(&text, &__k(62))) {
            text = p::t!('try179_, p::call_method(&text, S::replace, Args::from([__k(62), __k(89)])));
        }
        if p::t!('try179_, p::contains(&text, &__k(66))) {
            text = p::t!('try179_, p::call_method(&text, S::replace, Args::from([__k(66), __k(90)])));
        }
        return Ok(text.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r180_ {
        Ok(()) => {}
        Err(e181_) => {
            if (e181_.is(T::TypeError) || e181_.is(T::AttributeError)) {
                _raise_serialization_error(text.clone())?;
            } else {
                return Err(e181_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _escape_cdata__v(a: &mut [Val]) -> R {
    _escape_cdata(std::mem::take(&mut a[0]))
}
static _escape_cdata__D: p::FnDef = p::FnDef {
    name: "_escape_cdata",
    qualname: "_escape_cdata",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _escape_cdata__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&_escape_cdata__D, _escape_cdata__v, vec![]))
}
pub fn _escape_attrib(mut text: Val) -> R {
    let r183_: R<()> = 'try182_: {
        if p::t!('try182_, p::contains(&text, &__k(87))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(87), __k(88)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(62))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(62), __k(89)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(66))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(66), __k(90)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(91))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(91), __k(92)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(93))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(93), __k(94)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(52))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(52), __k(95)])));
        }
        if p::t!('try182_, p::contains(&text, &__k(96))) {
            text = p::t!('try182_, p::call_method(&text, S::replace, Args::from([__k(96), __k(97)])));
        }
        return Ok(text.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r183_ {
        Ok(()) => {}
        Err(e184_) => {
            if (e184_.is(T::TypeError) || e184_.is(T::AttributeError)) {
                _raise_serialization_error(text.clone())?;
            } else {
                return Err(e184_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _escape_attrib__v(a: &mut [Val]) -> R {
    _escape_attrib(std::mem::take(&mut a[0]))
}
static _escape_attrib__D: p::FnDef = p::FnDef {
    name: "_escape_attrib",
    qualname: "_escape_attrib",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _escape_attrib__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&_escape_attrib__D, _escape_attrib__v, vec![]))
}
pub fn _escape_attrib_html(mut text: Val) -> R {
    let r186_: R<()> = 'try185_: {
        if p::t!('try185_, p::contains(&text, &__k(87))) {
            text = p::t!('try185_, p::call_method(&text, S::replace, Args::from([__k(87), __k(88)])));
        }
        if p::t!('try185_, p::contains(&text, &__k(66))) {
            text = p::t!('try185_, p::call_method(&text, S::replace, Args::from([__k(66), __k(90)])));
        }
        if p::t!('try185_, p::contains(&text, &__k(91))) {
            text = p::t!('try185_, p::call_method(&text, S::replace, Args::from([__k(91), __k(92)])));
        }
        return Ok(text.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r186_ {
        Ok(()) => {}
        Err(e187_) => {
            if (e187_.is(T::TypeError) || e187_.is(T::AttributeError)) {
                _raise_serialization_error(text.clone())?;
            } else {
                return Err(e187_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _escape_attrib_html__v(a: &mut [Val]) -> R {
    _escape_attrib_html(std::mem::take(&mut a[0]))
}
static _escape_attrib_html__D: p::FnDef = p::FnDef {
    name: "_escape_attrib_html",
    qualname: "_escape_attrib_html",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _escape_attrib_html__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_escape_attrib_html__D, _escape_attrib_html__v, vec![]))
}
pub fn tostring(
    mut element: Val,
    mut encoding: Val,
    mut method: Val,
    mut xml_declaration: Val,
    mut default_namespace: Val,
    mut short_empty_elements: Val,
) -> R {
    let mut stream = Val::Unbound;
    stream = (if p::eq_str(&encoding, "unicode")? {
        p::io::StringIO(Args::default())?
    } else {
        p::io::BytesIO(Args::default())?
    });
    p::call_method(
        &p::call(&__g(6)?, Args::from([element.clone()]))?,
        S::write,
        Args::from([stream.clone(), encoding.clone()])
            .with(S::xml_declaration, xml_declaration.clone())
            .with(S::default_namespace, default_namespace.clone())
            .with(S::method, method.clone())
            .with(S::short_empty_elements, short_empty_elements.clone()),
    )?;
    return Ok(p::call_method(&stream, S::getvalue, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tostring__v(a: &mut [Val]) -> R {
    tostring(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static tostring__D: p::FnDef = p::FnDef {
    name: "tostring",
    qualname: "tostring",
    module: __NAME,
    params: &[
        (S::element, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::method, p::Kind::Normal),
        (S::xml_declaration, p::Kind::KeywordOnly),
        (S::default_namespace, p::Kind::KeywordOnly),
        (S::short_empty_elements, p::Kind::KeywordOnly),
    ],
};
pub fn tostring__f() -> Val {
    p::cached(&__G, 33, || {
        p::Func::plain(
            &tostring__D,
            tostring__v,
            vec![Val::Unbound, Val::None, Val::None, Val::None, Val::None, Val::Bool(true)],
        )
    })
}
pub fn _ListDataStream___init___188(mut self_: Val, mut lst: Val) -> R {
    let t189_ = lst.clone();
    p::set_attr(&self_, S::lst, t189_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ListDataStream___init___188__v(a: &mut [Val]) -> R {
    _ListDataStream___init___188(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _ListDataStream___init___188__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_ListDataStream.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::lst, p::Kind::Normal)],
};
pub fn _ListDataStream_writable_190(mut self_: Val) -> R {
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ListDataStream_writable_190__v(a: &mut [Val]) -> R {
    _ListDataStream_writable_190(std::mem::take(&mut a[0]))
}
static _ListDataStream_writable_190__D: p::FnDef = p::FnDef {
    name: "writable",
    qualname: "_ListDataStream.writable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ListDataStream_seekable_191(mut self_: Val) -> R {
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ListDataStream_seekable_191__v(a: &mut [Val]) -> R {
    _ListDataStream_seekable_191(std::mem::take(&mut a[0]))
}
static _ListDataStream_seekable_191__D: p::FnDef = p::FnDef {
    name: "seekable",
    qualname: "_ListDataStream.seekable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ListDataStream_write_192(mut self_: Val, mut b: Val) -> R {
    p::call_method(&p::attr(&self_, S::lst)?, S::append, Args::from([b.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ListDataStream_write_192__v(a: &mut [Val]) -> R {
    _ListDataStream_write_192(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _ListDataStream_write_192__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "_ListDataStream.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn _ListDataStream_tell_193(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::lst)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ListDataStream_tell_193__v(a: &mut [Val]) -> R {
    _ListDataStream_tell_193(std::mem::take(&mut a[0]))
}
static _ListDataStream_tell_193__D: p::FnDef =
    p::FnDef { name: "tell", qualname: "_ListDataStream.tell", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn tostringlist(
    mut element: Val,
    mut encoding: Val,
    mut method: Val,
    mut xml_declaration: Val,
    mut default_namespace: Val,
    mut short_empty_elements: Val,
) -> R {
    let mut lst = Val::Unbound;
    let mut stream = Val::Unbound;
    lst = Val::list(vec![]);
    stream = p::call(&__g(11)?, Args::from([lst.clone()]))?;
    p::call_method(
        &p::call(&__g(6)?, Args::from([element.clone()]))?,
        S::write,
        Args::from([stream.clone(), encoding.clone()])
            .with(S::xml_declaration, xml_declaration.clone())
            .with(S::default_namespace, default_namespace.clone())
            .with(S::method, method.clone())
            .with(S::short_empty_elements, short_empty_elements.clone()),
    )?;
    return Ok(lst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tostringlist__v(a: &mut [Val]) -> R {
    tostringlist(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static tostringlist__D: p::FnDef = p::FnDef {
    name: "tostringlist",
    qualname: "tostringlist",
    module: __NAME,
    params: &[
        (S::element, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::method, p::Kind::Normal),
        (S::xml_declaration, p::Kind::KeywordOnly),
        (S::default_namespace, p::Kind::KeywordOnly),
        (S::short_empty_elements, p::Kind::KeywordOnly),
    ],
};
pub fn tostringlist__f() -> Val {
    p::cached(&__G, 34, || {
        p::Func::plain(
            &tostringlist__D,
            tostringlist__v,
            vec![Val::Unbound, Val::None, Val::None, Val::None, Val::None, Val::Bool(true)],
        )
    })
}
pub fn dump(mut elem: Val) -> R {
    let mut tail = Val::Unbound;
    if !p::isinstance(&elem, &__g(6)?)? {
        elem = p::call(&__g(6)?, Args::from([elem.clone()]))?;
    }
    p::call_method(&elem, S::write, Args::from([__k(98)]).with(S::encoding, __k(99)))?;
    tail = p::attr(&p::call_method(&elem, S::getroot, Args::default())?, S::tail)?;
    if (!p::truthy(&tail)? || !p::eq_str(&p::at(&tail, (-1i64))?, "\n")?) {
        p::call_method(&__k(98), S::write, Args::from([__k(52)]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn dump__v(a: &mut [Val]) -> R {
    dump(std::mem::take(&mut a[0]))
}
static dump__D: p::FnDef =
    p::FnDef { name: "dump", qualname: "dump", module: __NAME, params: &[(S::elem, p::Kind::Normal)] };
pub fn dump__f() -> Val {
    p::cached(&__G, 35, || p::Func::plain(&dump__D, dump__v, vec![]))
}
static indent__indent_children_195__D: p::FnDef = p::FnDef {
    name: "_indent_children",
    qualname: "indent.<locals>._indent_children",
    module: __NAME,
    params: &[(S::elem, p::Kind::Normal), (S::level, p::Kind::Normal)],
};
pub fn indent(mut tree: Val, mut space: Val, mut level: Val) -> R {
    let mut indentations = Val::Unbound;
    let mut _indent_children = Val::Unbound;
    if p::isinstance(&tree, &__g(6)?)? {
        tree = p::call_method(&tree, S::getroot, Args::default())?;
    }
    if p::lt(&level, 0i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s194_ = String::new();
                    s194_.push_str("Initial indentation level must be >= 0, got ");
                    p::piece(&mut s194_, &level, ' ', "")?;
                    Val::str(s194_)
                }]),
            )?);
            return Err(e);
        }
    }
    if !(p::len(&tree)? != 0) {
        return Ok(Val::None);
    }
    indentations = Val::list(vec![p::add(&__k(52), &p::mul(&level, &space)?)?]);
    _indent_children = {
        let indentations = indentations.clone();
        let space = space.clone();
        p::Func::closure(
            &indent__indent_children_195__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut indentations = indentations.clone();
                let mut space = space.clone();
                let this__ = this__.clone();
                let mut elem = std::mem::take(&mut a__[0]);
                let mut level = std::mem::take(&mut a__[1]);
                let mut child_level = Val::Unbound;
                let mut child_indentation = Val::Unbound;
                let mut child = Val::Unbound;
                child_level = p::add(&level, 1i64)?;
                let r197_: R<()> = 'try196_: {
                    child_indentation = p::t!('try196_, p::getitem(&indentations, &child_level));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r197_ {
                    Ok(()) => {}
                    Err(e198_) => {
                        if e198_.is(T::IndexError) {
                            child_indentation = p::add(&p::getitem(&indentations, &level)?, &space)?;
                            p::call_method(&indentations, S::append, Args::from([child_indentation.clone()]))?;
                        } else {
                            return Err(e198_);
                        }
                    }
                }
                if (!p::truthy(&p::attr(&elem, S::text)?)?
                    || !p::truthy(&p::call_method(&p::attr(&elem, S::text)?, S::strip, Args::default())?)?)
                {
                    let t199_ = child_indentation.clone();
                    p::set_attr(&elem, S::text, t199_)?;
                }
                let mut it200_ = p::iter(&elem)?;
                'l202_: while let Some(t201_) = it200_.next()? {
                    child = t201_;
                    if (p::len(&child)? != 0) {
                        p::call(&this__, Args::from([child.clone(), child_level.clone()]))?;
                    }
                    if (!p::truthy(&p::attr(&child, S::tail)?)?
                        || !p::truthy(&p::call_method(&p::attr(&child, S::tail)?, S::strip, Args::default())?)?)
                    {
                        let t203_ = child_indentation.clone();
                        p::set_attr(&child, S::tail, t203_)?;
                    }
                }
                if !p::truthy(&p::call_method(
                    &p::attr(&(*p::bound(&child, "child")?), S::tail)?,
                    S::strip,
                    Args::default(),
                )?)? {
                    let t204_ = p::getitem(&indentations, &level)?;
                    p::set_attr(&(*p::bound(&child, "child")?), S::tail, t204_)?;
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    p::call(&_indent_children, Args::from([tree.clone(), Val::Int(0i64)]))?;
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
    params: &[(S::tree, p::Kind::Normal), (S::space, p::Kind::Normal), (S::level, p::Kind::Normal)],
};
pub fn indent__f() -> Val {
    p::cached(&__G, 36, || p::Func::plain(&indent__D, indent__v, vec![Val::Unbound, Val::str("  "), Val::Int(0i64)]))
}
pub fn parse(mut source: Val, mut parser: Val) -> R {
    let mut tree = Val::Unbound;
    tree = p::call(&__g(6)?, Args::default())?;
    p::call_method(&tree, S::parse, Args::from([source.clone(), parser.clone()]))?;
    return Ok(tree.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse__v(a: &mut [Val]) -> R {
    parse(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static parse__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "parse",
    module: __NAME,
    params: &[(S::source, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn parse__f() -> Val {
    p::cached(&__G, 37, || p::Func::plain(&parse__D, parse__v, vec![Val::Unbound, Val::None]))
}
static iterparse_iterator_205__D: p::FnDef = p::FnDef {
    name: "iterator",
    qualname: "iterparse.<locals>.iterator",
    module: __NAME,
    params: &[(S::source, p::Kind::Normal)],
};
static iterparse_IterParseIterator___del___210__D: p::FnDef = p::FnDef {
    name: "__del__",
    qualname: "iterparse.<locals>.IterParseIterator.__del__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn iterparse(mut source: Val, mut events: Val, mut parser: Val) -> R {
    let source = p::Cell::new(source);
    let mut pullparser = Val::Unbound;
    let close_source = p::Cell::empty();
    let mut iterator = Val::Unbound;
    let mut IterParseIterator = Val::Unbound;
    let mut it = Val::Unbound;
    let wr = p::Cell::empty();
    pullparser = p::call(&__g(12)?, Args::default().with(S::events, events.clone()).with(S::_parser, parser.clone()))?;
    if !p::has_attr(&source.get("source")?, S::read)? {
        source.set(p::call(&__k(36), Args::from([source.get("source")?, __k(37)]))?);
        close_source.set(Val::Bool(true));
    } else {
        close_source.set(Val::Bool(false));
    }
    iterator = {
        let close_source = close_source.clone();
        let pullparser = pullparser.clone();
        let wr = wr.clone();
        p::Func::closure(
            &iterparse_iterator_205__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut close_source = close_source.clone();
                let mut pullparser = pullparser.clone();
                let mut wr = wr.clone();
                let mut source = std::mem::take(&mut a__[0]);
                Ok(p::generator(async move |y__: p::Yield| -> R {
                    let mut data = Val::Unbound;
                    let mut root = Val::Unbound;
                    let mut it = Val::Unbound;
                    let f207_ = 'fin206_: {
                        'l208_: loop {
                            p::f!('fin206_, y__.from(&p::f!('fin206_, p::call_method(&pullparser, S::read_events, Args::default()))).await);
                            data = p::f!('fin206_, p::call_method(&source, S::read, Args::from([Val::Int(16384i64)])));
                            if !p::f!('fin206_, p::truthy(&data)) {
                                break 'l208_;
                            }
                            p::f!('fin206_, p::call_method(&pullparser, S::feed, Args::from([data.clone()])));
                        }
                        root = p::f!('fin206_, p::call_method(&pullparser, S::_close_and_return_root, Args::default()));
                        p::f!('fin206_, y__.from(&p::f!('fin206_, p::call_method(&pullparser, S::read_events, Args::default()))).await);
                        it = p::f!('fin206_, p::call(&p::f!('fin206_, wr.get("wr")), Args::default()));
                        if !it.is_none() {
                            let t209_ = root.clone();
                            p::f!('fin206_, p::set_attr(&it, S::root, t209_));
                        }
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    if p::truthy(&close_source.get("close_source")?)? {
                        p::call_method(&source, S::close, Args::default())?;
                    }
                    match f207_ {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            return Err(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                }))
            },
            vec![],
        )
    };
    IterParseIterator = {
        let mut ns = p::Namespace::default();
        ns.set(S::__next__, p::attr(&p::call(&iterator, Args::from([source.get("source")?]))?, S::__next__)?);
        ns.set(S::__del__, {
            let close_source = close_source.clone();
            let source = source.clone();
            p::Func::closure(
                &iterparse_IterParseIterator___del___210__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut close_source = close_source.clone();
                    let mut source = source.clone();
                    let mut self_ = std::mem::take(&mut a__[0]);
                    if p::truthy(&close_source.get("close_source")?)? {
                        p::call_method(&source.get("source")?, S::close, Args::default())?;
                    }
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        });
        let made =
            p::build_class("IterParseIterator", "iterparse.<locals>.IterParseIterator", __NAME, vec![__k(100)], ns)?;
        made
    };
    it = p::call(&IterParseIterator, Args::default())?;
    let t211_ = Val::None;
    p::set_attr(&it, S::root, t211_)?;
    wr.set(p::weak::r#ref(Args::from([it.clone()]))?);
    return Ok(it.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn iterparse__v(a: &mut [Val]) -> R {
    iterparse(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static iterparse__D: p::FnDef = p::FnDef {
    name: "iterparse",
    qualname: "iterparse",
    module: __NAME,
    params: &[(S::source, p::Kind::Normal), (S::events, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn iterparse__f() -> Val {
    p::cached(&__G, 38, || p::Func::plain(&iterparse__D, iterparse__v, vec![Val::Unbound, Val::None, Val::None]))
}
pub fn XMLPullParser___init___212(mut self_: Val, mut events: Val, mut _parser: Val) -> R {
    let t213_ = p::call(&__k(101), Args::default())?;
    p::set_attr(&self_, S::_events_queue, t213_)?;
    let t214_ = {
        let t215_ = _parser.clone();
        if !p::truthy(&t215_)? {
            p::call(&__g(15)?, Args::default().with(S::target, p::call(&__g(14)?, Args::default())?))?
        } else {
            t215_
        }
    };
    p::set_attr(&self_, S::_parser, t214_)?;
    if events.is_none() {
        events = __k(102);
    }
    p::call_method(
        &p::attr(&self_, S::_parser)?,
        S::_setevents,
        Args::from([p::attr(&self_, S::_events_queue)?, events.clone()]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLPullParser___init___212__v(a: &mut [Val]) -> R {
    XMLPullParser___init___212(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLPullParser___init___212__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "XMLPullParser.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::events, p::Kind::Normal), (S::_parser, p::Kind::KeywordOnly)],
};
pub fn XMLPullParser_feed_216(mut self_: Val, mut data: Val) -> R {
    let mut exc = Val::Unbound;
    if p::attr(&self_, S::_parser)?.is_none() {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(103)]))?);
            return Err(e);
        }
    }
    if p::truthy(&data)? {
        let r218_: R<()> = 'try217_: {
            p::t!('try217_, p::call_method(&p::t!('try217_, p::attr(&self_, S::_parser)), S::feed, Args::from([data.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r218_ {
            Ok(()) => {}
            Err(e219_) => {
                if e219_.is(T::SyntaxError) {
                    exc = e219_.val();
                    p::call_method(&p::attr(&self_, S::_events_queue)?, S::append, Args::from([exc.clone()]))?;
                    exc = Val::Unbound;
                } else {
                    return Err(e219_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLPullParser_feed_216__v(a: &mut [Val]) -> R {
    XMLPullParser_feed_216(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLPullParser_feed_216__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "XMLPullParser.feed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn XMLPullParser__close_and_return_root_220(mut self_: Val) -> R {
    let mut root = Val::Unbound;
    root = p::call_method(&p::attr(&self_, S::_parser)?, S::close, Args::default())?;
    let t221_ = Val::None;
    p::set_attr(&self_, S::_parser, t221_)?;
    return Ok(root.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLPullParser__close_and_return_root_220__v(a: &mut [Val]) -> R {
    XMLPullParser__close_and_return_root_220(std::mem::take(&mut a[0]))
}
static XMLPullParser__close_and_return_root_220__D: p::FnDef = p::FnDef {
    name: "_close_and_return_root",
    qualname: "XMLPullParser._close_and_return_root",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn XMLPullParser_close_222(mut self_: Val) -> R {
    p::call_method(&self_, S::_close_and_return_root, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLPullParser_close_222__v(a: &mut [Val]) -> R {
    XMLPullParser_close_222(std::mem::take(&mut a[0]))
}
static XMLPullParser_close_222__D: p::FnDef =
    p::FnDef { name: "close", qualname: "XMLPullParser.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn XMLPullParser_read_events_223(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut events = Val::Unbound;
        let mut event = Val::Unbound;
        events = p::attr(&self_, S::_events_queue)?;
        'l224_: while p::truthy(&events)? {
            event = p::call_method(&events, S::popleft, Args::default())?;
            if p::is_a(&event, T::Exception) {
                {
                    let e = p::raised(event.clone());
                    return Err(e);
                }
            } else {
                y__.give(event.clone()).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn XMLPullParser_read_events_223__v(a: &mut [Val]) -> R {
    XMLPullParser_read_events_223(std::mem::take(&mut a[0]))
}
static XMLPullParser_read_events_223__D: p::FnDef = p::FnDef {
    name: "read_events",
    qualname: "XMLPullParser.read_events",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn XMLPullParser_flush_225(mut self_: Val) -> R {
    if p::attr(&self_, S::_parser)?.is_none() {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(104)]))?);
            return Err(e);
        }
    }
    p::call_method(&p::attr(&self_, S::_parser)?, S::flush, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLPullParser_flush_225__v(a: &mut [Val]) -> R {
    XMLPullParser_flush_225(std::mem::take(&mut a[0]))
}
static XMLPullParser_flush_225__D: p::FnDef =
    p::FnDef { name: "flush", qualname: "XMLPullParser.flush", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn XML(mut text: Val, mut parser: Val) -> R {
    if !p::truthy(&parser)? {
        parser = p::call(&__g(15)?, Args::default().with(S::target, p::call(&__g(14)?, Args::default())?))?;
    }
    p::call_method(&parser, S::feed, Args::from([text.clone()]))?;
    return Ok(p::call_method(&parser, S::close, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XML__v(a: &mut [Val]) -> R {
    XML(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XML__D: p::FnDef = p::FnDef {
    name: "XML",
    qualname: "XML",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn XML__f() -> Val {
    p::cached(&__G, 39, || p::Func::plain(&XML__D, XML__v, vec![Val::Unbound, Val::None]))
}
pub fn XMLID(mut text: Val, mut parser: Val) -> R {
    let mut tree = Val::Unbound;
    let mut ids = Val::Unbound;
    let mut elem = Val::Unbound;
    let mut id = Val::Unbound;
    if !p::truthy(&parser)? {
        parser = p::call(&__g(15)?, Args::default().with(S::target, p::call(&__g(14)?, Args::default())?))?;
    }
    p::call_method(&parser, S::feed, Args::from([text.clone()]))?;
    tree = p::call_method(&parser, S::close, Args::default())?;
    ids = Val::dict(Default::default());
    let mut it226_ = p::iter(&p::call_method(&tree, S::iter, Args::default())?)?;
    'l228_: while let Some(t227_) = it226_.next()? {
        elem = t227_;
        id = p::call_method(&elem, S::get, Args::from([__k(105)]))?;
        if p::truthy(&id)? {
            let t229_ = elem.clone();
            p::setitem(&ids, &id, t229_)?;
        }
    }
    return Ok(Val::tuple([tree.clone(), ids.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLID__v(a: &mut [Val]) -> R {
    XMLID(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLID__D: p::FnDef = p::FnDef {
    name: "XMLID",
    qualname: "XMLID",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn XMLID__f() -> Val {
    p::cached(&__G, 40, || p::Func::plain(&XMLID__D, XMLID__v, vec![Val::Unbound, Val::None]))
}
pub fn fromstringlist(mut sequence: Val, mut parser: Val) -> R {
    let mut text = Val::Unbound;
    if !p::truthy(&parser)? {
        parser = p::call(&__g(15)?, Args::default().with(S::target, p::call(&__g(14)?, Args::default())?))?;
    }
    let mut it230_ = p::iter(&sequence)?;
    'l232_: while let Some(t231_) = it230_.next()? {
        text = t231_;
        p::call_method(&parser, S::feed, Args::from([text.clone()]))?;
    }
    return Ok(p::call_method(&parser, S::close, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn fromstringlist__v(a: &mut [Val]) -> R {
    fromstringlist(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static fromstringlist__D: p::FnDef = p::FnDef {
    name: "fromstringlist",
    qualname: "fromstringlist",
    module: __NAME,
    params: &[(S::sequence, p::Kind::Normal), (S::parser, p::Kind::Normal)],
};
pub fn fromstringlist__f() -> Val {
    p::cached(&__G, 41, || p::Func::plain(&fromstringlist__D, fromstringlist__v, vec![Val::Unbound, Val::None]))
}
pub fn TreeBuilder___init___233(
    mut self_: Val,
    mut element_factory: Val,
    mut comment_factory: Val,
    mut pi_factory: Val,
    mut insert_comments: Val,
    mut insert_pis: Val,
) -> R {
    let t234_ = Val::list(vec![]);
    p::set_attr(&self_, S::_data, t234_)?;
    let t235_ = Val::list(vec![]);
    p::set_attr(&self_, S::_elem, t235_)?;
    let t236_ = Val::None;
    p::set_attr(&self_, S::_last, t236_)?;
    let t237_ = Val::None;
    p::set_attr(&self_, S::_root, t237_)?;
    let t238_ = Val::None;
    p::set_attr(&self_, S::_tail, t238_)?;
    if comment_factory.is_none() {
        comment_factory = Comment__f();
    }
    let t239_ = comment_factory.clone();
    p::set_attr(&self_, S::_comment_factory, t239_)?;
    let t240_ = insert_comments.clone();
    p::set_attr(&self_, S::insert_comments, t240_)?;
    if pi_factory.is_none() {
        pi_factory = ProcessingInstruction__f();
    }
    let t241_ = pi_factory.clone();
    p::set_attr(&self_, S::_pi_factory, t241_)?;
    let t242_ = insert_pis.clone();
    p::set_attr(&self_, S::insert_pis, t242_)?;
    if element_factory.is_none() {
        element_factory = __g(3)?;
    }
    let t243_ = element_factory.clone();
    p::set_attr(&self_, S::_factory, t243_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder___init___233__v(a: &mut [Val]) -> R {
    TreeBuilder___init___233(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static TreeBuilder___init___233__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "TreeBuilder.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::element_factory, p::Kind::Normal),
        (S::comment_factory, p::Kind::KeywordOnly),
        (S::pi_factory, p::Kind::KeywordOnly),
        (S::insert_comments, p::Kind::KeywordOnly),
        (S::insert_pis, p::Kind::KeywordOnly),
    ],
};
pub fn TreeBuilder_close_244(mut self_: Val) -> R {
    if !p::eq(p::len(&p::attr(&self_, S::_elem)?)?, 0i64)? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(106)])).unwrap_or_else(|e| e.val())));
    }
    if !!p::attr(&self_, S::_root)?.is_none() {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(107)])).unwrap_or_else(|e| e.val())));
    }
    return Ok(p::attr(&self_, S::_root)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_close_244__v(a: &mut [Val]) -> R {
    TreeBuilder_close_244(std::mem::take(&mut a[0]))
}
static TreeBuilder_close_244__D: p::FnDef =
    p::FnDef { name: "close", qualname: "TreeBuilder.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn TreeBuilder__flush_245(mut self_: Val) -> R {
    let mut text = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_data)?)? {
        if !p::attr(&self_, S::_last)?.is_none() {
            text = p::strs::join("", &p::attr(&self_, S::_data)?)?;
            if p::truthy(&p::attr(&self_, S::_tail)?)? {
                if !p::attr(&p::attr(&self_, S::_last)?, S::tail)?.is_none() {
                    return Err(p::raised(
                        p::construct(T::AssertionError, Args::from([__k(108)])).unwrap_or_else(|e| e.val()),
                    ));
                }
                let t246_ = text.clone();
                p::set_attr(&p::attr(&self_, S::_last)?, S::tail, t246_)?;
            } else {
                if !p::attr(&p::attr(&self_, S::_last)?, S::text)?.is_none() {
                    return Err(p::raised(
                        p::construct(T::AssertionError, Args::from([__k(109)])).unwrap_or_else(|e| e.val()),
                    ));
                }
                let t247_ = text.clone();
                p::set_attr(&p::attr(&self_, S::_last)?, S::text, t247_)?;
            }
        }
        let t248_ = Val::list(vec![]);
        p::set_attr(&self_, S::_data, t248_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder__flush_245__v(a: &mut [Val]) -> R {
    TreeBuilder__flush_245(std::mem::take(&mut a[0]))
}
static TreeBuilder__flush_245__D: p::FnDef =
    p::FnDef { name: "_flush", qualname: "TreeBuilder._flush", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn TreeBuilder_data_249(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::_data)?, S::append, Args::from([data.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_data_249__v(a: &mut [Val]) -> R {
    TreeBuilder_data_249(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TreeBuilder_data_249__D: p::FnDef = p::FnDef {
    name: "data",
    qualname: "TreeBuilder.data",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn TreeBuilder_start_250(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    let mut elem = Val::Unbound;
    p::call_method(&self_, S::_flush, Args::default())?;
    let t251_ = p::call_method(&self_, S::_factory, Args::from([tag.clone(), attrs.clone()]))?;
    p::set_attr(&self_, S::_last, t251_.clone())?;
    elem = t251_;
    if p::truthy(&p::attr(&self_, S::_elem)?)? {
        p::call_method(&p::at(&p::attr(&self_, S::_elem)?, (-1i64))?, S::append, Args::from([elem.clone()]))?;
    } else {
        if p::attr(&self_, S::_root)?.is_none() {
            let t252_ = elem.clone();
            p::set_attr(&self_, S::_root, t252_)?;
        }
    }
    p::call_method(&p::attr(&self_, S::_elem)?, S::append, Args::from([elem.clone()]))?;
    let t253_ = Val::Int(0i64);
    p::set_attr(&self_, S::_tail, t253_)?;
    return Ok(elem.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_start_250__v(a: &mut [Val]) -> R {
    TreeBuilder_start_250(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static TreeBuilder_start_250__D: p::FnDef = p::FnDef {
    name: "start",
    qualname: "TreeBuilder.start",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn TreeBuilder_end_254(mut self_: Val, mut tag: Val) -> R {
    p::call_method(&self_, S::_flush, Args::default())?;
    let t255_ = p::call_method(&p::attr(&self_, S::_elem)?, S::pop, Args::default())?;
    p::set_attr(&self_, S::_last, t255_)?;
    if !p::eq(&p::attr(&p::attr(&self_, S::_last)?, S::tag)?, &tag)? {
        return Err(p::raised(
            p::construct(
                T::AssertionError,
                Args::from([p::modulo(
                    &__k(110),
                    &Val::tuple([p::attr(&p::attr(&self_, S::_last)?, S::tag)?, tag.clone()]),
                )?]),
            )
            .unwrap_or_else(|e| e.val()),
        ));
    }
    let t256_ = Val::Int(1i64);
    p::set_attr(&self_, S::_tail, t256_)?;
    return Ok(p::attr(&self_, S::_last)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_end_254__v(a: &mut [Val]) -> R {
    TreeBuilder_end_254(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TreeBuilder_end_254__D: p::FnDef = p::FnDef {
    name: "end",
    qualname: "TreeBuilder.end",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn TreeBuilder_comment_257(mut self_: Val, mut text: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_handle_single,
        Args::from([p::attr(&self_, S::_comment_factory)?, p::attr(&self_, S::insert_comments)?, text.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_comment_257__v(a: &mut [Val]) -> R {
    TreeBuilder_comment_257(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TreeBuilder_comment_257__D: p::FnDef = p::FnDef {
    name: "comment",
    qualname: "TreeBuilder.comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TreeBuilder_pi_258(mut self_: Val, mut target: Val, mut text: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_handle_single,
        Args::from([p::attr(&self_, S::_pi_factory)?, p::attr(&self_, S::insert_pis)?, target.clone(), text.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder_pi_258__v(a: &mut [Val]) -> R {
    TreeBuilder_pi_258(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static TreeBuilder_pi_258__D: p::FnDef = p::FnDef {
    name: "pi",
    qualname: "TreeBuilder.pi",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn TreeBuilder__handle_single_259(mut self_: Val, mut factory: Val, mut insert: Val, mut args: Val) -> R {
    let mut elem = Val::Unbound;
    elem = p::call(&factory, {
        let mut a260_ = Args::default();
        a260_.extend(&args)?;
        a260_
    })?;
    if p::truthy(&insert)? {
        p::call_method(&self_, S::_flush, Args::default())?;
        let t261_ = elem.clone();
        p::set_attr(&self_, S::_last, t261_)?;
        if p::truthy(&p::attr(&self_, S::_elem)?)? {
            p::call_method(&p::at(&p::attr(&self_, S::_elem)?, (-1i64))?, S::append, Args::from([elem.clone()]))?;
        }
        let t262_ = Val::Int(1i64);
        p::set_attr(&self_, S::_tail, t262_)?;
    }
    return Ok(elem.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TreeBuilder__handle_single_259__v(a: &mut [Val]) -> R {
    TreeBuilder__handle_single_259(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static TreeBuilder__handle_single_259__D: p::FnDef = p::FnDef {
    name: "_handle_single",
    qualname: "TreeBuilder._handle_single",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::factory, p::Kind::Normal),
        (S::insert, p::Kind::Normal),
        (S::args, p::Kind::Rest),
    ],
};
pub fn XMLParser___init___263(mut self_: Val, mut target: Val, mut encoding: Val) -> R {
    let mut expat = Val::Unbound;
    let mut parser = Val::Unbound;
    let r265_: R<()> = 'try264_: {
        p::t!('try264_, crate::xml::__init());
        expat = __k(111);
        #[allow(unreachable_code)]
        Ok(())
    };
    match r265_ {
        Ok(()) => {}
        Err(e266_) => {
            if e266_.is(T::ImportError) {
                let r268_: R<()> = 'try267_: {
                    expat = __k(112);
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r268_ {
                    Ok(()) => {}
                    Err(e269_) => {
                        if e269_.is(T::ImportError) {
                            {
                                let e = p::raised(p::construct(T::ImportError, Args::from([__k(113)]))?).during(&e269_);
                                return Err(e);
                            }
                        } else {
                            return Err(e269_);
                        }
                    }
                }
            } else {
                return Err(e266_);
            }
        }
    }
    parser = p::call_method(&expat, S::ParserCreate, Args::from([encoding.clone(), __k(56)]))?;
    if target.is_none() {
        target = p::call(&__g(14)?, Args::default())?;
    }
    let t270_ = parser.clone();
    p::set_attr(&self_, S::parser, t270_.clone())?;
    p::set_attr(&self_, S::_parser, t270_)?;
    let t271_ = target.clone();
    p::set_attr(&self_, S::target, t271_.clone())?;
    p::set_attr(&self_, S::_target, t271_)?;
    let t272_ = p::attr(&expat, S::error)?;
    p::set_attr(&self_, S::_error, t272_)?;
    let t273_ = Val::dict(Default::default());
    p::set_attr(&self_, S::_names, t273_)?;
    let t274_ = p::attr(&self_, S::_default)?;
    p::set_attr(&parser, S::DefaultHandlerExpand, t274_)?;
    if p::has_attr(&target, S::start)? {
        let t275_ = p::attr(&self_, S::_start)?;
        p::set_attr(&parser, S::StartElementHandler, t275_)?;
    }
    if p::has_attr(&target, S::end)? {
        let t276_ = p::attr(&self_, S::_end)?;
        p::set_attr(&parser, S::EndElementHandler, t276_)?;
    }
    if p::has_attr(&target, S::start_ns)? {
        let t277_ = p::attr(&self_, S::_start_ns)?;
        p::set_attr(&parser, S::StartNamespaceDeclHandler, t277_)?;
    }
    if p::has_attr(&target, S::end_ns)? {
        let t278_ = p::attr(&self_, S::_end_ns)?;
        p::set_attr(&parser, S::EndNamespaceDeclHandler, t278_)?;
    }
    if p::has_attr(&target, S::data)? {
        let t279_ = p::attr(&target, S::data)?;
        p::set_attr(&parser, S::CharacterDataHandler, t279_)?;
    }
    if p::has_attr(&target, S::comment)? {
        let t280_ = p::attr(&target, S::comment)?;
        p::set_attr(&parser, S::CommentHandler, t280_)?;
    }
    if p::has_attr(&target, S::pi)? {
        let t281_ = p::attr(&target, S::pi)?;
        p::set_attr(&parser, S::ProcessingInstructionHandler, t281_)?;
    }
    let t282_ = Val::Int(1i64);
    p::set_attr(&parser, S::buffer_text, t282_)?;
    let t283_ = Val::Int(1i64);
    p::set_attr(&parser, S::ordered_attributes, t283_)?;
    let t284_ = Val::None;
    p::set_attr(&self_, S::_doctype, t284_)?;
    let t285_ = Val::dict(Default::default());
    p::set_attr(&self_, S::entity, t285_)?;
    let r287_: R<()> = 'try286_: {
        let t289_ = p::t!('try286_, p::modulo(&__k(114), &p::t!('try286_, p::attr(&expat, S::version_info))));
        p::t!('try286_, p::set_attr(&self_, S::version, t289_));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r287_ {
        Ok(()) => {}
        Err(e288_) => {
            if e288_.is(T::AttributeError) {
            } else {
                return Err(e288_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser___init___263__v(a: &mut [Val]) -> R {
    XMLParser___init___263(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLParser___init___263__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "XMLParser.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::KeywordOnly), (S::encoding, p::Kind::KeywordOnly)],
};
pub fn XMLParser__setevents_handler_295(
    mut tag: Val,
    mut attrib_in: Val,
    mut event: Val,
    mut append: Val,
    mut start: Val,
) -> R {
    p::call(
        &append,
        Args::from([Val::tuple([event.clone(), p::call(&start, Args::from([tag.clone(), attrib_in.clone()]))?])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_295__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_295(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static XMLParser__setevents_handler_295__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::tag, p::Kind::Normal),
        (S::attrib_in, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::start, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_297(mut tag: Val, mut event: Val, mut append: Val, mut end: Val) -> R {
    p::call(&append, Args::from([Val::tuple([event.clone(), p::call(&end, Args::from([tag.clone()]))?])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_297__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_297(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static XMLParser__setevents_handler_297__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::tag, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::end, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_299(
    mut prefix: Val,
    mut uri: Val,
    mut event: Val,
    mut append: Val,
    mut start_ns: Val,
) -> R {
    p::call(
        &append,
        Args::from([Val::tuple([event.clone(), p::call(&start_ns, Args::from([prefix.clone(), uri.clone()]))?])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_299__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_299(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static XMLParser__setevents_handler_299__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::prefix, p::Kind::Normal),
        (S::uri, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::start_ns, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_300(mut prefix: Val, mut uri: Val, mut event: Val, mut append: Val) -> R {
    p::call(
        &append,
        Args::from([Val::tuple([
            event.clone(),
            Val::tuple([
                {
                    let t301_ = prefix.clone();
                    if !p::truthy(&t301_)? { __k(55) } else { t301_ }
                },
                {
                    let t302_ = uri.clone();
                    if !p::truthy(&t302_)? { __k(55) } else { t302_ }
                },
            ]),
        ])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_300__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_300(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static XMLParser__setevents_handler_300__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::prefix, p::Kind::Normal),
        (S::uri, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_304(mut prefix: Val, mut event: Val, mut append: Val, mut end_ns: Val) -> R {
    p::call(&append, Args::from([Val::tuple([event.clone(), p::call(&end_ns, Args::from([prefix.clone()]))?])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_304__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_304(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static XMLParser__setevents_handler_304__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::prefix, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::end_ns, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_305(mut prefix: Val, mut event: Val, mut append: Val) -> R {
    p::call(&append, Args::from([Val::tuple([event.clone(), Val::None])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_305__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_305(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLParser__setevents_handler_305__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[(S::prefix, p::Kind::Normal), (S::event, p::Kind::Normal), (S::append, p::Kind::Normal)],
};
pub fn XMLParser__setevents_handler_307(mut text: Val, mut event: Val, mut append: Val, mut self_: Val) -> R {
    p::call(
        &append,
        Args::from([Val::tuple([
            event.clone(),
            p::call_method(&p::attr(&self_, S::target)?, S::comment, Args::from([text.clone()]))?,
        ])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_307__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_307(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static XMLParser__setevents_handler_307__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::text, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::self_, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_handler_309(
    mut pi_target: Val,
    mut data: Val,
    mut event: Val,
    mut append: Val,
    mut self_: Val,
) -> R {
    p::call(
        &append,
        Args::from([Val::tuple([
            event.clone(),
            p::call_method(&p::attr(&self_, S::target)?, S::pi, Args::from([pi_target.clone(), data.clone()]))?,
        ])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_handler_309__v(a: &mut [Val]) -> R {
    XMLParser__setevents_handler_309(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static XMLParser__setevents_handler_309__D: p::FnDef = p::FnDef {
    name: "handler",
    qualname: "XMLParser._setevents.<locals>.handler",
    module: __NAME,
    params: &[
        (S::pi_target, p::Kind::Normal),
        (S::data, p::Kind::Normal),
        (S::event, p::Kind::Normal),
        (S::append, p::Kind::Normal),
        (S::self_, p::Kind::Normal),
    ],
};
pub fn XMLParser__setevents_290(mut self_: Val, mut events_queue: Val, mut events_to_report: Val) -> R {
    let mut parser = Val::Unbound;
    let mut append = Val::Unbound;
    let mut event_name = Val::Unbound;
    let mut handler = Val::Unbound;
    parser = p::attr(&self_, S::_parser)?;
    append = p::attr(&events_queue, S::append)?;
    let mut it291_ = p::iter(&events_to_report)?;
    'l293_: while let Some(t292_) = it291_.next()? {
        event_name = t292_;
        if p::eq_str(&event_name, "start")? {
            let t294_ = Val::Int(1i64);
            p::set_attr(&parser, S::ordered_attributes, t294_)?;
            handler = p::Func::plain(
                &XMLParser__setevents_handler_295__D,
                XMLParser__setevents_handler_295__v,
                vec![Val::Unbound, Val::Unbound, event_name.clone(), append.clone(), p::attr(&self_, S::_start)?],
            );
            let t296_ = handler.clone();
            p::set_attr(&parser, S::StartElementHandler, t296_)?;
        } else {
            if p::eq_str(&event_name, "end")? {
                handler = p::Func::plain(
                    &XMLParser__setevents_handler_297__D,
                    XMLParser__setevents_handler_297__v,
                    vec![Val::Unbound, event_name.clone(), append.clone(), p::attr(&self_, S::_end)?],
                );
                let t298_ = handler.clone();
                p::set_attr(&parser, S::EndElementHandler, t298_)?;
            } else {
                if p::eq_str(&event_name, "start-ns")? {
                    if p::has_attr(&p::attr(&self_, S::target)?, S::start_ns)? {
                        handler = p::Func::plain(
                            &XMLParser__setevents_handler_299__D,
                            XMLParser__setevents_handler_299__v,
                            vec![
                                Val::Unbound,
                                Val::Unbound,
                                event_name.clone(),
                                append.clone(),
                                p::attr(&self_, S::_start_ns)?,
                            ],
                        );
                    } else {
                        handler = p::Func::plain(
                            &XMLParser__setevents_handler_300__D,
                            XMLParser__setevents_handler_300__v,
                            vec![Val::Unbound, Val::Unbound, event_name.clone(), append.clone()],
                        );
                    }
                    let t303_ = handler.clone();
                    p::set_attr(&parser, S::StartNamespaceDeclHandler, t303_)?;
                } else {
                    if p::eq_str(&event_name, "end-ns")? {
                        if p::has_attr(&p::attr(&self_, S::target)?, S::end_ns)? {
                            handler = p::Func::plain(
                                &XMLParser__setevents_handler_304__D,
                                XMLParser__setevents_handler_304__v,
                                vec![Val::Unbound, event_name.clone(), append.clone(), p::attr(&self_, S::_end_ns)?],
                            );
                        } else {
                            handler = p::Func::plain(
                                &XMLParser__setevents_handler_305__D,
                                XMLParser__setevents_handler_305__v,
                                vec![Val::Unbound, event_name.clone(), append.clone()],
                            );
                        }
                        let t306_ = handler.clone();
                        p::set_attr(&parser, S::EndNamespaceDeclHandler, t306_)?;
                    } else {
                        if p::eq_str(&event_name, "comment")? {
                            handler = p::Func::plain(
                                &XMLParser__setevents_handler_307__D,
                                XMLParser__setevents_handler_307__v,
                                vec![Val::Unbound, event_name.clone(), append.clone(), self_.clone()],
                            );
                            let t308_ = handler.clone();
                            p::set_attr(&parser, S::CommentHandler, t308_)?;
                        } else {
                            if p::eq_str(&event_name, "pi")? {
                                handler = p::Func::plain(
                                    &XMLParser__setevents_handler_309__D,
                                    XMLParser__setevents_handler_309__v,
                                    vec![Val::Unbound, Val::Unbound, event_name.clone(), append.clone(), self_.clone()],
                                );
                                let t310_ = handler.clone();
                                p::set_attr(&parser, S::ProcessingInstructionHandler, t310_)?;
                            } else {
                                {
                                    let e = p::raised(p::construct(
                                        T::ValueError,
                                        Args::from([p::modulo(&__k(115), &event_name)?]),
                                    )?);
                                    return Err(e);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__setevents_290__v(a: &mut [Val]) -> R {
    XMLParser__setevents_290(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLParser__setevents_290__D: p::FnDef = p::FnDef {
    name: "_setevents",
    qualname: "XMLParser._setevents",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::events_queue, p::Kind::Normal), (S::events_to_report, p::Kind::Normal)],
};
pub fn XMLParser__raiseerror_311(mut self_: Val, mut value: Val) -> R {
    let mut err = Val::Unbound;
    err = p::call(&__g(2)?, Args::from([value.clone()]))?;
    let t312_ = p::attr(&value, S::code)?;
    p::set_attr(&err, S::code, t312_)?;
    let t313_ = Val::tuple([p::attr(&value, S::lineno)?, p::attr(&value, S::offset)?]);
    p::set_attr(&err, S::position, t313_)?;
    {
        let e = p::raised(err.clone());
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__raiseerror_311__v(a: &mut [Val]) -> R {
    XMLParser__raiseerror_311(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser__raiseerror_311__D: p::FnDef = p::FnDef {
    name: "_raiseerror",
    qualname: "XMLParser._raiseerror",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn XMLParser__fixname_314(mut self_: Val, mut key: Val) -> R {
    let mut name = Val::Unbound;
    let r316_: R<()> = 'try315_: {
        name = p::t!('try315_, p::getitem(&p::t!('try315_, p::attr(&self_, S::_names)), &key));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r316_ {
        Ok(()) => {}
        Err(e317_) => {
            if e317_.is(T::KeyError) {
                name = key.clone();
                if p::contains(&name, &__k(56))? {
                    name = p::add(&__k(116), &name)?;
                }
                let t318_ = name.clone();
                p::setitem(&p::attr(&self_, S::_names)?, &key, t318_)?;
            } else {
                return Err(e317_);
            }
        }
    }
    return Ok(name.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__fixname_314__v(a: &mut [Val]) -> R {
    XMLParser__fixname_314(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser__fixname_314__D: p::FnDef = p::FnDef {
    name: "_fixname",
    qualname: "XMLParser._fixname",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal)],
};
pub fn XMLParser__start_ns_319(mut self_: Val, mut prefix: Val, mut uri: Val) -> R {
    return Ok(p::call_method(
        &p::attr(&self_, S::target)?,
        S::start_ns,
        Args::from([
            {
                let t320_ = prefix.clone();
                if !p::truthy(&t320_)? { __k(55) } else { t320_ }
            },
            {
                let t321_ = uri.clone();
                if !p::truthy(&t321_)? { __k(55) } else { t321_ }
            },
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__start_ns_319__v(a: &mut [Val]) -> R {
    XMLParser__start_ns_319(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLParser__start_ns_319__D: p::FnDef = p::FnDef {
    name: "_start_ns",
    qualname: "XMLParser._start_ns",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefix, p::Kind::Normal), (S::uri, p::Kind::Normal)],
};
pub fn XMLParser__end_ns_322(mut self_: Val, mut prefix: Val) -> R {
    return Ok(p::call_method(
        &p::attr(&self_, S::target)?,
        S::end_ns,
        Args::from([{
            let t323_ = prefix.clone();
            if !p::truthy(&t323_)? { __k(55) } else { t323_ }
        }]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__end_ns_322__v(a: &mut [Val]) -> R {
    XMLParser__end_ns_322(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser__end_ns_322__D: p::FnDef = p::FnDef {
    name: "_end_ns",
    qualname: "XMLParser._end_ns",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefix, p::Kind::Normal)],
};
pub fn XMLParser__start_324(mut self_: Val, mut tag: Val, mut attr_list: Val) -> R {
    let mut fixname = Val::Unbound;
    let mut attrib = Val::Unbound;
    let mut i = Val::Unbound;
    fixname = p::attr(&self_, S::_fixname)?;
    tag = p::call(&fixname, Args::from([tag.clone()]))?;
    attrib = Val::dict(Default::default());
    if p::truthy(&attr_list)? {
        let mut it325_ = p::range_iter(&[Val::Int(0i64), Val::Int(p::len(&attr_list)?), Val::Int(2i64)])?;
        'l327_: while let Some(t326_) = it325_.next()? {
            i = t326_;
            let t328_ = p::getitem(&attr_list, &p::add(&i, 1i64)?)?;
            p::setitem(&attrib, &p::call(&fixname, Args::from([p::getitem(&attr_list, &i)?]))?, t328_)?;
        }
    }
    return Ok(p::call_method(&p::attr(&self_, S::target)?, S::start, Args::from([tag.clone(), attrib.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__start_324__v(a: &mut [Val]) -> R {
    XMLParser__start_324(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static XMLParser__start_324__D: p::FnDef = p::FnDef {
    name: "_start",
    qualname: "XMLParser._start",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attr_list, p::Kind::Normal)],
};
pub fn XMLParser__end_329(mut self_: Val, mut tag: Val) -> R {
    return Ok(p::call_method(
        &p::attr(&self_, S::target)?,
        S::end,
        Args::from([p::call_method(&self_, S::_fixname, Args::from([tag.clone()]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__end_329__v(a: &mut [Val]) -> R {
    XMLParser__end_329(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser__end_329__D: p::FnDef = p::FnDef {
    name: "_end",
    qualname: "XMLParser._end",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn XMLParser__default_330(mut self_: Val, mut text: Val) -> R {
    let mut prefix = Val::Unbound;
    let mut data_handler = Val::Unbound;
    let mut err = Val::Unbound;
    let mut n = Val::Unbound;
    let mut r#type = Val::Unbound;
    let mut name = Val::Unbound;
    let mut pubid = Val::Unbound;
    let mut system = Val::Unbound;
    prefix = p::slice(&text, &Val::None, &Val::Int(1i64), &Val::None)?;
    if p::eq_str(&prefix, "&")? {
        let r332_: R<()> = 'try331_: {
            data_handler = p::t!('try331_, p::attr(&p::t!('try331_, p::attr(&self_, S::target)), S::data));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r332_ {
            Ok(()) => {}
            Err(e333_) => {
                if e333_.is(T::AttributeError) {
                    return Ok(Val::None);
                } else {
                    return Err(e333_);
                }
            }
        }
        let r335_: R<()> = 'try334_: {
            p::t!('try334_, p::call(&data_handler, Args::from([p::t!('try334_, p::getitem(&p::t!('try334_, p::attr(&self_, S::entity)), &p::t!('try334_, p::slice(&text, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None))))])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r335_ {
            Ok(()) => {}
            Err(e336_) => {
                if e336_.is(T::KeyError) {
                    crate::xml::__init()?;
                    err = p::call_method(
                        &__k(111),
                        S::error,
                        Args::from([p::modulo(
                            &__k(117),
                            &Val::tuple([
                                text.clone(),
                                p::attr(&p::attr(&self_, S::parser)?, S::ErrorLineNumber)?,
                                p::attr(&p::attr(&self_, S::parser)?, S::ErrorColumnNumber)?,
                            ]),
                        )?]),
                    )?;
                    let t337_ = Val::Int(11i64);
                    p::set_attr(&err, S::code, t337_)?;
                    let t338_ = p::attr(&p::attr(&self_, S::parser)?, S::ErrorLineNumber)?;
                    p::set_attr(&err, S::lineno, t338_)?;
                    let t339_ = p::attr(&p::attr(&self_, S::parser)?, S::ErrorColumnNumber)?;
                    p::set_attr(&err, S::offset, t339_)?;
                    {
                        let e = p::raised(err.clone()).during(&e336_);
                        return Err(e);
                    }
                } else {
                    return Err(e336_);
                }
            }
        }
    } else {
        if (p::eq_str(&prefix, "<")?
            && p::eq_str(&p::slice(&text, &Val::None, &Val::Int(9i64), &Val::None)?, "<!DOCTYPE")?)
        {
            let t340_ = Val::list(vec![]);
            p::set_attr(&self_, S::_doctype, t340_)?;
        } else {
            if !p::attr(&self_, S::_doctype)?.is_none() {
                if p::eq_str(&prefix, ">")? {
                    let t341_ = Val::None;
                    p::set_attr(&self_, S::_doctype, t341_)?;
                    return Ok(Val::None);
                }
                text = p::call_method(&text, S::strip, Args::default())?;
                if !p::truthy(&text)? {
                    return Ok(Val::None);
                }
                p::call_method(&p::attr(&self_, S::_doctype)?, S::append, Args::from([text.clone()]))?;
                n = Val::Int(p::len(&p::attr(&self_, S::_doctype)?)?);
                if p::gt(&n, 2i64)? {
                    r#type = p::at(&p::attr(&self_, S::_doctype)?, 1i64)?;
                    if (p::eq_str(&r#type, "PUBLIC")? && p::eq(&n, 4i64)?) {
                        let t342_ = p::attr(&self_, S::_doctype)?;
                        let [t343_, t344_, t345_, t346_] = p::unpack::<4>(&t342_)?;
                        name = t343_;
                        r#type = t344_;
                        pubid = t345_;
                        system = t346_;
                        if p::truthy(&pubid)? {
                            pubid = p::slice(&pubid, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?;
                        }
                    } else {
                        if (p::eq_str(&r#type, "SYSTEM")? && p::eq(&n, 3i64)?) {
                            let t347_ = p::attr(&self_, S::_doctype)?;
                            let [t348_, t349_, t350_] = p::unpack::<3>(&t347_)?;
                            name = t348_;
                            r#type = t349_;
                            system = t350_;
                            pubid = Val::None;
                        } else {
                            return Ok(Val::None);
                        }
                    }
                    if p::has_attr(&p::attr(&self_, S::target)?, S::doctype)? {
                        p::call_method(
                            &p::attr(&self_, S::target)?,
                            S::doctype,
                            Args::from([
                                name.clone(),
                                pubid.clone(),
                                p::slice(&system, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?,
                            ]),
                        )?;
                    } else {
                        if p::has_attr(&self_, S::doctype)? {
                            p::weak::warnings::warn(Args::from([__k(118), __k(119)]))?;
                        }
                    }
                    let t351_ = Val::None;
                    p::set_attr(&self_, S::_doctype, t351_)?;
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser__default_330__v(a: &mut [Val]) -> R {
    XMLParser__default_330(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser__default_330__D: p::FnDef = p::FnDef {
    name: "_default",
    qualname: "XMLParser._default",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn XMLParser_feed_352(mut self_: Val, mut data: Val) -> R {
    let mut v = Val::Unbound;
    let r354_: R<()> = 'try353_: {
        p::t!('try353_, p::call_method(&p::t!('try353_, p::attr(&self_, S::parser)), S::Parse, Args::from([data.clone(), Val::Bool(false)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r354_ {
        Ok(()) => {}
        Err(e355_) => {
            if e355_.matches(&p::attr(&self_, S::_error)?)? {
                v = e355_.val();
                p::call_method(&self_, S::_raiseerror, Args::from([v.clone()]))?;
                v = Val::Unbound;
            } else {
                return Err(e355_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn XMLParser_feed_352__v(a: &mut [Val]) -> R {
    XMLParser_feed_352(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static XMLParser_feed_352__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "XMLParser.feed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn XMLParser_close_356(mut self_: Val) -> R {
    let mut v = Val::Unbound;
    let mut close_handler = Val::Unbound;
    let r358_: R<()> = 'try357_: {
        p::t!('try357_, p::call_method(&p::t!('try357_, p::attr(&self_, S::parser)), S::Parse, Args::from([__k(120), Val::Bool(true)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r358_ {
        Ok(()) => {}
        Err(e359_) => {
            if e359_.matches(&p::attr(&self_, S::_error)?)? {
                v = e359_.val();
                p::call_method(&self_, S::_raiseerror, Args::from([v.clone()]))?;
                v = Val::Unbound;
            } else {
                return Err(e359_);
            }
        }
    }
    let f361_ = 'fin360_: {
        let r363_: R<()> = 'try362_: {
            close_handler = p::t!('try362_, p::attr(&p::t!('try362_, p::attr(&self_, S::target)), S::close));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r363_ {
            Ok(()) => {
                break 'fin360_ p::Flow::Return(p::f!('fin360_, p::call(&close_handler, Args::default())));
            }
            Err(e364_) => {
                if e364_.is(T::AttributeError) {
                } else {
                    break 'fin360_ p::Flow::Raise(e364_);
                }
            }
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    p::del_attr(&self_, S::parser)?;
    p::del_attr(&self_, S::_parser)?;
    p::del_attr(&self_, S::target)?;
    p::del_attr(&self_, S::_target)?;
    match f361_ {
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
fn XMLParser_close_356__v(a: &mut [Val]) -> R {
    XMLParser_close_356(std::mem::take(&mut a[0]))
}
static XMLParser_close_356__D: p::FnDef =
    p::FnDef { name: "close", qualname: "XMLParser.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn XMLParser_flush_365(mut self_: Val) -> R {
    let mut was_enabled = Val::Unbound;
    let mut v = Val::Unbound;
    was_enabled = p::call_method(&p::attr(&self_, S::parser)?, S::GetReparseDeferralEnabled, Args::default())?;
    let f367_ = 'fin366_: {
        let r369_: R<()> = 'try368_: {
            p::t!('try368_, p::call_method(&p::t!('try368_, p::attr(&self_, S::parser)), S::SetReparseDeferralEnabled, Args::from([Val::Bool(false)])));
            p::t!('try368_, p::call_method(&p::t!('try368_, p::attr(&self_, S::parser)), S::Parse, Args::from([__k(120), Val::Bool(false)])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r369_ {
            Ok(()) => {}
            Err(e370_) => {
                if p::f!('fin366_, e370_.matches(&p::f!('fin366_, p::attr(&self_, S::_error)))) {
                    v = e370_.val();
                    p::f!('fin366_, p::call_method(&self_, S::_raiseerror, Args::from([v.clone()])));
                    v = Val::Unbound;
                } else {
                    break 'fin366_ p::Flow::Raise(e370_);
                }
            }
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    p::call_method(&p::attr(&self_, S::parser)?, S::SetReparseDeferralEnabled, Args::from([was_enabled.clone()]))?;
    match f367_ {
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
fn XMLParser_flush_365__v(a: &mut [Val]) -> R {
    XMLParser_flush_365(std::mem::take(&mut a[0]))
}
static XMLParser_flush_365__D: p::FnDef =
    p::FnDef { name: "flush", qualname: "XMLParser.flush", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn canonicalize(mut xml_data: Val, mut out: Val, mut from_file: Val, mut options: Val) -> R {
    let mut sio = Val::Unbound;
    let mut parser = Val::Unbound;
    if (xml_data.is_none() && from_file.is_none()) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(121)]))?);
            return Err(e);
        }
    }
    sio = Val::None;
    if out.is_none() {
        let t371_ = p::io::StringIO(Args::default())?;
        sio = t371_.clone();
        out = t371_;
    }
    parser = p::call(
        &__g(15)?,
        Args::default().with(
            S::target,
            p::call(&__g(17)?, {
                let mut a372_ = Args::default();
                a372_.push(p::attr(&out, S::write)?);
                a372_.extend_kw(&options)?;
                a372_
            })?,
        ),
    )?;
    if !xml_data.is_none() {
        p::call_method(&parser, S::feed, Args::from([xml_data.clone()]))?;
        p::call_method(&parser, S::close, Args::default())?;
    } else {
        if !from_file.is_none() {
            parse(from_file.clone(), parser.clone())?;
        }
    }
    return Ok((if !sio.is_none() { p::call_method(&sio, S::getvalue, Args::default())? } else { Val::None }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn canonicalize__v(a: &mut [Val]) -> R {
    canonicalize(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static canonicalize__D: p::FnDef = p::FnDef {
    name: "canonicalize",
    qualname: "canonicalize",
    module: __NAME,
    params: &[
        (S::xml_data, p::Kind::Normal),
        (S::out, p::Kind::KeywordOnly),
        (S::from_file, p::Kind::KeywordOnly),
        (S::options, p::Kind::Keywords),
    ],
};
pub fn canonicalize__f() -> Val {
    p::cached(&__G, 42, || {
        p::Func::plain(&canonicalize__D, canonicalize__v, vec![Val::None, Val::None, Val::None, Val::Unbound])
    })
}
pub fn C14NWriterTarget___init___373(
    mut self_: Val,
    mut write: Val,
    mut with_comments: Val,
    mut strip_text: Val,
    mut rewrite_prefixes: Val,
    mut qname_aware_tags: Val,
    mut qname_aware_attrs: Val,
    mut exclude_attrs: Val,
    mut exclude_tags: Val,
) -> R {
    let t374_ = write.clone();
    p::set_attr(&self_, S::_write, t374_)?;
    let t375_ = Val::list(vec![]);
    p::set_attr(&self_, S::_data, t375_)?;
    let t376_ = with_comments.clone();
    p::set_attr(&self_, S::_with_comments, t376_)?;
    let t377_ = strip_text.clone();
    p::set_attr(&self_, S::_strip_text, t377_)?;
    let t378_ = (if p::truthy(&exclude_attrs)? {
        p::construct(T::Set, Args::from([exclude_attrs.clone()]))?
    } else {
        Val::None
    });
    p::set_attr(&self_, S::_exclude_attrs, t378_)?;
    let t379_ =
        (if p::truthy(&exclude_tags)? { p::construct(T::Set, Args::from([exclude_tags.clone()]))? } else { Val::None });
    p::set_attr(&self_, S::_exclude_tags, t379_)?;
    let t380_ = rewrite_prefixes.clone();
    p::set_attr(&self_, S::_rewrite_prefixes, t380_)?;
    if p::truthy(&qname_aware_tags)? {
        let t381_ = p::construct(T::Set, Args::from([qname_aware_tags.clone()]))?;
        p::set_attr(&self_, S::_qname_aware_tags, t381_)?;
    } else {
        let t382_ = Val::None;
        p::set_attr(&self_, S::_qname_aware_tags, t382_)?;
    }
    if p::truthy(&qname_aware_attrs)? {
        let t383_ = p::attr(&p::construct(T::Set, Args::from([qname_aware_attrs.clone()]))?, S::intersection)?;
        p::set_attr(&self_, S::_find_qname_aware_attrs, t383_)?;
    } else {
        let t384_ = Val::None;
        p::set_attr(&self_, S::_find_qname_aware_attrs, t384_)?;
    }
    let t385_ = Val::list(vec![Val::list(vec![__k(124)])]);
    p::set_attr(&self_, S::_declared_ns_stack, t385_)?;
    let t386_ = Val::list(vec![]);
    p::set_attr(&self_, S::_ns_stack, t386_)?;
    if !p::truthy(&rewrite_prefixes)? {
        p::call_method(
            &p::attr(&self_, S::_ns_stack)?,
            S::append,
            Args::from([Val::list(p::to_vec(&p::call_method(&__g(10)?, S::items, Args::default())?)?)]),
        )?;
    }
    p::call_method(&p::attr(&self_, S::_ns_stack)?, S::append, Args::from([Val::list(vec![])]))?;
    let t387_ = Val::dict(Default::default());
    p::set_attr(&self_, S::_prefix_map, t387_)?;
    let t388_ = Val::list(vec![Val::Bool(false)]);
    p::set_attr(&self_, S::_preserve_space, t388_)?;
    let t389_ = Val::None;
    p::set_attr(&self_, S::_pending_start, t389_)?;
    let t390_ = Val::Bool(false);
    p::set_attr(&self_, S::_root_seen, t390_)?;
    let t391_ = Val::Bool(false);
    p::set_attr(&self_, S::_root_done, t391_)?;
    let t392_ = Val::Int(0i64);
    p::set_attr(&self_, S::_ignored_depth, t392_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget___init___373__v(a: &mut [Val]) -> R {
    C14NWriterTarget___init___373(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
    )
}
static C14NWriterTarget___init___373__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "C14NWriterTarget.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::write, p::Kind::Normal),
        (S::with_comments, p::Kind::KeywordOnly),
        (S::strip_text, p::Kind::KeywordOnly),
        (S::rewrite_prefixes, p::Kind::KeywordOnly),
        (S::qname_aware_tags, p::Kind::KeywordOnly),
        (S::qname_aware_attrs, p::Kind::KeywordOnly),
        (S::exclude_attrs, p::Kind::KeywordOnly),
        (S::exclude_tags, p::Kind::KeywordOnly),
    ],
};
pub fn C14NWriterTarget__iter_namespaces_393(mut self_: Val, mut ns_stack: Val, mut _reversed: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut namespaces = Val::Unbound;
        let mut it394_ = p::iter(&p::call(&_reversed, Args::from([ns_stack.clone()]))?)?;
        'l396_: while let Some(t395_) = it394_.next()? {
            namespaces = t395_;
            if p::truthy(&namespaces)? {
                y__.from(&namespaces).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn C14NWriterTarget__iter_namespaces_393__v(a: &mut [Val]) -> R {
    C14NWriterTarget__iter_namespaces_393(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static C14NWriterTarget__iter_namespaces_393__D: p::FnDef = p::FnDef {
    name: "_iter_namespaces",
    qualname: "C14NWriterTarget._iter_namespaces",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::ns_stack, p::Kind::Normal), (S::_reversed, p::Kind::Normal)],
};
pub fn C14NWriterTarget__resolve_prefix_name_397(mut self_: Val, mut prefixed_name: Val) -> R {
    let mut prefix = Val::Unbound;
    let mut name = Val::Unbound;
    let mut uri = Val::Unbound;
    let mut p_ = Val::Unbound;
    let t398_ = p::call_method(&prefixed_name, S::split, Args::from([__k(63), Val::Int(1i64)]))?;
    let [t399_, t400_] = p::unpack::<2>(&t398_)?;
    prefix = t399_;
    name = t400_;
    let mut it401_ =
        p::iter(&p::call_method(&self_, S::_iter_namespaces, Args::from([p::attr(&self_, S::_ns_stack)?]))?)?;
    'l403_: while let Some(t402_) = it401_.next()? {
        let [t404_, t405_] = p::unpack::<2>(&t402_)?;
        uri = t404_;
        p_ = t405_;
        if p::eq(&p_, &prefix)? {
            return Ok({
                let mut s406_ = String::new();
                s406_.push_str("{");
                p::piece(&mut s406_, &uri, ' ', "")?;
                s406_.push_str("}");
                p::piece(&mut s406_, &name, ' ', "")?;
                Val::str(s406_)
            });
        }
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([{
                let mut s407_ = String::new();
                s407_.push_str("Prefix ");
                p::piece(&mut s407_, &prefix, ' ', "")?;
                s407_.push_str(" of QName \"");
                p::piece(&mut s407_, &prefixed_name, ' ', "")?;
                s407_.push_str("\" is not declared in scope");
                Val::str(s407_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget__resolve_prefix_name_397__v(a: &mut [Val]) -> R {
    C14NWriterTarget__resolve_prefix_name_397(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static C14NWriterTarget__resolve_prefix_name_397__D: p::FnDef = p::FnDef {
    name: "_resolve_prefix_name",
    qualname: "C14NWriterTarget._resolve_prefix_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefixed_name, p::Kind::Normal)],
};
pub fn C14NWriterTarget__qname_408(mut self_: Val, mut qname: Val, mut uri: Val) -> R {
    let mut tag = Val::Unbound;
    let mut prefixes_seen = Val::Unbound;
    let mut u = Val::Unbound;
    let mut prefix = Val::Unbound;
    if uri.is_none() {
        let t409_ = (if p::eq_str(&p::slice(&qname, &Val::None, &Val::Int(1i64), &Val::None)?, "{")? {
            p::call_method(
                &p::slice(&qname, &Val::Int(1i64), &Val::None, &Val::None)?,
                S::rsplit,
                Args::from([__k(56), Val::Int(1i64)]),
            )?
        } else {
            Val::tuple([__k(55), qname.clone()])
        });
        let [t410_, t411_] = p::unpack::<2>(&t409_)?;
        uri = t410_;
        tag = t411_;
    } else {
        tag = qname.clone();
    }
    prefixes_seen = Val::set(Default::default());
    let mut it412_ =
        p::iter(&p::call_method(&self_, S::_iter_namespaces, Args::from([p::attr(&self_, S::_declared_ns_stack)?]))?)?;
    'l414_: while let Some(t413_) = it412_.next()? {
        let [t415_, t416_] = p::unpack::<2>(&t413_)?;
        u = t415_;
        prefix = t416_;
        if (p::eq(&u, &uri)? && !p::contains(&prefixes_seen, &prefix)?) {
            return Ok(Val::tuple([
                (if p::truthy(&prefix)? {
                    {
                        let mut s417_ = String::new();
                        p::piece(&mut s417_, &prefix, ' ', "")?;
                        s417_.push_str(":");
                        p::piece(&mut s417_, &tag, ' ', "")?;
                        Val::str(s417_)
                    }
                } else {
                    tag.clone()
                }),
                tag.clone(),
                uri.clone(),
            ]));
        }
        p::call_method(&prefixes_seen, S::add, Args::from([prefix.clone()]))?;
    }
    if p::truthy(&p::attr(&self_, S::_rewrite_prefixes)?)? {
        if p::contains(&p::attr(&self_, S::_prefix_map)?, &uri)? {
            prefix = p::getitem(&p::attr(&self_, S::_prefix_map)?, &uri)?;
        } else {
            let t418_ = {
                let mut s419_ = String::new();
                s419_.push_str("n");
                p::piece(&mut s419_, &Val::Int(p::len(&p::attr(&self_, S::_prefix_map)?)?), ' ', "")?;
                Val::str(s419_)
            };
            prefix = t418_.clone();
            p::setitem(&p::attr(&self_, S::_prefix_map)?, &uri, t418_)?;
        }
        p::call_method(
            &p::at(&p::attr(&self_, S::_declared_ns_stack)?, (-1i64))?,
            S::append,
            Args::from([Val::tuple([uri.clone(), prefix.clone()])]),
        )?;
        return Ok(Val::tuple([
            {
                let mut s420_ = String::new();
                p::piece(&mut s420_, &prefix, ' ', "")?;
                s420_.push_str(":");
                p::piece(&mut s420_, &tag, ' ', "")?;
                Val::str(s420_)
            },
            tag.clone(),
            uri.clone(),
        ]));
    }
    if (!p::truthy(&uri)? && !p::contains(&prefixes_seen, &__k(55))?) {
        return Ok(Val::tuple([tag.clone(), tag.clone(), uri.clone()]));
    }
    let mut it421_ =
        p::iter(&p::call_method(&self_, S::_iter_namespaces, Args::from([p::attr(&self_, S::_ns_stack)?]))?)?;
    'l423_: while let Some(t422_) = it421_.next()? {
        let [t424_, t425_] = p::unpack::<2>(&t422_)?;
        u = t424_;
        prefix = t425_;
        if p::eq(&u, &uri)? {
            p::call_method(
                &p::at(&p::attr(&self_, S::_declared_ns_stack)?, (-1i64))?,
                S::append,
                Args::from([Val::tuple([uri.clone(), prefix.clone()])]),
            )?;
            return Ok(Val::tuple([
                (if p::truthy(&prefix)? {
                    {
                        let mut s426_ = String::new();
                        p::piece(&mut s426_, &prefix, ' ', "")?;
                        s426_.push_str(":");
                        p::piece(&mut s426_, &tag, ' ', "")?;
                        Val::str(s426_)
                    }
                } else {
                    tag.clone()
                }),
                tag.clone(),
                uri.clone(),
            ]));
        }
    }
    if !p::truthy(&uri)? {
        return Ok(Val::tuple([tag.clone(), tag.clone(), uri.clone()]));
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([{
                let mut s427_ = String::new();
                s427_.push_str("Namespace \"");
                p::piece(&mut s427_, &uri, ' ', "")?;
                s427_.push_str("\" is not declared in scope");
                Val::str(s427_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget__qname_408__v(a: &mut [Val]) -> R {
    C14NWriterTarget__qname_408(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static C14NWriterTarget__qname_408__D: p::FnDef = p::FnDef {
    name: "_qname",
    qualname: "C14NWriterTarget._qname",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::qname, p::Kind::Normal), (S::uri, p::Kind::Normal)],
};
pub fn C14NWriterTarget_data_428(mut self_: Val, mut data: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::_ignored_depth)?)? {
        p::call_method(&p::attr(&self_, S::_data)?, S::append, Args::from([data.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_data_428__v(a: &mut [Val]) -> R {
    C14NWriterTarget_data_428(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static C14NWriterTarget_data_428__D: p::FnDef = p::FnDef {
    name: "data",
    qualname: "C14NWriterTarget.data",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn C14NWriterTarget__flush_429(mut self_: Val, mut _join_text: Val) -> R {
    let mut data = Val::Unbound;
    let mut args = Val::Unbound;
    let mut qname_text = Val::Unbound;
    data = p::call(&_join_text, Args::from([p::attr(&self_, S::_data)?]))?;
    p::delitem(&p::attr(&self_, S::_data)?, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?)?;
    if (p::truthy(&p::attr(&self_, S::_strip_text)?)?
        && !p::truthy(&p::at(&p::attr(&self_, S::_preserve_space)?, (-1i64))?)?)
    {
        data = p::call_method(&data, S::strip, Args::default())?;
    }
    if !p::attr(&self_, S::_pending_start)?.is_none() {
        let t430_ = p::attr(&self_, S::_pending_start)?;
        let t431_ = Val::None;
        args = t430_;
        p::set_attr(&self_, S::_pending_start, t431_)?;
        qname_text = (if (p::truthy(&data)? && p::truthy(&p::call(&__g(16)?, Args::from([data.clone()]))?)?) {
            data.clone()
        } else {
            Val::None
        });
        p::call_method(&self_, S::_start, {
            let mut a432_ = Args::default();
            a432_.extend(&args)?;
            a432_.push(qname_text.clone());
            a432_
        })?;
        if !qname_text.is_none() {
            return Ok(Val::None);
        }
    }
    if (p::truthy(&data)? && p::truthy(&p::attr(&self_, S::_root_seen)?)?) {
        p::call_method(&self_, S::_write, Args::from([_escape_cdata_c14n(data.clone())?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget__flush_429__v(a: &mut [Val]) -> R {
    C14NWriterTarget__flush_429(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static C14NWriterTarget__flush_429__D: p::FnDef = p::FnDef {
    name: "_flush",
    qualname: "C14NWriterTarget._flush",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::_join_text, p::Kind::Normal)],
};
pub fn C14NWriterTarget_start_ns_433(mut self_: Val, mut prefix: Val, mut uri: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_ignored_depth)?)? {
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_data)?)? {
        p::call_method(&self_, S::_flush, Args::default())?;
    }
    p::call_method(
        &p::at(&p::attr(&self_, S::_ns_stack)?, (-1i64))?,
        S::append,
        Args::from([Val::tuple([uri.clone(), prefix.clone()])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_start_ns_433__v(a: &mut [Val]) -> R {
    C14NWriterTarget_start_ns_433(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static C14NWriterTarget_start_ns_433__D: p::FnDef = p::FnDef {
    name: "start_ns",
    qualname: "C14NWriterTarget.start_ns",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefix, p::Kind::Normal), (S::uri, p::Kind::Normal)],
};
pub fn C14NWriterTarget_start_434(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    let mut new_namespaces = Val::Unbound;
    if (!p::attr(&self_, S::_exclude_tags)?.is_none()
        && (p::truthy(&p::attr(&self_, S::_ignored_depth)?)?
            || p::contains(&p::attr(&self_, S::_exclude_tags)?, &tag)?))
    {
        let t435_ = self_.clone();
        let t436_ = p::attr(&t435_, S::_ignored_depth)?;
        let t436_ = p::inplace(p::Op::Add, &t436_, 1i64)?;
        p::set_attr(&t435_, S::_ignored_depth, t436_)?;
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_data)?)? {
        p::call_method(&self_, S::_flush, Args::default())?;
    }
    new_namespaces = Val::list(vec![]);
    p::call_method(&p::attr(&self_, S::_declared_ns_stack)?, S::append, Args::from([new_namespaces.clone()]))?;
    if (!p::attr(&self_, S::_qname_aware_tags)?.is_none()
        && p::contains(&p::attr(&self_, S::_qname_aware_tags)?, &tag)?)
    {
        let t437_ = Val::tuple([tag.clone(), attrs.clone(), new_namespaces.clone()]);
        p::set_attr(&self_, S::_pending_start, t437_)?;
        return Ok(Val::None);
    }
    p::call_method(&self_, S::_start, Args::from([tag.clone(), attrs.clone(), new_namespaces.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_start_434__v(a: &mut [Val]) -> R {
    C14NWriterTarget_start_434(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static C14NWriterTarget_start_434__D: p::FnDef = p::FnDef {
    name: "start",
    qualname: "C14NWriterTarget.start",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn C14NWriterTarget__start_lambda_451(mut n: Val) -> R {
    Ok(p::call_method(&n, S::split, Args::from([__k(56), Val::Int(1i64)]))?)
}
fn C14NWriterTarget__start_lambda_451__v(a: &mut [Val]) -> R {
    C14NWriterTarget__start_lambda_451(std::mem::take(&mut a[0]))
}
static C14NWriterTarget__start_lambda_451__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "C14NWriterTarget._start.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal)],
};
pub fn C14NWriterTarget__start_438(
    mut self_: Val,
    mut tag: Val,
    mut attrs: Val,
    mut new_namespaces: Val,
    mut qname_text: Val,
) -> R {
    let mut qnames = Val::Unbound;
    let mut resolved_names = Val::Unbound;
    let mut qname = Val::Unbound;
    let mut qattrs = Val::Unbound;
    let mut attr_name = Val::Unbound;
    let mut value = Val::Unbound;
    let mut parse_qname = Val::Unbound;
    let mut parsed_qnames = Val::Unbound;
    let mut attr_list = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    let mut attr_qname = Val::Unbound;
    let mut uri = Val::Unbound;
    let mut space_behaviour = Val::Unbound;
    let mut write = Val::Unbound;
    if (!p::attr(&self_, S::_exclude_attrs)?.is_none() && p::truthy(&attrs)?) {
        attrs = {
            let mut d439_ = p::Dict::new();
            let mut it440_ = p::iter(&p::call_method(&attrs, S::items, Args::default())?)?;
            while let Some(t441_) = it440_.next()? {
                let mut k = Val::Unbound;
                let mut v = Val::Unbound;
                let [t442_, t443_] = p::unpack::<2>(&t441_)?;
                k = t442_;
                v = t443_;
                if !!p::contains(&p::attr(&self_, S::_exclude_attrs)?, &k)? {
                    continue;
                }
                d439_.insert(k.clone(), v.clone())?;
            }
            Val::dict(d439_)
        };
    }
    qnames = p::set_of({
        let mut v444_: Vec<Val> = vec![];
        v444_.push(tag.clone());
        p::extend_vec(&mut v444_, &attrs)?;
        v444_
    })?;
    resolved_names = Val::dict(Default::default());
    if !qname_text.is_none() {
        let t445_ = p::call_method(&self_, S::_resolve_prefix_name, Args::from([qname_text.clone()]))?;
        qname = t445_.clone();
        p::setitem(&resolved_names, &qname_text, t445_)?;
        p::call_method(&qnames, S::add, Args::from([qname.clone()]))?;
    }
    if (!p::attr(&self_, S::_find_qname_aware_attrs)?.is_none() && p::truthy(&attrs)?) {
        qattrs = p::call_method(&self_, S::_find_qname_aware_attrs, Args::from([attrs.clone()]))?;
        if p::truthy(&qattrs)? {
            let mut it446_ = p::iter(&qattrs)?;
            'l448_: while let Some(t447_) = it446_.next()? {
                attr_name = t447_;
                value = p::getitem(&attrs, &attr_name)?;
                if p::truthy(&p::call(&__g(16)?, Args::from([value.clone()]))?)? {
                    let t449_ = p::call_method(&self_, S::_resolve_prefix_name, Args::from([value.clone()]))?;
                    qname = t449_.clone();
                    p::setitem(&resolved_names, &value, t449_)?;
                    p::call_method(&qnames, S::add, Args::from([qname.clone()]))?;
                }
            }
        } else {
            qattrs = Val::None;
        }
    } else {
        qattrs = Val::None;
    }
    parse_qname = p::attr(&self_, S::_qname)?;
    parsed_qnames = {
        let mut d450_ = p::Dict::new();
        let mut it452_ = p::iter(&p::builtins::sorted(Args::from([qnames.clone()]).with(
            S::key,
            p::Func::plain(&C14NWriterTarget__start_lambda_451__D, C14NWriterTarget__start_lambda_451__v, vec![]),
        ))?)?;
        while let Some(t453_) = it452_.next()? {
            let mut n = Val::Unbound;
            n = t453_;
            d450_.insert(n.clone(), p::call(&parse_qname, Args::from([n.clone()]))?)?;
        }
        Val::dict(d450_)
    };
    if p::truthy(&new_namespaces)? {
        attr_list = {
            let mut v454_: Vec<Val> = vec![];
            let mut it455_ = p::iter(&new_namespaces)?;
            while let Some(t456_) = it455_.next()? {
                let mut uri = Val::Unbound;
                let mut prefix = Val::Unbound;
                let [t457_, t458_] = p::unpack::<2>(&t456_)?;
                uri = t457_;
                prefix = t458_;
                v454_.push(Val::tuple([
                    (if p::truthy(&prefix)? { p::add(&__k(126), &prefix)? } else { __k(127) }),
                    uri.clone(),
                ]));
            }
            Val::list(v454_)
        };
        p::call_method(&attr_list, S::sort, Args::default())?;
    } else {
        attr_list = Val::list(vec![]);
    }
    if p::truthy(&attrs)? {
        let mut it459_ =
            p::iter(&p::builtins::sorted(Args::from([p::call_method(&attrs, S::items, Args::default())?]))?)?;
        'l461_: while let Some(t460_) = it459_.next()? {
            let [t462_, t463_] = p::unpack::<2>(&t460_)?;
            k = t462_;
            v = t463_;
            if (!qattrs.is_none() && p::contains(&qattrs, &k)? && p::contains(&resolved_names, &v)?) {
                v = p::at(&p::getitem(&parsed_qnames, &p::getitem(&resolved_names, &v)?)?, 0i64)?;
            }
            let t464_ = p::getitem(&parsed_qnames, &k)?;
            let [t465_, t466_, t467_] = p::unpack::<3>(&t464_)?;
            attr_qname = t465_;
            attr_name = t466_;
            uri = t467_;
            p::call_method(
                &attr_list,
                S::append,
                Args::from([Val::tuple([
                    (if p::truthy(&uri)? { attr_qname.clone() } else { attr_name.clone() }),
                    v.clone(),
                ])]),
            )?;
        }
    }
    space_behaviour = p::call_method(&attrs, S::get, Args::from([__k(128)]))?;
    p::call_method(
        &p::attr(&self_, S::_preserve_space)?,
        S::append,
        Args::from([(if p::truthy(&space_behaviour)? {
            p::eq_v(&space_behaviour, &__k(129))?
        } else {
            p::at(&p::attr(&self_, S::_preserve_space)?, (-1i64))?
        })]),
    )?;
    write = p::attr(&self_, S::_write)?;
    p::call(&write, Args::from([p::add(&__k(62), &p::at(&p::getitem(&parsed_qnames, &tag)?, 0i64)?)?]))?;
    if p::truthy(&attr_list)? {
        p::call(
            &write,
            Args::from([p::strs::join("", &{
                let mut v468_: Vec<Val> = vec![];
                let mut it469_ = p::iter(&attr_list)?;
                while let Some(t470_) = it469_.next()? {
                    let mut k = Val::Unbound;
                    let mut v = Val::Unbound;
                    let [t471_, t472_] = p::unpack::<2>(&t470_)?;
                    k = t471_;
                    v = t472_;
                    v468_.push({
                        let mut s473_ = String::new();
                        s473_.push_str(" ");
                        p::piece(&mut s473_, &k, ' ', "")?;
                        s473_.push_str("=\"");
                        p::piece(&mut s473_, &_escape_attrib_c14n(v.clone())?, ' ', "")?;
                        s473_.push_str("\"");
                        Val::str(s473_)
                    });
                }
                Val::list(v468_)
            })?]),
        )?;
    }
    p::call(&write, Args::from([__k(66)]))?;
    if !qname_text.is_none() {
        p::call(
            &write,
            Args::from([_escape_cdata_c14n(p::at(
                &p::getitem(&parsed_qnames, &p::getitem(&resolved_names, &qname_text)?)?,
                0i64,
            )?)?]),
        )?;
    }
    let t474_ = Val::Bool(true);
    p::set_attr(&self_, S::_root_seen, t474_)?;
    p::call_method(&p::attr(&self_, S::_ns_stack)?, S::append, Args::from([Val::list(vec![])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget__start_438__v(a: &mut [Val]) -> R {
    C14NWriterTarget__start_438(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static C14NWriterTarget__start_438__D: p::FnDef = p::FnDef {
    name: "_start",
    qualname: "C14NWriterTarget._start",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::tag, p::Kind::Normal),
        (S::attrs, p::Kind::Normal),
        (S::new_namespaces, p::Kind::Normal),
        (S::qname_text, p::Kind::Normal),
    ],
};
pub fn C14NWriterTarget_end_475(mut self_: Val, mut tag: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_ignored_depth)?)? {
        let t476_ = self_.clone();
        let t477_ = p::attr(&t476_, S::_ignored_depth)?;
        let t477_ = p::inplace(p::Op::Sub, &t477_, 1i64)?;
        p::set_attr(&t476_, S::_ignored_depth, t477_)?;
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_data)?)? {
        p::call_method(&self_, S::_flush, Args::default())?;
    }
    p::call_method(
        &self_,
        S::_write,
        Args::from([{
            let mut s478_ = String::new();
            s478_.push_str("</");
            p::piece(
                &mut s478_,
                &p::at(&p::call_method(&self_, S::_qname, Args::from([tag.clone()]))?, 0i64)?,
                ' ',
                "",
            )?;
            s478_.push_str(">");
            Val::str(s478_)
        }]),
    )?;
    p::call_method(&p::attr(&self_, S::_preserve_space)?, S::pop, Args::default())?;
    let t479_ = p::eq_v(p::len(&p::attr(&self_, S::_preserve_space)?)?, 1i64)?;
    p::set_attr(&self_, S::_root_done, t479_)?;
    p::call_method(&p::attr(&self_, S::_declared_ns_stack)?, S::pop, Args::default())?;
    p::call_method(&p::attr(&self_, S::_ns_stack)?, S::pop, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_end_475__v(a: &mut [Val]) -> R {
    C14NWriterTarget_end_475(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static C14NWriterTarget_end_475__D: p::FnDef = p::FnDef {
    name: "end",
    qualname: "C14NWriterTarget.end",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn C14NWriterTarget_comment_480(mut self_: Val, mut text: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::_with_comments)?)? {
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_ignored_depth)?)? {
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_root_done)?)? {
        p::call_method(&self_, S::_write, Args::from([__k(52)]))?;
    } else {
        if (p::truthy(&p::attr(&self_, S::_root_seen)?)? && p::truthy(&p::attr(&self_, S::_data)?)?) {
            p::call_method(&self_, S::_flush, Args::default())?;
        }
    }
    p::call_method(
        &self_,
        S::_write,
        Args::from([{
            let mut s481_ = String::new();
            s481_.push_str("<!--");
            p::piece(&mut s481_, &_escape_cdata_c14n(text.clone())?, ' ', "")?;
            s481_.push_str("-->");
            Val::str(s481_)
        }]),
    )?;
    if !p::truthy(&p::attr(&self_, S::_root_seen)?)? {
        p::call_method(&self_, S::_write, Args::from([__k(52)]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_comment_480__v(a: &mut [Val]) -> R {
    C14NWriterTarget_comment_480(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static C14NWriterTarget_comment_480__D: p::FnDef = p::FnDef {
    name: "comment",
    qualname: "C14NWriterTarget.comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn C14NWriterTarget_pi_482(mut self_: Val, mut target: Val, mut data: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_ignored_depth)?)? {
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_root_done)?)? {
        p::call_method(&self_, S::_write, Args::from([__k(52)]))?;
    } else {
        if (p::truthy(&p::attr(&self_, S::_root_seen)?)? && p::truthy(&p::attr(&self_, S::_data)?)?) {
            p::call_method(&self_, S::_flush, Args::default())?;
        }
    }
    p::call_method(
        &self_,
        S::_write,
        Args::from([(if p::truthy(&data)? {
            {
                let mut s483_ = String::new();
                s483_.push_str("<?");
                p::piece(&mut s483_, &target, ' ', "")?;
                s483_.push_str(" ");
                p::piece(&mut s483_, &_escape_cdata_c14n(data.clone())?, ' ', "")?;
                s483_.push_str("?>");
                Val::str(s483_)
            }
        } else {
            {
                let mut s484_ = String::new();
                s484_.push_str("<?");
                p::piece(&mut s484_, &target, ' ', "")?;
                s484_.push_str("?>");
                Val::str(s484_)
            }
        })]),
    )?;
    if !p::truthy(&p::attr(&self_, S::_root_seen)?)? {
        p::call_method(&self_, S::_write, Args::from([__k(52)]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn C14NWriterTarget_pi_482__v(a: &mut [Val]) -> R {
    C14NWriterTarget_pi_482(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static C14NWriterTarget_pi_482__D: p::FnDef = p::FnDef {
    name: "pi",
    qualname: "C14NWriterTarget.pi",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn _escape_cdata_c14n(mut text: Val) -> R {
    let r486_: R<()> = 'try485_: {
        if p::t!('try485_, p::contains(&text, &__k(87))) {
            text = p::t!('try485_, p::call_method(&text, S::replace, Args::from([__k(87), __k(88)])));
        }
        if p::t!('try485_, p::contains(&text, &__k(62))) {
            text = p::t!('try485_, p::call_method(&text, S::replace, Args::from([__k(62), __k(89)])));
        }
        if p::t!('try485_, p::contains(&text, &__k(66))) {
            text = p::t!('try485_, p::call_method(&text, S::replace, Args::from([__k(66), __k(90)])));
        }
        if p::t!('try485_, p::contains(&text, &__k(93))) {
            text = p::t!('try485_, p::call_method(&text, S::replace, Args::from([__k(93), __k(130)])));
        }
        return Ok(text.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r486_ {
        Ok(()) => {}
        Err(e487_) => {
            if (e487_.is(T::TypeError) || e487_.is(T::AttributeError)) {
                _raise_serialization_error(text.clone())?;
            } else {
                return Err(e487_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _escape_cdata_c14n__v(a: &mut [Val]) -> R {
    _escape_cdata_c14n(std::mem::take(&mut a[0]))
}
static _escape_cdata_c14n__D: p::FnDef = p::FnDef {
    name: "_escape_cdata_c14n",
    qualname: "_escape_cdata_c14n",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _escape_cdata_c14n__f() -> Val {
    p::cached(&__G, 43, || p::Func::plain(&_escape_cdata_c14n__D, _escape_cdata_c14n__v, vec![]))
}
pub fn _escape_attrib_c14n(mut text: Val) -> R {
    let r489_: R<()> = 'try488_: {
        if p::t!('try488_, p::contains(&text, &__k(87))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(87), __k(88)])));
        }
        if p::t!('try488_, p::contains(&text, &__k(62))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(62), __k(89)])));
        }
        if p::t!('try488_, p::contains(&text, &__k(91))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(91), __k(92)])));
        }
        if p::t!('try488_, p::contains(&text, &__k(96))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(96), __k(131)])));
        }
        if p::t!('try488_, p::contains(&text, &__k(52))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(52), __k(132)])));
        }
        if p::t!('try488_, p::contains(&text, &__k(93))) {
            text = p::t!('try488_, p::call_method(&text, S::replace, Args::from([__k(93), __k(130)])));
        }
        return Ok(text.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r489_ {
        Ok(()) => {}
        Err(e490_) => {
            if (e490_.is(T::TypeError) || e490_.is(T::AttributeError)) {
                _raise_serialization_error(text.clone())?;
            } else {
                return Err(e490_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _escape_attrib_c14n__v(a: &mut [Val]) -> R {
    _escape_attrib_c14n(std::mem::take(&mut a[0]))
}
static _escape_attrib_c14n__D: p::FnDef = p::FnDef {
    name: "_escape_attrib_c14n",
    qualname: "_escape_attrib_c14n",
    module: __NAME,
    params: &[(S::text, p::Kind::Normal)],
};
pub fn _escape_attrib_c14n__f() -> Val {
    p::cached(&__G, 44, || p::Func::plain(&_escape_attrib_c14n__D, _escape_attrib_c14n__v, vec![]))
}
