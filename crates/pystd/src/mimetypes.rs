//! `mimetypes`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "mimetypes";
fn __part0() -> R<()> {
    crate::posixpath::__init()?;
    crate::urllib::__init()?;
    crate::urllib::parse::__init()?;
    let r2_: R<()> = 'try1_: {
        break 'try1_ Err(p::exc(T::ModuleNotFoundError, "No module named '_winapi'"));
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
    let r5_: R<()> = 'try4_: {
        break 'try4_ Err(p::exc(T::ModuleNotFoundError, "No module named 'winreg'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if e6_.is(T::ImportError) {
                __set(1, Val::None);
            } else {
                return Err(e6_);
            }
        }
    }
    __set(
        2,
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
        ]),
    );
    if p::eq_str(&__k(13), "win32")? {
        __set(3, Val::list(vec![]));
    } else {
        __set(3, Val::list(vec![__k(14), __k(15), __k(16), __k(17), __k(18), __k(19), __k(20), __k(19), __k(21)]));
    }
    __set(4, Val::Bool(false));
    __set(5, Val::None);
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &MimeTypes___init___7__D,
                MimeTypes___init___7__v,
                vec![Val::Unbound, __k(22), Val::Bool(true)],
            ),
        );
        ns.set(
            S::add_type,
            p::Func::plain(
                &MimeTypes_add_type_25__D,
                MimeTypes_add_type_25__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::guess_type,
            p::Func::plain(
                &MimeTypes_guess_type_27__D,
                MimeTypes_guess_type_27__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::guess_all_extensions,
            p::Func::plain(
                &MimeTypes_guess_all_extensions_39__D,
                MimeTypes_guess_all_extensions_39__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::guess_extension,
            p::Func::plain(
                &MimeTypes_guess_extension_43__D,
                MimeTypes_guess_extension_43__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::read,
            p::Func::plain(
                &MimeTypes_read_44__D,
                MimeTypes_read_44__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::readfp,
            p::Func::plain(
                &MimeTypes_readfp_49__D,
                MimeTypes_readfp_49__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::read_windows_registry,
            p::Func::plain(
                &MimeTypes_read_windows_registry_60__D,
                MimeTypes_read_windows_registry_60__v,
                vec![Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::_read_windows_registry,
            p::functools::classmethod(Args::from([p::Func::plain(
                &MimeTypes__read_windows_registry_62__D,
                MimeTypes__read_windows_registry_62__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("MimeTypes", "MimeTypes", __NAME, vec![], ns)?;
        made
    });
    _default_mime_types()?;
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
pub fn g___mimetypes_read_windows_registry() -> R {
    __g(0)
}
pub fn g___winreg() -> R {
    __g(1)
}
pub fn g____all__() -> R {
    __g(2)
}
pub fn g__knownfiles() -> R {
    __g(3)
}
pub fn g__inited() -> R {
    __g(4)
}
pub fn g___db() -> R {
    __g(5)
}
pub fn g__MimeTypes() -> R {
    __g(6)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "sys" => p::os::sys::module(),
        "posixpath" => crate::posixpath::module(),
        "urllib" => crate::urllib::module(),
        "guess_type" => guess_type__f(),
        "guess_all_extensions" => guess_all_extensions__f(),
        "guess_extension" => guess_extension__f(),
        "add_type" => add_type__f(),
        "init" => init__f(),
        "read_mime_types" => read_mime_types__f(),
        "_default_mime_types" => _default_mime_types__f(),
        "_main" => _main__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(23); static __K: p::Globals = p::Globals::new(333); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("knownfiles"),
    || Val::str("inited"),
    || Val::str("MimeTypes"),
    || Val::str("guess_type"),
    || Val::str("guess_all_extensions"),
    || Val::str("guess_extension"),
    || Val::str("add_type"),
    || Val::str("init"),
    || Val::str("read_mime_types"),
    || Val::str("suffix_map"),
    || Val::str("encodings_map"),
    || Val::str("types_map"),
    || Val::str("common_types"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::str("/etc/mime.types"),
    || Val::str("/etc/httpd/mime.types"),
    || Val::str("/etc/httpd/conf/mime.types"),
    || Val::str("/etc/apache/mime.types"),
    || Val::str("/etc/apache2/mime.types"),
    || Val::str("/usr/local/etc/httpd/conf/mime.types"),
    || Val::str("/usr/local/lib/netscape/mime.types"),
    || Val::str("/usr/local/etc/mime.types"),
    || Val::tuple([]),
    || Val::str(""),
    || p::native_attr(&p::os::module(), S::path),
    || Val::str(","),
    || Val::tuple([Val::None, Val::None]),
    || Val::str(";"),
    || Val::str("="),
    || Val::str("/"),
    || Val::str("text/plain"),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("utf-8"),
    || Val::str("."),
    || Val::str("\u{0}"),
    || Val::str("Content Type"),
    || p::tval(T::ClassMethod),
    || Val::str(".svgz"),
    || Val::str(".svg.gz"),
    || Val::str(".tgz"),
    || Val::str(".tar.gz"),
    || Val::str(".taz"),
    || Val::str(".tz"),
    || Val::str(".tbz2"),
    || Val::str(".tar.bz2"),
    || Val::str(".txz"),
    || Val::str(".tar.xz"),
    || Val::str(".gz"),
    || Val::str("gzip"),
    || Val::str(".Z"),
    || Val::str("compress"),
    || Val::str(".bz2"),
    || Val::str("bzip2"),
    || Val::str(".xz"),
    || Val::str("xz"),
    || Val::str(".br"),
    || Val::str("br"),
    || Val::str(".js"),
    || Val::str("text/javascript"),
    || Val::str(".mjs"),
    || Val::str(".json"),
    || Val::str("application/json"),
    || Val::str(".webmanifest"),
    || Val::str("application/manifest+json"),
    || Val::str(".doc"),
    || Val::str("application/msword"),
    || Val::str(".dot"),
    || Val::str(".wiz"),
    || Val::str(".nq"),
    || Val::str("application/n-quads"),
    || Val::str(".nt"),
    || Val::str("application/n-triples"),
    || Val::str(".bin"),
    || Val::str("application/octet-stream"),
    || Val::str(".a"),
    || Val::str(".dll"),
    || Val::str(".exe"),
    || Val::str(".o"),
    || Val::str(".obj"),
    || Val::str(".so"),
    || Val::str(".oda"),
    || Val::str("application/oda"),
    || Val::str(".pdf"),
    || Val::str("application/pdf"),
    || Val::str(".p7c"),
    || Val::str("application/pkcs7-mime"),
    || Val::str(".ps"),
    || Val::str("application/postscript"),
    || Val::str(".ai"),
    || Val::str(".eps"),
    || Val::str(".trig"),
    || Val::str("application/trig"),
    || Val::str(".m3u"),
    || Val::str("application/vnd.apple.mpegurl"),
    || Val::str(".m3u8"),
    || Val::str(".xls"),
    || Val::str("application/vnd.ms-excel"),
    || Val::str(".xlb"),
    || Val::str(".ppt"),
    || Val::str("application/vnd.ms-powerpoint"),
    || Val::str(".pot"),
    || Val::str(".ppa"),
    || Val::str(".pps"),
    || Val::str(".pwz"),
    || Val::str(".wasm"),
    || Val::str("application/wasm"),
    || Val::str(".bcpio"),
    || Val::str("application/x-bcpio"),
    || Val::str(".cpio"),
    || Val::str("application/x-cpio"),
    || Val::str(".csh"),
    || Val::str("application/x-csh"),
    || Val::str(".dvi"),
    || Val::str("application/x-dvi"),
    || Val::str(".gtar"),
    || Val::str("application/x-gtar"),
    || Val::str(".hdf"),
    || Val::str("application/x-hdf"),
    || Val::str(".h5"),
    || Val::str("application/x-hdf5"),
    || Val::str(".latex"),
    || Val::str("application/x-latex"),
    || Val::str(".mif"),
    || Val::str("application/x-mif"),
    || Val::str(".cdf"),
    || Val::str("application/x-netcdf"),
    || Val::str(".nc"),
    || Val::str(".p12"),
    || Val::str("application/x-pkcs12"),
    || Val::str(".pfx"),
    || Val::str(".ram"),
    || Val::str("application/x-pn-realaudio"),
    || Val::str(".pyc"),
    || Val::str("application/x-python-code"),
    || Val::str(".pyo"),
    || Val::str(".sh"),
    || Val::str("application/x-sh"),
    || Val::str(".shar"),
    || Val::str("application/x-shar"),
    || Val::str(".swf"),
    || Val::str("application/x-shockwave-flash"),
    || Val::str(".sv4cpio"),
    || Val::str("application/x-sv4cpio"),
    || Val::str(".sv4crc"),
    || Val::str("application/x-sv4crc"),
    || Val::str(".tar"),
    || Val::str("application/x-tar"),
    || Val::str(".tcl"),
    || Val::str("application/x-tcl"),
    || Val::str(".tex"),
    || Val::str("application/x-tex"),
    || Val::str(".texi"),
    || Val::str("application/x-texinfo"),
    || Val::str(".texinfo"),
    || Val::str(".roff"),
    || Val::str("application/x-troff"),
    || Val::str(".t"),
    || Val::str(".tr"),
    || Val::str(".man"),
    || Val::str("application/x-troff-man"),
    || Val::str(".me"),
    || Val::str("application/x-troff-me"),
    || Val::str(".ms"),
    || Val::str("application/x-troff-ms"),
    || Val::str(".ustar"),
    || Val::str("application/x-ustar"),
    || Val::str(".src"),
    || Val::str("application/x-wais-source"),
    || Val::str(".xsl"),
    || Val::str("application/xml"),
    || Val::str(".rdf"),
    || Val::str(".wsdl"),
    || Val::str(".xpdl"),
    || Val::str(".zip"),
    || Val::str("application/zip"),
    || Val::str(".3gp"),
    || Val::str("audio/3gpp"),
    || Val::str(".3gpp"),
    || Val::str(".3g2"),
    || Val::str("audio/3gpp2"),
    || Val::str(".3gpp2"),
    || Val::str(".aac"),
    || Val::str("audio/aac"),
    || Val::str(".adts"),
    || Val::str(".loas"),
    || Val::str(".ass"),
    || Val::str(".au"),
    || Val::str("audio/basic"),
    || Val::str(".snd"),
    || Val::str(".mp3"),
    || Val::str("audio/mpeg"),
    || Val::str(".mp2"),
    || Val::str(".opus"),
    || Val::str("audio/opus"),
    || Val::str(".aif"),
    || Val::str("audio/x-aiff"),
    || Val::str(".aifc"),
    || Val::str(".aiff"),
    || Val::str(".ra"),
    || Val::str("audio/x-pn-realaudio"),
    || Val::str(".wav"),
    || Val::str("audio/x-wav"),
    || Val::str(".avif"),
    || Val::str("image/avif"),
    || Val::str(".bmp"),
    || Val::str("image/bmp"),
    || Val::str(".gif"),
    || Val::str("image/gif"),
    || Val::str(".ief"),
    || Val::str("image/ief"),
    || Val::str(".jpg"),
    || Val::str("image/jpeg"),
    || Val::str(".jpe"),
    || Val::str(".jpeg"),
    || Val::str(".heic"),
    || Val::str("image/heic"),
    || Val::str(".heif"),
    || Val::str("image/heif"),
    || Val::str(".png"),
    || Val::str("image/png"),
    || Val::str(".svg"),
    || Val::str("image/svg+xml"),
    || Val::str(".tiff"),
    || Val::str("image/tiff"),
    || Val::str(".tif"),
    || Val::str(".ico"),
    || Val::str("image/vnd.microsoft.icon"),
    || Val::str(".ras"),
    || Val::str("image/x-cmu-raster"),
    || Val::str(".pnm"),
    || Val::str("image/x-portable-anymap"),
    || Val::str(".pbm"),
    || Val::str("image/x-portable-bitmap"),
    || Val::str(".pgm"),
    || Val::str("image/x-portable-graymap"),
    || Val::str(".ppm"),
    || Val::str("image/x-portable-pixmap"),
    || Val::str(".rgb"),
    || Val::str("image/x-rgb"),
    || Val::str(".xbm"),
    || Val::str("image/x-xbitmap"),
    || Val::str(".xpm"),
    || Val::str("image/x-xpixmap"),
    || Val::str(".xwd"),
    || Val::str("image/x-xwindowdump"),
    || Val::str(".eml"),
    || Val::str("message/rfc822"),
    || Val::str(".mht"),
    || Val::str(".mhtml"),
    || Val::str(".nws"),
    || Val::str(".css"),
    || Val::str("text/css"),
    || Val::str(".csv"),
    || Val::str("text/csv"),
    || Val::str(".html"),
    || Val::str("text/html"),
    || Val::str(".htm"),
    || Val::str(".md"),
    || Val::str("text/markdown"),
    || Val::str(".markdown"),
    || Val::str(".n3"),
    || Val::str("text/n3"),
    || Val::str(".txt"),
    || Val::str(".bat"),
    || Val::str(".c"),
    || Val::str(".h"),
    || Val::str(".ksh"),
    || Val::str(".pl"),
    || Val::str(".srt"),
    || Val::str(".rtx"),
    || Val::str("text/richtext"),
    || Val::str(".tsv"),
    || Val::str("text/tab-separated-values"),
    || Val::str(".vtt"),
    || Val::str("text/vtt"),
    || Val::str(".py"),
    || Val::str("text/x-python"),
    || Val::str(".rst"),
    || Val::str("text/x-rst"),
    || Val::str(".etx"),
    || Val::str("text/x-setext"),
    || Val::str(".sgm"),
    || Val::str("text/x-sgml"),
    || Val::str(".sgml"),
    || Val::str(".vcf"),
    || Val::str("text/x-vcard"),
    || Val::str(".xml"),
    || Val::str("text/xml"),
    || Val::str(".mp4"),
    || Val::str("video/mp4"),
    || Val::str(".mpeg"),
    || Val::str("video/mpeg"),
    || Val::str(".m1v"),
    || Val::str(".mpa"),
    || Val::str(".mpe"),
    || Val::str(".mpg"),
    || Val::str(".mov"),
    || Val::str("video/quicktime"),
    || Val::str(".qt"),
    || Val::str(".webm"),
    || Val::str("video/webm"),
    || Val::str(".avi"),
    || Val::str("video/x-msvideo"),
    || Val::str(".movie"),
    || Val::str("video/x-sgi-movie"),
    || Val::str(".rtf"),
    || Val::str("application/rtf"),
    || Val::str(".midi"),
    || Val::str("audio/midi"),
    || Val::str(".mid"),
    || Val::str("image/jpg"),
    || Val::str(".pict"),
    || Val::str("image/pict"),
    || Val::str(".pct"),
    || Val::str(".pic"),
    || Val::str(".webp"),
    || Val::str("image/webp"),
    || Val::str(".xul"),
    || Val::str("text/xul"),
    || {
        Val::str(
            "Usage: mimetypes.py [options] type\n\nOptions:\n    --help / -h       -- print this message and exit\n    --lenient / -l    -- additionally search of some common, but non-standard\n                         types.\n    --extension / -e  -- guess extension instead of type\n\nMore than one type argument may be given.\n",
        )
    },
    || p::stub("getopt.getopt"),
    || p::native_attr(&p::os::sys::module(), S::argv),
    || Val::str("hle"),
    || Val::str("help"),
    || Val::str("lenient"),
    || Val::str("extension"),
    || p::stub("getopt.error"),
    || Val::tuple([Val::str("-h"), Val::str("--help")]),
    || Val::tuple([Val::str("-l"), Val::str("--lenient")]),
    || Val::tuple([Val::str("-e"), Val::str("--extension")]),
    || Val::str("I don't know anything about type"),
    || Val::str("type:"),
    || Val::str("encoding:"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "_mimetypes_read_windows_registry",
    "_winreg",
    "__all__",
    "knownfiles",
    "inited",
    "_db",
    "MimeTypes",
    "guess_type",
    "guess_all_extensions",
    "guess_extension",
    "add_type",
    "encodings_map",
    "suffix_map",
    "types_map",
    "common_types",
    "init",
    "read_mime_types",
    "_suffix_map_default",
    "_encodings_map_default",
    "_types_map_default",
    "_common_types_default",
    "_default_mime_types",
    "_main",
];
pub fn MimeTypes___init___7(mut self_: Val, mut filenames: Val, mut strict: Val) -> R {
    let mut ext = Val::Unbound;
    let mut r#type = Val::Unbound;
    let mut name = Val::Unbound;
    if !p::truthy(&__g(4)?)? {
        init(Val::None)?;
    }
    let t8_ = p::call_method(&p::no_name("_encodings_map_default")?, S::copy, Args::default())?;
    p::set_attr(&self_, S::encodings_map, t8_)?;
    let t9_ = p::call_method(&p::no_name("_suffix_map_default")?, S::copy, Args::default())?;
    p::set_attr(&self_, S::suffix_map, t9_)?;
    let t10_ = Val::tuple([Val::dict(Default::default()), Val::dict(Default::default())]);
    p::set_attr(&self_, S::types_map, t10_)?;
    let t11_ = Val::tuple([Val::dict(Default::default()), Val::dict(Default::default())]);
    p::set_attr(&self_, S::types_map_inv, t11_)?;
    let mut it12_ = p::iter(&p::call_method(&p::no_name("_types_map_default")?, S::items, Args::default())?)?;
    'l14_: while let Some(t13_) = it12_.next()? {
        let [t15_, t16_] = p::unpack::<2>(&t13_)?;
        ext = t15_;
        r#type = t16_;
        p::call_method(&self_, S::add_type, Args::from([r#type.clone(), ext.clone(), Val::Bool(true)]))?;
    }
    let mut it17_ = p::iter(&p::call_method(&p::no_name("_common_types_default")?, S::items, Args::default())?)?;
    'l19_: while let Some(t18_) = it17_.next()? {
        let [t20_, t21_] = p::unpack::<2>(&t18_)?;
        ext = t20_;
        r#type = t21_;
        p::call_method(&self_, S::add_type, Args::from([r#type.clone(), ext.clone(), Val::Bool(false)]))?;
    }
    let mut it22_ = p::iter(&filenames)?;
    'l24_: while let Some(t23_) = it22_.next()? {
        name = t23_;
        p::call_method(&self_, S::read, Args::from([name.clone(), strict.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes___init___7__v(a: &mut [Val]) -> R {
    MimeTypes___init___7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MimeTypes.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::filenames, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes_add_type_25(mut self_: Val, mut r#type: Val, mut ext: Val, mut strict: Val) -> R {
    let mut exts = Val::Unbound;
    if !p::truthy(&r#type)? {
        return Ok(Val::None);
    }
    let t26_ = r#type.clone();
    p::setitem(&p::getitem(&p::attr(&self_, S::types_map)?, &strict)?, &ext, t26_)?;
    exts = p::call_method(
        &p::getitem(&p::attr(&self_, S::types_map_inv)?, &strict)?,
        S::setdefault,
        Args::from([r#type.clone(), Val::list(vec![])]),
    )?;
    if !p::contains(&exts, &ext)? {
        p::call_method(&exts, S::append, Args::from([ext.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_add_type_25__v(a: &mut [Val]) -> R {
    MimeTypes_add_type_25(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static MimeTypes_add_type_25__D: p::FnDef = p::FnDef {
    name: "add_type",
    qualname: "MimeTypes.add_type",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::r#type, p::Kind::Normal),
        (S::ext, p::Kind::Normal),
        (S::strict, p::Kind::Normal),
    ],
};
pub fn MimeTypes_guess_type_27(mut self_: Val, mut url: Val, mut strict: Val) -> R {
    let mut p_ = Val::Unbound;
    let mut scheme = Val::Unbound;
    let mut comma = Val::Unbound;
    let mut semi = Val::Unbound;
    let mut r#type = Val::Unbound;
    let mut base = Val::Unbound;
    let mut ext = Val::Unbound;
    let mut ext_lower = Val::Unbound;
    let mut encoding = Val::Unbound;
    let mut types_map = Val::Unbound;
    url = p::os::fspath(Args::from([url.clone()]))?;
    p_ = crate::urllib::parse::urlparse(url.clone(), __k(23), Val::Bool(true))?;
    if (p::truthy(&p::attr(&p_, S::scheme)?)? && p::gt(p::len(&p::attr(&p_, S::scheme)?)?, 1i64)?) {
        scheme = p::attr(&p_, S::scheme)?;
        url = p::attr(&p_, S::path)?;
    } else {
        scheme = Val::None;
        url = p::at(&p::call_method(&__k(24), S::splitdrive, Args::from([url.clone()]))?, 1i64)?;
    }
    if p::eq_str(&scheme, "data")? {
        comma = p::call_method(&url, S::find, Args::from([__k(25)]))?;
        if p::lt(&comma, 0i64)? {
            return Ok(__k(26));
        }
        semi = p::call_method(&url, S::find, Args::from([__k(27), Val::Int(0i64), comma.clone()]))?;
        if p::ge(&semi, 0i64)? {
            r#type = p::slice(&url, &Val::None, &semi, &Val::None)?;
        } else {
            r#type = p::slice(&url, &Val::None, &comma, &Val::None)?;
        }
        if (p::contains(&r#type, &__k(28))? || !p::contains(&r#type, &__k(29))?) {
            r#type = __k(30);
        }
        return Ok(Val::tuple([r#type.clone(), Val::None]));
    }
    let t28_ = crate::posixpath::splitext(url.clone())?;
    let [t29_, t30_] = p::unpack::<2>(&t28_)?;
    base = t29_;
    ext = t30_;
    'l32_: while p::contains(&p::attr(&self_.clone(), S::suffix_map)?, &{
        let t31_ = p::call_method(&ext.clone(), S::lower, Args::default())?;
        ext_lower = t31_.clone();
        t31_
    })? {
        let t33_ =
            crate::posixpath::splitext(p::add(&base, &p::getitem(&p::attr(&self_, S::suffix_map)?, &ext_lower)?)?)?;
        let [t34_, t35_] = p::unpack::<2>(&t33_)?;
        base = t34_;
        ext = t35_;
    }
    if p::contains(&p::attr(&self_, S::encodings_map)?, &ext)? {
        encoding = p::getitem(&p::attr(&self_, S::encodings_map)?, &ext)?;
        let t36_ = crate::posixpath::splitext(base.clone())?;
        let [t37_, t38_] = p::unpack::<2>(&t36_)?;
        base = t37_;
        ext = t38_;
    } else {
        encoding = Val::None;
    }
    ext = p::call_method(&ext, S::lower, Args::default())?;
    types_map = p::getitem(&p::attr(&self_, S::types_map)?, &Val::Bool(true))?;
    if p::contains(&types_map, &ext)? {
        return Ok(Val::tuple([p::getitem(&types_map, &ext)?, encoding.clone()]));
    } else {
        if p::truthy(&strict)? {
            return Ok(Val::tuple([Val::None, encoding.clone()]));
        }
    }
    types_map = p::getitem(&p::attr(&self_, S::types_map)?, &Val::Bool(false))?;
    if p::contains(&types_map, &ext)? {
        return Ok(Val::tuple([p::getitem(&types_map, &ext)?, encoding.clone()]));
    } else {
        return Ok(Val::tuple([Val::None, encoding.clone()]));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_guess_type_27__v(a: &mut [Val]) -> R {
    MimeTypes_guess_type_27(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes_guess_type_27__D: p::FnDef = p::FnDef {
    name: "guess_type",
    qualname: "MimeTypes.guess_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::url, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes_guess_all_extensions_39(mut self_: Val, mut r#type: Val, mut strict: Val) -> R {
    let mut extensions = Val::Unbound;
    let mut ext = Val::Unbound;
    r#type = p::call_method(&r#type, S::lower, Args::default())?;
    extensions = Val::list(p::to_vec(&p::call_method(
        &p::getitem(&p::attr(&self_, S::types_map_inv)?, &Val::Bool(true))?,
        S::get,
        Args::from([r#type.clone(), Val::list(vec![])]),
    )?)?);
    if !p::truthy(&strict)? {
        let mut it40_ = p::iter(&p::call_method(
            &p::getitem(&p::attr(&self_, S::types_map_inv)?, &Val::Bool(false))?,
            S::get,
            Args::from([r#type.clone(), Val::list(vec![])]),
        )?)?;
        'l42_: while let Some(t41_) = it40_.next()? {
            ext = t41_;
            if !p::contains(&extensions, &ext)? {
                p::call_method(&extensions, S::append, Args::from([ext.clone()]))?;
            }
        }
    }
    return Ok(extensions.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_guess_all_extensions_39__v(a: &mut [Val]) -> R {
    MimeTypes_guess_all_extensions_39(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes_guess_all_extensions_39__D: p::FnDef = p::FnDef {
    name: "guess_all_extensions",
    qualname: "MimeTypes.guess_all_extensions",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::r#type, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes_guess_extension_43(mut self_: Val, mut r#type: Val, mut strict: Val) -> R {
    let mut extensions = Val::Unbound;
    extensions = p::call_method(&self_, S::guess_all_extensions, Args::from([r#type.clone(), strict.clone()]))?;
    if !p::truthy(&extensions)? {
        return Ok(Val::None);
    }
    return Ok(p::at(&extensions, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_guess_extension_43__v(a: &mut [Val]) -> R {
    MimeTypes_guess_extension_43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes_guess_extension_43__D: p::FnDef = p::FnDef {
    name: "guess_extension",
    qualname: "MimeTypes.guess_extension",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::r#type, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes_read_44(mut self_: Val, mut filename: Val, mut strict: Val) -> R {
    let mut fp = Val::Unbound;
    let cm45_ = p::call(&__k(31), Args::from([filename.clone()]).with(S::encoding, __k(32)))?;
    let t48_ = p::enter(&cm45_)?;
    let f47_ = 'fin46_: {
        fp = t48_;
        p::f!('fin46_, p::call_method(&self_, S::readfp, Args::from([fp.clone(), strict.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm45_, f47_)? {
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
fn MimeTypes_read_44__v(a: &mut [Val]) -> R {
    MimeTypes_read_44(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes_read_44__D: p::FnDef = p::FnDef {
    name: "read",
    qualname: "MimeTypes.read",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::filename, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes_readfp_49(mut self_: Val, mut fp: Val, mut strict: Val) -> R {
    let mut line = Val::Unbound;
    let mut words = Val::Unbound;
    let mut i = Val::Unbound;
    let mut r#type = Val::Unbound;
    let mut suffixes = Val::Unbound;
    let mut suff = Val::Unbound;
    'l51_: while p::truthy(&{
        let t50_ = p::call_method(&fp.clone(), S::readline, Args::default())?;
        line = t50_.clone();
        t50_
    })? {
        words = p::call_method(&line, S::split, Args::default())?;
        let mut it52_ = p::range_iter(&[Val::Int(p::len(&words)?)])?;
        'l54_: while let Some(t53_) = it52_.next()? {
            i = t53_;
            if p::eq_str(&p::at(&p::getitem(&words, &i)?, 0i64)?, "#")? {
                p::delitem(&words, &p::construct(T::Slice, Args::from([i.clone(), Val::None, Val::None]))?)?;
                break 'l54_;
            }
        }
        if !p::truthy(&words)? {
            continue 'l51_;
        }
        let t55_ = p::at(&words, 0i64)?;
        let t56_ = p::slice(&words, &Val::Int(1i64), &Val::None, &Val::None)?;
        r#type = t55_;
        suffixes = t56_;
        let mut it57_ = p::iter(&suffixes)?;
        'l59_: while let Some(t58_) = it57_.next()? {
            suff = t58_;
            p::call_method(
                &self_,
                S::add_type,
                Args::from([r#type.clone(), p::add(&__k(33), &suff)?, strict.clone()]),
            )?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_readfp_49__v(a: &mut [Val]) -> R {
    MimeTypes_readfp_49(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MimeTypes_readfp_49__D: p::FnDef = p::FnDef {
    name: "readfp",
    qualname: "MimeTypes.readfp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
static MimeTypes_read_windows_registry_lambda_61__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "MimeTypes.read_windows_registry.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::r#type, p::Kind::Normal), (S::ext, p::Kind::Normal)],
};
pub fn MimeTypes_read_windows_registry_60(mut self_: Val, mut strict: Val) -> R {
    let mut add_type = Val::Unbound;
    if (!p::truthy(&__g(0)?)? && !p::truthy(&__g(1)?)?) {
        return Ok(Val::None);
    }
    add_type = p::attr(&self_, S::add_type)?;
    if p::truthy(&strict)? {
        add_type = {
            let self_ = self_.clone();
            p::Func::closure(
                &MimeTypes_read_windows_registry_lambda_61__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut self_ = self_.clone();
                    let mut r#type = std::mem::take(&mut a__[0]);
                    let mut ext = std::mem::take(&mut a__[1]);
                    Ok(p::call_method(&self_, S::add_type, Args::from([r#type.clone(), ext.clone(), Val::Bool(true)]))?)
                },
                vec![],
            )
        };
    }
    if p::truthy(&__g(0)?)? {
        p::call(&__g(0)?, Args::from([add_type.clone()]))?;
    } else {
        if p::truthy(&__g(1)?)? {
            p::call_method(&self_, S::_read_windows_registry, Args::from([add_type.clone()]))?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeTypes_read_windows_registry_60__v(a: &mut [Val]) -> R {
    MimeTypes_read_windows_registry_60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MimeTypes_read_windows_registry_60__D: p::FnDef = p::FnDef {
    name: "read_windows_registry",
    qualname: "MimeTypes.read_windows_registry",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn MimeTypes__read_windows_registry_enum_types_63(mut mimedb: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut i = Val::Unbound;
        let mut ctype = Val::Unbound;
        i = Val::Int(0i64);
        'l64_: loop {
            let r66_: R<()> = 'try65_: {
                ctype = p::t!('try65_, p::call_method(&p::t!('try65_, __g(1)), S::EnumKey, Args::from([mimedb.clone(), i.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r66_ {
                Ok(()) => {
                    if !p::contains(&ctype, &__k(34))? {
                        y__.give(ctype.clone()).await?;
                    }
                }
                Err(e67_) => {
                    if e67_.is(T::OSError) {
                        break 'l64_;
                    } else {
                        return Err(e67_);
                    }
                }
            }
            p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn MimeTypes__read_windows_registry_enum_types_63__v(a: &mut [Val]) -> R {
    MimeTypes__read_windows_registry_enum_types_63(std::mem::take(&mut a[0]))
}
static MimeTypes__read_windows_registry_enum_types_63__D: p::FnDef = p::FnDef {
    name: "enum_types",
    qualname: "MimeTypes._read_windows_registry.<locals>.enum_types",
    module: __NAME,
    params: &[(S::mimedb, p::Kind::Normal)],
};
pub fn MimeTypes__read_windows_registry_62(mut cls: Val, mut add_type: Val) -> R {
    let mut enum_types = Val::Unbound;
    let mut hkcr = Val::Unbound;
    let mut subkeyname = Val::Unbound;
    let mut subkey = Val::Unbound;
    let mut mimetype = Val::Unbound;
    let mut datatype = Val::Unbound;
    enum_types = p::Func::plain(
        &MimeTypes__read_windows_registry_enum_types_63__D,
        MimeTypes__read_windows_registry_enum_types_63__v,
        vec![],
    );
    let cm68_ = p::call_method(&__g(1)?, S::OpenKey, Args::from([p::attr(&__g(1)?, S::HKEY_CLASSES_ROOT)?, __k(23)]))?;
    let t71_ = p::enter(&cm68_)?;
    let f70_ = 'fin69_: {
        hkcr = t71_;
        let mut it72_ = p::f!('fin69_, p::iter(&p::f!('fin69_, p::call(&enum_types, Args::from([hkcr.clone()])))));
        'l74_: while let Some(t73_) = p::f!('fin69_, it72_.next()) {
            subkeyname = t73_;
            let r76_: R<()> = 'try75_: {
                let cm78_ = p::t!('try75_, p::call_method(&p::t!('try75_, __g(1)), S::OpenKey, Args::from([hkcr.clone(), subkeyname.clone()])));
                let t81_ = p::t!('try75_, p::enter(&cm78_));
                let f80_ = 'fin79_: {
                    subkey = t81_;
                    if !p::f!('fin79_, p::truthy(&p::f!('fin79_, p::call_method(&subkeyname, S::startswith, Args::from([__k(33)])))))
                    {
                        break 'fin79_ p::Flow::Continue;
                    }
                    let t82_ = p::f!('fin79_, p::call_method(&p::f!('fin79_, __g(1)), S::QueryValueEx, Args::from([subkey.clone(), __k(35)])));
                    let [t83_, t84_] = p::f!('fin79_, p::unpack::<2>(&t82_));
                    mimetype = t83_;
                    datatype = t84_;
                    if p::f!('fin79_, p::ne(&datatype, &p::f!('fin79_, p::attr(&p::f!('fin79_, __g(1)), S::REG_SZ)))) {
                        break 'fin79_ p::Flow::Continue;
                    }
                    p::f!('fin79_, p::call(&add_type, Args::from([mimetype.clone(), subkeyname.clone()])));
                    #[allow(unreachable_code)]
                    p::Flow::Done
                };
                match p::t!('try75_, p::leave(&cm78_, f80_)) {
                    p::Flow::Done => {}
                    p::Flow::Raise(e) => {
                        break 'try75_ Err(e);
                    }
                    p::Flow::Continue => {
                        continue 'l74_;
                    }
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r76_ {
                Ok(()) => {}
                Err(e77_) => {
                    if e77_.is(T::OSError) {
                        continue 'l74_;
                    } else {
                        break 'fin69_ p::Flow::Raise(e77_);
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm68_, f70_)? {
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
fn MimeTypes__read_windows_registry_62__v(a: &mut [Val]) -> R {
    MimeTypes__read_windows_registry_62(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MimeTypes__read_windows_registry_62__D: p::FnDef = p::FnDef {
    name: "_read_windows_registry",
    qualname: "MimeTypes._read_windows_registry",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::add_type, p::Kind::Normal)],
};
pub fn guess_type(mut url: Val, mut strict: Val) -> R {
    if __g(5)?.is_none() {
        init(Val::None)?;
    }
    return Ok(p::call_method(&__g(5)?, S::guess_type, Args::from([url.clone(), strict.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn guess_type__v(a: &mut [Val]) -> R {
    guess_type(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static guess_type__D: p::FnDef = p::FnDef {
    name: "guess_type",
    qualname: "guess_type",
    module: __NAME,
    params: &[(S::url, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn guess_type__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&guess_type__D, guess_type__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn guess_all_extensions(mut r#type: Val, mut strict: Val) -> R {
    if __g(5)?.is_none() {
        init(Val::None)?;
    }
    return Ok(p::call_method(&__g(5)?, S::guess_all_extensions, Args::from([r#type.clone(), strict.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn guess_all_extensions__v(a: &mut [Val]) -> R {
    guess_all_extensions(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static guess_all_extensions__D: p::FnDef = p::FnDef {
    name: "guess_all_extensions",
    qualname: "guess_all_extensions",
    module: __NAME,
    params: &[(S::r#type, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn guess_all_extensions__f() -> Val {
    p::cached(&__G, 8, || {
        p::Func::plain(&guess_all_extensions__D, guess_all_extensions__v, vec![Val::Unbound, Val::Bool(true)])
    })
}
pub fn guess_extension(mut r#type: Val, mut strict: Val) -> R {
    if __g(5)?.is_none() {
        init(Val::None)?;
    }
    return Ok(p::call_method(&__g(5)?, S::guess_extension, Args::from([r#type.clone(), strict.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn guess_extension__v(a: &mut [Val]) -> R {
    guess_extension(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static guess_extension__D: p::FnDef = p::FnDef {
    name: "guess_extension",
    qualname: "guess_extension",
    module: __NAME,
    params: &[(S::r#type, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn guess_extension__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&guess_extension__D, guess_extension__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn add_type(mut r#type: Val, mut ext: Val, mut strict: Val) -> R {
    if __g(5)?.is_none() {
        init(Val::None)?;
    }
    return Ok(p::call_method(&__g(5)?, S::add_type, Args::from([r#type.clone(), ext.clone(), strict.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn add_type__v(a: &mut [Val]) -> R {
    add_type(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static add_type__D: p::FnDef = p::FnDef {
    name: "add_type",
    qualname: "add_type",
    module: __NAME,
    params: &[(S::r#type, p::Kind::Normal), (S::ext, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn add_type__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&add_type__D, add_type__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn init(mut files: Val) -> R {
    let mut db = Val::Unbound;
    let mut file = Val::Unbound;
    __set(4, Val::Bool(true));
    if (files.is_none() || __g(5)?.is_none()) {
        db = p::call(&__g(6)?, Args::default())?;
        p::call_method(&db, S::read_windows_registry, Args::default())?;
        if files.is_none() {
            files = __g(3)?;
        } else {
            files = p::add(&__g(3)?, &Val::list(p::to_vec(&files)?))?;
        }
    } else {
        db = __g(5)?;
    }
    let mut it85_ = p::iter(&files)?;
    'l87_: while let Some(t86_) = it85_.next()? {
        file = t86_;
        if p::truthy(&p::call_method(&__k(24), S::isfile, Args::from([file.clone()]))?)? {
            p::call_method(&db, S::read, Args::from([file.clone()]))?;
        }
    }
    __set(11, p::attr(&db, S::encodings_map)?);
    __set(12, p::attr(&db, S::suffix_map)?);
    __set(13, p::getitem(&p::attr(&db, S::types_map)?, &Val::Bool(true))?);
    __set(14, p::getitem(&p::attr(&db, S::types_map)?, &Val::Bool(false))?);
    __set(5, db.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn init__v(a: &mut [Val]) -> R {
    init(std::mem::take(&mut a[0]))
}
static init__D: p::FnDef =
    p::FnDef { name: "init", qualname: "init", module: __NAME, params: &[(S::files, p::Kind::Normal)] };
pub fn init__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&init__D, init__v, vec![Val::None]))
}
pub fn read_mime_types(mut file: Val) -> R {
    let mut f = Val::Unbound;
    let mut db = Val::Unbound;
    let r89_: R<()> = 'try88_: {
        f = p::t!('try88_, p::call(&__k(31), Args::from([file.clone()]).with(S::encoding, __k(32))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r89_ {
        Ok(()) => {}
        Err(e90_) => {
            if e90_.is(T::OSError) {
                return Ok(Val::None);
            } else {
                return Err(e90_);
            }
        }
    }
    let cm91_ = f.clone();
    p::enter(&cm91_)?;
    let f93_ = 'fin92_: {
        db = p::f!('fin92_, p::call(&p::f!('fin92_, __g(6)), Args::default()));
        p::f!('fin92_, p::call_method(&db, S::readfp, Args::from([f.clone(), Val::Bool(true)])));
        break 'fin92_ p::Flow::Return(
            p::f!('fin92_, p::getitem(&p::f!('fin92_, p::attr(&db, S::types_map)), &Val::Bool(true))),
        );
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm91_, f93_)? {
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
fn read_mime_types__v(a: &mut [Val]) -> R {
    read_mime_types(std::mem::take(&mut a[0]))
}
static read_mime_types__D: p::FnDef = p::FnDef {
    name: "read_mime_types",
    qualname: "read_mime_types",
    module: __NAME,
    params: &[(S::file, p::Kind::Normal)],
};
pub fn read_mime_types__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&read_mime_types__D, read_mime_types__v, vec![]))
}
pub fn _default_mime_types() -> R {
    let t94_ = {
        let mut d95_ = p::Dict::with_capacity(6);
        d95_.insert(__k(37), __k(38))?;
        d95_.insert(__k(39), __k(40))?;
        d95_.insert(__k(41), __k(40))?;
        d95_.insert(__k(42), __k(40))?;
        d95_.insert(__k(43), __k(44))?;
        d95_.insert(__k(45), __k(46))?;
        Val::dict(d95_)
    };
    __set(12, t94_.clone());
    __set(17, t94_);
    let t96_ = {
        let mut d97_ = p::Dict::with_capacity(5);
        d97_.insert(__k(47), __k(48))?;
        d97_.insert(__k(49), __k(50))?;
        d97_.insert(__k(51), __k(52))?;
        d97_.insert(__k(53), __k(54))?;
        d97_.insert(__k(55), __k(56))?;
        Val::dict(d97_)
    };
    __set(11, t96_.clone());
    __set(18, t96_);
    let t98_ = {
        let mut d99_ = p::Dict::with_capacity(152);
        d99_.insert(__k(57), __k(58))?;
        d99_.insert(__k(59), __k(58))?;
        d99_.insert(__k(60), __k(61))?;
        d99_.insert(__k(62), __k(63))?;
        d99_.insert(__k(64), __k(65))?;
        d99_.insert(__k(66), __k(65))?;
        d99_.insert(__k(67), __k(65))?;
        d99_.insert(__k(68), __k(69))?;
        d99_.insert(__k(70), __k(71))?;
        d99_.insert(__k(72), __k(73))?;
        d99_.insert(__k(74), __k(73))?;
        d99_.insert(__k(75), __k(73))?;
        d99_.insert(__k(76), __k(73))?;
        d99_.insert(__k(77), __k(73))?;
        d99_.insert(__k(78), __k(73))?;
        d99_.insert(__k(79), __k(73))?;
        d99_.insert(__k(80), __k(81))?;
        d99_.insert(__k(82), __k(83))?;
        d99_.insert(__k(84), __k(85))?;
        d99_.insert(__k(86), __k(87))?;
        d99_.insert(__k(88), __k(87))?;
        d99_.insert(__k(89), __k(87))?;
        d99_.insert(__k(90), __k(91))?;
        d99_.insert(__k(92), __k(93))?;
        d99_.insert(__k(94), __k(93))?;
        d99_.insert(__k(95), __k(96))?;
        d99_.insert(__k(97), __k(96))?;
        d99_.insert(__k(98), __k(99))?;
        d99_.insert(__k(100), __k(99))?;
        d99_.insert(__k(101), __k(99))?;
        d99_.insert(__k(102), __k(99))?;
        d99_.insert(__k(103), __k(99))?;
        d99_.insert(__k(104), __k(105))?;
        d99_.insert(__k(106), __k(107))?;
        d99_.insert(__k(108), __k(109))?;
        d99_.insert(__k(110), __k(111))?;
        d99_.insert(__k(112), __k(113))?;
        d99_.insert(__k(114), __k(115))?;
        d99_.insert(__k(116), __k(117))?;
        d99_.insert(__k(118), __k(119))?;
        d99_.insert(__k(120), __k(121))?;
        d99_.insert(__k(122), __k(123))?;
        d99_.insert(__k(124), __k(125))?;
        d99_.insert(__k(126), __k(125))?;
        d99_.insert(__k(127), __k(128))?;
        d99_.insert(__k(129), __k(128))?;
        d99_.insert(__k(130), __k(131))?;
        d99_.insert(__k(132), __k(133))?;
        d99_.insert(__k(134), __k(133))?;
        d99_.insert(__k(135), __k(136))?;
        d99_.insert(__k(137), __k(138))?;
        d99_.insert(__k(139), __k(140))?;
        d99_.insert(__k(141), __k(142))?;
        d99_.insert(__k(143), __k(144))?;
        d99_.insert(__k(145), __k(146))?;
        d99_.insert(__k(147), __k(148))?;
        d99_.insert(__k(149), __k(150))?;
        d99_.insert(__k(151), __k(152))?;
        d99_.insert(__k(153), __k(152))?;
        d99_.insert(__k(154), __k(155))?;
        d99_.insert(__k(156), __k(155))?;
        d99_.insert(__k(157), __k(155))?;
        d99_.insert(__k(158), __k(159))?;
        d99_.insert(__k(160), __k(161))?;
        d99_.insert(__k(162), __k(163))?;
        d99_.insert(__k(164), __k(165))?;
        d99_.insert(__k(166), __k(167))?;
        d99_.insert(__k(168), __k(169))?;
        d99_.insert(__k(170), __k(169))?;
        d99_.insert(__k(171), __k(169))?;
        d99_.insert(__k(172), __k(169))?;
        d99_.insert(__k(173), __k(174))?;
        d99_.insert(__k(175), __k(176))?;
        d99_.insert(__k(177), __k(176))?;
        d99_.insert(__k(178), __k(179))?;
        d99_.insert(__k(180), __k(179))?;
        d99_.insert(__k(181), __k(182))?;
        d99_.insert(__k(183), __k(182))?;
        d99_.insert(__k(184), __k(182))?;
        d99_.insert(__k(185), __k(182))?;
        d99_.insert(__k(186), __k(187))?;
        d99_.insert(__k(188), __k(187))?;
        d99_.insert(__k(189), __k(190))?;
        d99_.insert(__k(191), __k(190))?;
        d99_.insert(__k(192), __k(193))?;
        d99_.insert(__k(194), __k(195))?;
        d99_.insert(__k(196), __k(195))?;
        d99_.insert(__k(197), __k(195))?;
        d99_.insert(__k(198), __k(199))?;
        d99_.insert(__k(200), __k(201))?;
        d99_.insert(__k(202), __k(203))?;
        d99_.insert(__k(204), __k(205))?;
        d99_.insert(__k(206), __k(207))?;
        d99_.insert(__k(208), __k(209))?;
        d99_.insert(__k(210), __k(211))?;
        d99_.insert(__k(212), __k(211))?;
        d99_.insert(__k(213), __k(211))?;
        d99_.insert(__k(214), __k(215))?;
        d99_.insert(__k(216), __k(217))?;
        d99_.insert(__k(218), __k(219))?;
        d99_.insert(__k(220), __k(221))?;
        d99_.insert(__k(222), __k(223))?;
        d99_.insert(__k(224), __k(223))?;
        d99_.insert(__k(225), __k(226))?;
        d99_.insert(__k(227), __k(228))?;
        d99_.insert(__k(229), __k(230))?;
        d99_.insert(__k(231), __k(232))?;
        d99_.insert(__k(233), __k(234))?;
        d99_.insert(__k(235), __k(236))?;
        d99_.insert(__k(237), __k(238))?;
        d99_.insert(__k(239), __k(240))?;
        d99_.insert(__k(241), __k(242))?;
        d99_.insert(__k(243), __k(244))?;
        d99_.insert(__k(245), __k(246))?;
        d99_.insert(__k(247), __k(246))?;
        d99_.insert(__k(248), __k(246))?;
        d99_.insert(__k(249), __k(246))?;
        d99_.insert(__k(250), __k(251))?;
        d99_.insert(__k(252), __k(253))?;
        d99_.insert(__k(254), __k(255))?;
        d99_.insert(__k(256), __k(255))?;
        d99_.insert(__k(257), __k(258))?;
        d99_.insert(__k(259), __k(258))?;
        d99_.insert(__k(260), __k(261))?;
        d99_.insert(__k(262), __k(30))?;
        d99_.insert(__k(263), __k(30))?;
        d99_.insert(__k(264), __k(30))?;
        d99_.insert(__k(265), __k(30))?;
        d99_.insert(__k(266), __k(30))?;
        d99_.insert(__k(267), __k(30))?;
        d99_.insert(__k(268), __k(30))?;
        d99_.insert(__k(269), __k(270))?;
        d99_.insert(__k(271), __k(272))?;
        d99_.insert(__k(273), __k(274))?;
        d99_.insert(__k(275), __k(276))?;
        d99_.insert(__k(277), __k(278))?;
        d99_.insert(__k(279), __k(280))?;
        d99_.insert(__k(281), __k(282))?;
        d99_.insert(__k(283), __k(282))?;
        d99_.insert(__k(284), __k(285))?;
        d99_.insert(__k(286), __k(287))?;
        d99_.insert(__k(288), __k(289))?;
        d99_.insert(__k(290), __k(291))?;
        d99_.insert(__k(292), __k(291))?;
        d99_.insert(__k(293), __k(291))?;
        d99_.insert(__k(294), __k(291))?;
        d99_.insert(__k(295), __k(291))?;
        d99_.insert(__k(296), __k(297))?;
        d99_.insert(__k(298), __k(297))?;
        d99_.insert(__k(299), __k(300))?;
        d99_.insert(__k(301), __k(302))?;
        d99_.insert(__k(303), __k(304))?;
        Val::dict(d99_)
    };
    __set(13, t98_.clone());
    __set(19, t98_);
    let t100_ = {
        let mut d101_ = p::Dict::with_capacity(9);
        d101_.insert(__k(305), __k(306))?;
        d101_.insert(__k(307), __k(308))?;
        d101_.insert(__k(309), __k(308))?;
        d101_.insert(__k(210), __k(310))?;
        d101_.insert(__k(311), __k(312))?;
        d101_.insert(__k(313), __k(312))?;
        d101_.insert(__k(314), __k(312))?;
        d101_.insert(__k(315), __k(316))?;
        d101_.insert(__k(317), __k(318))?;
        Val::dict(d101_)
    };
    __set(14, t100_.clone());
    __set(20, t100_);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _default_mime_types__v(a: &mut [Val]) -> R {
    _default_mime_types()
}
static _default_mime_types__D: p::FnDef =
    p::FnDef { name: "_default_mime_types", qualname: "_default_mime_types", module: __NAME, params: &[] };
pub fn _default_mime_types__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&_default_mime_types__D, _default_mime_types__v, vec![]))
}
static _main_usage_102__D: p::FnDef = p::FnDef {
    name: "usage",
    qualname: "_main.<locals>.usage",
    module: __NAME,
    params: &[(S::code, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn _main() -> R {
    let mut USAGE = Val::Unbound;
    let mut usage = Val::Unbound;
    let mut opts = Val::Unbound;
    let mut args = Val::Unbound;
    let mut msg = Val::Unbound;
    let mut strict = Val::Unbound;
    let mut extension = Val::Unbound;
    let mut opt = Val::Unbound;
    let mut arg = Val::Unbound;
    let mut gtype = Val::Unbound;
    let mut guess = Val::Unbound;
    let mut encoding = Val::Unbound;
    USAGE = __k(319);
    usage = {
        let USAGE = USAGE.clone();
        p::Func::closure(
            &_main_usage_102__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut USAGE = USAGE.clone();
                let mut code = std::mem::take(&mut a__[0]);
                let mut msg = std::mem::take(&mut a__[1]);
                p::builtins::print(Args::from([USAGE.clone()]))?;
                if p::truthy(&msg)? {
                    p::builtins::print(Args::from([msg.clone()]))?;
                }
                p::os::sys::exit(Args::from([code.clone()]))?;
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![Val::Unbound, __k(23)],
        )
    };
    let r104_: R<()> = 'try103_: {
        let t106_ = p::t!('try103_, p::call(&__k(320), Args::from([p::t!('try103_, p::slice(&__k(321), &Val::Int(1i64), &Val::None, &Val::None)), __k(322), Val::list(vec![__k(323), __k(324), __k(325)])])));
        let [t107_, t108_] = p::t!('try103_, p::unpack::<2>(&t106_));
        opts = t107_;
        args = t108_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r104_ {
        Ok(()) => {}
        Err(e105_) => {
            if e105_.matches(&__k(326))? {
                msg = e105_.val();
                p::call(&usage, Args::from([Val::Int(1i64), msg.clone()]))?;
                msg = Val::Unbound;
            } else {
                return Err(e105_);
            }
        }
    }
    strict = Val::Int(1i64);
    extension = Val::Int(0i64);
    let mut it109_ = p::iter(&(*p::bound(&opts, "opts")?))?;
    'l111_: while let Some(t110_) = it109_.next()? {
        let [t112_, t113_] = p::unpack::<2>(&t110_)?;
        opt = t112_;
        arg = t113_;
        if p::contains(&__k(327), &opt)? {
            p::call(&usage, Args::from([Val::Int(0i64)]))?;
        } else {
            if p::contains(&__k(328), &opt)? {
                strict = Val::Int(0i64);
            } else {
                if p::contains(&__k(329), &opt)? {
                    extension = Val::Int(1i64);
                }
            }
        }
    }
    let mut it114_ = p::iter(&(*p::bound(&args, "args")?))?;
    'l116_: while let Some(t115_) = it114_.next()? {
        gtype = t115_;
        if p::truthy(&extension)? {
            guess = guess_extension(gtype.clone(), strict.clone())?;
            if !p::truthy(&guess)? {
                p::builtins::print(Args::from([__k(330), gtype.clone()]))?;
            } else {
                p::builtins::print(Args::from([guess.clone()]))?;
            }
        } else {
            let t117_ = guess_type(gtype.clone(), strict.clone())?;
            let [t118_, t119_] = p::unpack::<2>(&t117_)?;
            guess = t118_;
            encoding = t119_;
            if !p::truthy(&guess)? {
                p::builtins::print(Args::from([__k(330), gtype.clone()]))?;
            } else {
                p::builtins::print(Args::from([__k(331), guess.clone(), __k(332), encoding.clone()]))?;
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _main__v(a: &mut [Val]) -> R {
    _main()
}
static _main__D: p::FnDef = p::FnDef { name: "_main", qualname: "_main", module: __NAME, params: &[] };
pub fn _main__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&_main__D, _main__v, vec![]))
}
