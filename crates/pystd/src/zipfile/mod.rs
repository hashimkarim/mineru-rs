//! `zipfile`
pub mod __main__;

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "zipfile";
fn __part0() -> R<()> {
    crate::shutil::__init()?;
    let r2_: R<()> = 'try1_: {
        __set(0, p::zlib::module());
        __set(1, p::t!('try1_, p::attr(&p::t!('try1_, __g(0)), S::crc32)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(0, Val::None);
                __set(1, __k(0));
            } else {
                return Err(e3_);
            }
        }
    }
    let r5_: R<()> = 'try4_: {
        __set(2, __k(1));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if e6_.is(T::ImportError) {
                __set(2, Val::None);
            } else {
                return Err(e6_);
            }
        }
    }
    let r8_: R<()> = 'try7_: {
        __set(3, __k(2));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r8_ {
        Ok(()) => {}
        Err(e9_) => {
            if e9_.is(T::ImportError) {
                __set(3, Val::None);
            } else {
                return Err(e9_);
            }
        }
    }
    __set(
        4,
        Val::list(vec![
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
        ]),
    );
    __set(5, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("BadZipFile", "BadZipFile", __NAME, vec![__k(16)], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("LargeZipFile", "LargeZipFile", __NAME, vec![__k(16)], ns)?;
        made
    });
    let t10_ = __g(5)?;
    __set(7, t10_.clone());
    __set(8, t10_);
    __set(9, Val::Int(2147483647i64));
    __set(10, Val::Int(65535i64));
    __set(11, Val::Int(65535i64));
    __set(12, Val::Int(0i64));
    __set(13, Val::Int(8i64));
    __set(14, Val::Int(12i64));
    __set(15, Val::Int(14i64));
    __set(16, Val::Int(20i64));
    __set(17, Val::Int(45i64));
    __set(18, Val::Int(46i64));
    __set(19, Val::Int(63i64));
    __set(20, Val::Int(63i64));
    __set(21, __k(17));
    __set(22, __k(18));
    __set(23, p::structs::calcsize(Args::from([__g(21)?]))?);
    __set(24, Val::Int(0i64));
    __set(25, Val::Int(1i64));
    __set(26, Val::Int(2i64));
    __set(27, Val::Int(3i64));
    __set(28, Val::Int(4i64));
    __set(29, Val::Int(5i64));
    __set(30, Val::Int(6i64));
    __set(31, Val::Int(7i64));
    __set(32, Val::Int(8i64));
    __set(33, Val::Int(9i64));
    __set(34, __k(19));
    __set(35, __k(20));
    __set(36, p::structs::calcsize(Args::from([__g(34)?]))?);
    __set(37, Val::Int(0i64));
    __set(38, Val::Int(1i64));
    __set(39, Val::Int(2i64));
    __set(40, Val::Int(3i64));
    __set(41, Val::Int(4i64));
    __set(42, Val::Int(5i64));
    __set(43, Val::Int(6i64));
    __set(44, Val::Int(7i64));
    __set(45, Val::Int(8i64));
    __set(46, Val::Int(9i64));
    __set(47, Val::Int(10i64));
    __set(48, Val::Int(11i64));
    __set(49, Val::Int(12i64));
    __set(50, Val::Int(13i64));
    __set(51, Val::Int(14i64));
    __set(52, Val::Int(15i64));
    __set(53, Val::Int(16i64));
    __set(54, Val::Int(17i64));
    __set(55, Val::Int(18i64));
    __set(56, Val::Int(1i64));
    __set(57, Val::Int(2i64));
    __set(58, Val::Int(8i64));
    __set(59, Val::Int(32i64));
    __set(60, Val::Int(64i64));
    __set(61, Val::Int(2048i64));
    __set(62, __k(21));
    __set(63, __k(22));
    __set(64, p::structs::calcsize(Args::from([__g(62)?]))?);
    __set(65, Val::Int(0i64));
    __set(66, Val::Int(1i64));
    __set(67, Val::Int(2i64));
    __set(68, Val::Int(3i64));
    __set(69, Val::Int(4i64));
    __set(70, Val::Int(5i64));
    __set(71, Val::Int(6i64));
    __set(72, Val::Int(7i64));
    __set(73, Val::Int(8i64));
    __set(74, Val::Int(9i64));
    __set(75, Val::Int(10i64));
    __set(76, Val::Int(11i64));
    __set(77, __k(23));
    __set(78, __k(24));
    __set(79, p::structs::calcsize(Args::from([__g(77)?]))?);
    __set(80, __k(25));
    __set(81, __k(26));
    __set(82, p::structs::calcsize(Args::from([__g(80)?]))?);
    __set(83, Val::Int(0i64));
    __set(84, Val::Int(1i64));
    __set(85, Val::Int(2i64));
    __set(86, Val::Int(3i64));
    __set(87, Val::Int(4i64));
    __set(88, Val::Int(5i64));
    __set(89, Val::Int(6i64));
    __set(90, Val::Int(7i64));
    __set(91, Val::Int(8i64));
    __set(92, Val::Int(9i64));
    __set(93, Val::Int(134695760i64));
    __set(94, p::structs::Struct_(Args::from([__k(27)]))?);
    __set(95, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(41));
        ns.set(
            S::__init__,
            p::Func::plain(&ZipInfo___init___53__D, ZipInfo___init___53__v, vec![Val::Unbound, __k(44), __k(45)]),
        );
        ns.set(S::__repr__, p::Func::plain(&ZipInfo___repr___73__D, ZipInfo___repr___73__v, vec![]));
        ns.set(
            S::FileHeader,
            p::Func::plain(&ZipInfo_FileHeader_74__D, ZipInfo_FileHeader_74__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::_encodeFilenameFlags,
            p::Func::plain(&ZipInfo__encodeFilenameFlags_82__D, ZipInfo__encodeFilenameFlags_82__v, vec![]),
        );
        ns.set(S::_decodeExtra, p::Func::plain(&ZipInfo__decodeExtra_86__D, ZipInfo__decodeExtra_86__v, vec![]));
        ns.set(
            S::from_file,
            p::functools::classmethod(Args::from([p::Func::plain(
                &ZipInfo_from_file_108__D,
                ZipInfo_from_file_108__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::Bool(true)],
            )]))?,
        );
        ns.set(S::is_dir, p::Func::plain(&ZipInfo_is_dir_115__D, ZipInfo_is_dir_115__v, vec![]));
        let made = p::build_class("ZipInfo", "ZipInfo", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(96, Val::None);
    __set(97, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&LZMACompressor___init___128__D, LZMACompressor___init___128__v, vec![]));
        ns.set(S::_init, p::Func::plain(&LZMACompressor__init_130__D, LZMACompressor__init_130__v, vec![]));
        ns.set(S::compress, p::Func::plain(&LZMACompressor_compress_133__D, LZMACompressor_compress_133__v, vec![]));
        ns.set(S::flush, p::Func::plain(&LZMACompressor_flush_134__D, LZMACompressor_flush_134__v, vec![]));
        let made = p::build_class("LZMACompressor", "LZMACompressor", __NAME, vec![], ns)?;
        made
    });
    __set(98, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&LZMADecompressor___init___135__D, LZMADecompressor___init___135__v, vec![]),
        );
        ns.set(
            S::needs_input,
            p::functools::property(Args::from([p::Func::plain(
                &LZMADecompressor_needs_input_139__D,
                LZMADecompressor_needs_input_139__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::decompress,
            p::Func::plain(
                &LZMADecompressor_decompress_140__D,
                LZMADecompressor_decompress_140__v,
                vec![Val::Unbound, Val::Unbound, Val::Int((-1i64))],
            ),
        );
        let made = p::build_class("LZMADecompressor", "LZMADecompressor", __NAME, vec![], ns)?;
        made
    });
    __set(99, {
        let mut d147_ = p::Dict::with_capacity(17);
        d147_.insert(Val::Int(0i64), __k(78))?;
        d147_.insert(Val::Int(1i64), __k(79))?;
        d147_.insert(Val::Int(2i64), __k(80))?;
        d147_.insert(Val::Int(3i64), __k(80))?;
        d147_.insert(Val::Int(4i64), __k(80))?;
        d147_.insert(Val::Int(5i64), __k(80))?;
        d147_.insert(Val::Int(6i64), __k(81))?;
        d147_.insert(Val::Int(7i64), __k(82))?;
        d147_.insert(Val::Int(8i64), __k(83))?;
        d147_.insert(Val::Int(9i64), __k(84))?;
        d147_.insert(Val::Int(10i64), __k(81))?;
        d147_.insert(Val::Int(12i64), __k(85))?;
        d147_.insert(Val::Int(14i64), __k(86))?;
        d147_.insert(Val::Int(18i64), __k(87))?;
        d147_.insert(Val::Int(19i64), __k(88))?;
        d147_.insert(Val::Int(97i64), __k(89))?;
        d147_.insert(Val::Int(98i64), __k(90))?;
        Val::dict(d147_)
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(100, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_SharedFile___init___148__D, _SharedFile___init___148__v, vec![]));
        ns.set(S::tell, p::Func::plain(&_SharedFile_tell_155__D, _SharedFile_tell_155__v, vec![]));
        ns.set(
            S::seek,
            p::Func::plain(
                &_SharedFile_seek_156__D,
                _SharedFile_seek_156__v,
                vec![Val::Unbound, Val::Unbound, Val::Int(0i64)],
            ),
        );
        ns.set(
            S::read,
            p::Func::plain(&_SharedFile_read_161__D, _SharedFile_read_161__v, vec![Val::Unbound, Val::Int((-1i64))]),
        );
        ns.set(S::close, p::Func::plain(&_SharedFile_close_166__D, _SharedFile_close_166__v, vec![]));
        let made = p::build_class("_SharedFile", "_SharedFile", __NAME, vec![], ns)?;
        made
    });
    __set(101, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_Tellable___init___168__D, _Tellable___init___168__v, vec![]));
        ns.set(S::write, p::Func::plain(&_Tellable_write_171__D, _Tellable_write_171__v, vec![]));
        ns.set(S::tell, p::Func::plain(&_Tellable_tell_174__D, _Tellable_tell_174__v, vec![]));
        ns.set(S::flush, p::Func::plain(&_Tellable_flush_175__D, _Tellable_flush_175__v, vec![]));
        ns.set(S::close, p::Func::plain(&_Tellable_close_176__D, _Tellable_close_176__v, vec![]));
        let made = p::build_class("_Tellable", "_Tellable", __NAME, vec![], ns)?;
        made
    });
    __set(102, {
        let mut ns = p::Namespace::default();
        ns.set(S::MAX_N, Val::Int(1073741824i64));
        ns.set(S::MIN_READ_SIZE, Val::Int(4096i64));
        ns.set(S::MAX_SEEK_READ, Val::Int(16777216i64));
        ns.set(
            S::__init__,
            p::Func::plain(
                &ZipExtFile___init___177__D,
                ZipExtFile___init___177__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::Bool(false)],
            ),
        );
        ns.set(
            S::_init_decrypter,
            p::Func::plain(&ZipExtFile__init_decrypter_205__D, ZipExtFile__init_decrypter_205__v, vec![]),
        );
        ns.set(S::__repr__, p::Func::plain(&ZipExtFile___repr___209__D, ZipExtFile___repr___209__v, vec![]));
        ns.set(
            S::readline,
            p::Func::plain(
                &ZipExtFile_readline_210__D,
                ZipExtFile_readline_210__v,
                vec![Val::Unbound, Val::Int((-1i64))],
            ),
        );
        ns.set(
            S::peek,
            p::Func::plain(&ZipExtFile_peek_212__D, ZipExtFile_peek_212__v, vec![Val::Unbound, Val::Int(1i64)]),
        );
        ns.set(S::readable, p::Func::plain(&ZipExtFile_readable_217__D, ZipExtFile_readable_217__v, vec![]));
        ns.set(
            S::read,
            p::Func::plain(&ZipExtFile_read_218__D, ZipExtFile_read_218__v, vec![Val::Unbound, Val::Int((-1i64))]),
        );
        ns.set(S::_update_crc, p::Func::plain(&ZipExtFile__update_crc_228__D, ZipExtFile__update_crc_228__v, vec![]));
        ns.set(S::read1, p::Func::plain(&ZipExtFile_read1_230__D, ZipExtFile_read1_230__v, vec![]));
        ns.set(S::_read1, p::Func::plain(&ZipExtFile__read1_240__D, ZipExtFile__read1_240__v, vec![]));
        ns.set(S::_read2, p::Func::plain(&ZipExtFile__read2_254__D, ZipExtFile__read2_254__v, vec![]));
        ns.set(S::close, p::Func::plain(&ZipExtFile_close_257__D, ZipExtFile_close_257__v, vec![]));
        ns.set(S::seekable, p::Func::plain(&ZipExtFile_seekable_260__D, ZipExtFile_seekable_260__v, vec![]));
        ns.set(
            S::seek,
            p::Func::plain(&ZipExtFile_seek_261__D, ZipExtFile_seek_261__v, vec![Val::Unbound, Val::Unbound, __k(113)]),
        );
        ns.set(S::tell, p::Func::plain(&ZipExtFile_tell_280__D, ZipExtFile_tell_280__v, vec![]));
        let made = p::build_class("ZipExtFile", "ZipExtFile", __NAME, vec![__k(100)], ns)?;
        made
    });
    __set(103, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_ZipWriteFile___init___281__D, _ZipWriteFile___init___281__v, vec![]));
        ns.set(
            S::_fileobj,
            p::functools::property(Args::from([p::Func::plain(
                &_ZipWriteFile__fileobj_289__D,
                _ZipWriteFile__fileobj_289__v,
                vec![],
            )]))?,
        );
        ns.set(S::writable, p::Func::plain(&_ZipWriteFile_writable_290__D, _ZipWriteFile_writable_290__v, vec![]));
        ns.set(S::write, p::Func::plain(&_ZipWriteFile_write_291__D, _ZipWriteFile_write_291__v, vec![]));
        ns.set(S::close, p::Func::plain(&_ZipWriteFile_close_297__D, _ZipWriteFile_close_297__v, vec![]));
        let made = p::build_class("_ZipWriteFile", "_ZipWriteFile", __NAME, vec![__k(100)], ns)?;
        made
    });
    __set(104, {
        let mut ns = p::Namespace::default();
        ns.set(S::fp, Val::None);
        ns.set(S::_windows_illegal_name_trans_table, Val::None);
        ns.set(S::_ignore_invalid_names, Val::Bool(false));
        ns.set(
            S::__init__,
            p::Func::plain(
                &ZipFile___init___310__D,
                ZipFile___init___310__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    __k(124),
                    __g(12)?,
                    Val::Bool(true),
                    Val::None,
                    Val::Bool(true),
                    Val::None,
                ],
            ),
        );
        ns.set(S::__enter__, p::Func::plain(&ZipFile___enter___359__D, ZipFile___enter___359__v, vec![]));
        ns.set(S::__exit__, p::Func::plain(&ZipFile___exit___360__D, ZipFile___exit___360__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&ZipFile___repr___361__D, ZipFile___repr___361__v, vec![]));
        ns.set(
            S::_RealGetContents,
            p::Func::plain(&ZipFile__RealGetContents_362__D, ZipFile__RealGetContents_362__v, vec![]),
        );
        ns.set(S::namelist, p::Func::plain(&ZipFile_namelist_398__D, ZipFile_namelist_398__v, vec![]));
        ns.set(S::infolist, p::Func::plain(&ZipFile_infolist_402__D, ZipFile_infolist_402__v, vec![]));
        ns.set(
            S::printdir,
            p::Func::plain(&ZipFile_printdir_403__D, ZipFile_printdir_403__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::testzip, p::Func::plain(&ZipFile_testzip_407__D, ZipFile_testzip_407__v, vec![]));
        ns.set(S::getinfo, p::Func::plain(&ZipFile_getinfo_419__D, ZipFile_getinfo_419__v, vec![]));
        ns.set(S::setpassword, p::Func::plain(&ZipFile_setpassword_420__D, ZipFile_setpassword_420__v, vec![]));
        ns.set(
            S::comment,
            p::functools::property(Args::from([p::Func::plain(
                &ZipFile_comment_423__D,
                ZipFile_comment_423__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::comment,
            p::call1(
                &p::attr(&p::bound_in(&ns, S::comment)?, S::setter)?,
                p::Func::plain(&ZipFile_comment_424__D, ZipFile_comment_424__v, vec![]),
            )?,
        );
        ns.set(
            S::read,
            p::Func::plain(&ZipFile_read_427__D, ZipFile_read_427__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::open,
            p::Func::plain(
                &ZipFile_open_432__D,
                ZipFile_open_432__v,
                vec![Val::Unbound, Val::Unbound, __k(124), Val::None, Val::Bool(false)],
            ),
        );
        ns.set(
            S::_open_to_write,
            p::Func::plain(
                &ZipFile__open_to_write_444__D,
                ZipFile__open_to_write_444__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(
            S::extract,
            p::Func::plain(
                &ZipFile_extract_457__D,
                ZipFile_extract_457__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::extractall,
            p::Func::plain(
                &ZipFile_extractall_458__D,
                ZipFile_extractall_458__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(
            S::_sanitize_windows_name,
            p::functools::classmethod(Args::from([p::Func::plain(
                &ZipFile__sanitize_windows_name_462__D,
                ZipFile__sanitize_windows_name_462__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_extract_member,
            p::Func::plain(&ZipFile__extract_member_471__D, ZipFile__extract_member_471__v, vec![]),
        );
        ns.set(S::_writecheck, p::Func::plain(&ZipFile__writecheck_487__D, ZipFile__writecheck_487__v, vec![]));
        ns.set(
            S::write,
            p::Func::plain(
                &ZipFile_write_488__D,
                ZipFile_write_488__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(
            S::writestr,
            p::Func::plain(
                &ZipFile_writestr_503__D,
                ZipFile_writestr_503__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::mkdir,
            p::Func::plain(
                &ZipFile_mkdir_520__D,
                ZipFile_mkdir_520__v,
                vec![Val::Unbound, Val::Unbound, Val::Int(511i64)],
            ),
        );
        ns.set(S::__del__, p::Func::plain(&ZipFile___del___536__D, ZipFile___del___536__v, vec![]));
        ns.set(S::close, p::Func::plain(&ZipFile_close_537__D, ZipFile_close_537__v, vec![]));
        ns.set(
            S::_write_end_record,
            p::Func::plain(&ZipFile__write_end_record_544__D, ZipFile__write_end_record_544__v, vec![]),
        );
        ns.set(S::_fpclose, p::Func::plain(&ZipFile__fpclose_552__D, ZipFile__fpclose_552__v, vec![]));
        let made = p::build_class("ZipFile", "ZipFile", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    __set(105, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &PyZipFile___init___555__D,
                PyZipFile___init___555__v,
                vec![Val::Unbound, Val::Unbound, __k(124), __g(12)?, Val::Bool(true), Val::Int((-1i64))],
            ),
        );
        ns.set(
            S::writepy,
            p::Func::plain(
                &PyZipFile_writepy_557__D,
                PyZipFile_writepy_557__v,
                vec![Val::Unbound, Val::Unbound, __k(172), Val::None],
            ),
        );
        ns.set(
            S::_get_codename,
            p::Func::plain(&PyZipFile__get_codename_585__D, PyZipFile__get_codename_585__v, vec![]),
        );
        let made = p::build_class("PyZipFile", "PyZipFile", __NAME, vec![__g(104)?], ns)?;
        made
    });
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
pub fn g__zlib() -> R {
    __g(0)
}
pub fn g__crc32() -> R {
    __g(1)
}
pub fn g__bz2() -> R {
    __g(2)
}
pub fn g__lzma() -> R {
    __g(3)
}
pub fn g____all__() -> R {
    __g(4)
}
pub fn g__BadZipFile() -> R {
    __g(5)
}
pub fn g__LargeZipFile() -> R {
    __g(6)
}
pub fn g__error() -> R {
    __g(7)
}
pub fn g__BadZipfile() -> R {
    __g(8)
}
pub fn g__ZIP64_LIMIT() -> R {
    __g(9)
}
pub fn g__ZIP_FILECOUNT_LIMIT() -> R {
    __g(10)
}
pub fn g__ZIP_MAX_COMMENT() -> R {
    __g(11)
}
pub fn g__ZIP_STORED() -> R {
    __g(12)
}
pub fn g__ZIP_DEFLATED() -> R {
    __g(13)
}
pub fn g__ZIP_BZIP2() -> R {
    __g(14)
}
pub fn g__ZIP_LZMA() -> R {
    __g(15)
}
pub fn g__DEFAULT_VERSION() -> R {
    __g(16)
}
pub fn g__ZIP64_VERSION() -> R {
    __g(17)
}
pub fn g__BZIP2_VERSION() -> R {
    __g(18)
}
pub fn g__LZMA_VERSION() -> R {
    __g(19)
}
pub fn g__MAX_EXTRACT_VERSION() -> R {
    __g(20)
}
pub fn g__structEndArchive() -> R {
    __g(21)
}
pub fn g__stringEndArchive() -> R {
    __g(22)
}
pub fn g__sizeEndCentDir() -> R {
    __g(23)
}
pub fn g___ECD_SIGNATURE() -> R {
    __g(24)
}
pub fn g___ECD_DISK_NUMBER() -> R {
    __g(25)
}
pub fn g___ECD_DISK_START() -> R {
    __g(26)
}
pub fn g___ECD_ENTRIES_THIS_DISK() -> R {
    __g(27)
}
pub fn g___ECD_ENTRIES_TOTAL() -> R {
    __g(28)
}
pub fn g___ECD_SIZE() -> R {
    __g(29)
}
pub fn g___ECD_OFFSET() -> R {
    __g(30)
}
pub fn g___ECD_COMMENT_SIZE() -> R {
    __g(31)
}
pub fn g___ECD_COMMENT() -> R {
    __g(32)
}
pub fn g___ECD_LOCATION() -> R {
    __g(33)
}
pub fn g__structCentralDir() -> R {
    __g(34)
}
pub fn g__stringCentralDir() -> R {
    __g(35)
}
pub fn g__sizeCentralDir() -> R {
    __g(36)
}
pub fn g___CD_SIGNATURE() -> R {
    __g(37)
}
pub fn g___CD_CREATE_VERSION() -> R {
    __g(38)
}
pub fn g___CD_CREATE_SYSTEM() -> R {
    __g(39)
}
pub fn g___CD_EXTRACT_VERSION() -> R {
    __g(40)
}
pub fn g___CD_EXTRACT_SYSTEM() -> R {
    __g(41)
}
pub fn g___CD_FLAG_BITS() -> R {
    __g(42)
}
pub fn g___CD_COMPRESS_TYPE() -> R {
    __g(43)
}
pub fn g___CD_TIME() -> R {
    __g(44)
}
pub fn g___CD_DATE() -> R {
    __g(45)
}
pub fn g___CD_CRC() -> R {
    __g(46)
}
pub fn g___CD_COMPRESSED_SIZE() -> R {
    __g(47)
}
pub fn g___CD_UNCOMPRESSED_SIZE() -> R {
    __g(48)
}
pub fn g___CD_FILENAME_LENGTH() -> R {
    __g(49)
}
pub fn g___CD_EXTRA_FIELD_LENGTH() -> R {
    __g(50)
}
pub fn g___CD_COMMENT_LENGTH() -> R {
    __g(51)
}
pub fn g___CD_DISK_NUMBER_START() -> R {
    __g(52)
}
pub fn g___CD_INTERNAL_FILE_ATTRIBUTES() -> R {
    __g(53)
}
pub fn g___CD_EXTERNAL_FILE_ATTRIBUTES() -> R {
    __g(54)
}
pub fn g___CD_LOCAL_HEADER_OFFSET() -> R {
    __g(55)
}
pub fn g___MASK_ENCRYPTED() -> R {
    __g(56)
}
pub fn g___MASK_COMPRESS_OPTION_1() -> R {
    __g(57)
}
pub fn g___MASK_USE_DATA_DESCRIPTOR() -> R {
    __g(58)
}
pub fn g___MASK_COMPRESSED_PATCH() -> R {
    __g(59)
}
pub fn g___MASK_STRONG_ENCRYPTION() -> R {
    __g(60)
}
pub fn g___MASK_UTF_FILENAME() -> R {
    __g(61)
}
pub fn g__structFileHeader() -> R {
    __g(62)
}
pub fn g__stringFileHeader() -> R {
    __g(63)
}
pub fn g__sizeFileHeader() -> R {
    __g(64)
}
pub fn g___FH_SIGNATURE() -> R {
    __g(65)
}
pub fn g___FH_EXTRACT_VERSION() -> R {
    __g(66)
}
pub fn g___FH_EXTRACT_SYSTEM() -> R {
    __g(67)
}
pub fn g___FH_GENERAL_PURPOSE_FLAG_BITS() -> R {
    __g(68)
}
pub fn g___FH_COMPRESSION_METHOD() -> R {
    __g(69)
}
pub fn g___FH_LAST_MOD_TIME() -> R {
    __g(70)
}
pub fn g___FH_LAST_MOD_DATE() -> R {
    __g(71)
}
pub fn g___FH_CRC() -> R {
    __g(72)
}
pub fn g___FH_COMPRESSED_SIZE() -> R {
    __g(73)
}
pub fn g___FH_UNCOMPRESSED_SIZE() -> R {
    __g(74)
}
pub fn g___FH_FILENAME_LENGTH() -> R {
    __g(75)
}
pub fn g___FH_EXTRA_FIELD_LENGTH() -> R {
    __g(76)
}
pub fn g__structEndArchive64Locator() -> R {
    __g(77)
}
pub fn g__stringEndArchive64Locator() -> R {
    __g(78)
}
pub fn g__sizeEndCentDir64Locator() -> R {
    __g(79)
}
pub fn g__structEndArchive64() -> R {
    __g(80)
}
pub fn g__stringEndArchive64() -> R {
    __g(81)
}
pub fn g__sizeEndCentDir64() -> R {
    __g(82)
}
pub fn g___CD64_SIGNATURE() -> R {
    __g(83)
}
pub fn g___CD64_DIRECTORY_RECSIZE() -> R {
    __g(84)
}
pub fn g___CD64_CREATE_VERSION() -> R {
    __g(85)
}
pub fn g___CD64_EXTRACT_VERSION() -> R {
    __g(86)
}
pub fn g___CD64_DISK_NUMBER() -> R {
    __g(87)
}
pub fn g___CD64_DISK_NUMBER_START() -> R {
    __g(88)
}
pub fn g___CD64_NUMBER_ENTRIES_THIS_DISK() -> R {
    __g(89)
}
pub fn g___CD64_NUMBER_ENTRIES_TOTAL() -> R {
    __g(90)
}
pub fn g___CD64_DIRECTORY_SIZE() -> R {
    __g(91)
}
pub fn g___CD64_OFFSET_START_CENTDIR() -> R {
    __g(92)
}
pub fn g___DD_SIGNATURE() -> R {
    __g(93)
}
pub fn g___EXTRA_FIELD_STRUCT() -> R {
    __g(94)
}
pub fn g__ZipInfo() -> R {
    __g(95)
}
pub fn g___crctable() -> R {
    __g(96)
}
pub fn g__LZMACompressor() -> R {
    __g(97)
}
pub fn g__LZMADecompressor() -> R {
    __g(98)
}
pub fn g__compressor_names() -> R {
    __g(99)
}
pub fn g___SharedFile() -> R {
    __g(100)
}
pub fn g___Tellable() -> R {
    __g(101)
}
pub fn g__ZipExtFile() -> R {
    __g(102)
}
pub fn g___ZipWriteFile() -> R {
    __g(103)
}
pub fn g__ZipFile() -> R {
    __g(104)
}
pub fn g__PyZipFile() -> R {
    __g(105)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "binascii" => p::codecs::binascii::module(),
        "importlib" => p::weak::importlib::module(),
        "io" => p::io::module(),
        "os" => p::os::module(),
        "shutil" => crate::shutil::module(),
        "stat" => p::os::stat_::module(),
        "struct" => p::structs::module(),
        "sys" => p::os::sys::module(),
        "threading" => p::threading::module(),
        "time" => p::time::module(),
        "_strip_extra" => _strip_extra__f(),
        "_check_zipfile" => _check_zipfile__f(),
        "is_zipfile" => is_zipfile__f(),
        "_EndRecData64" => _EndRecData64__f(),
        "_EndRecData" => _EndRecData__f(),
        "_sanitize_filename" => _sanitize_filename__f(),
        "_gen_crc" => _gen_crc__f(),
        "_ZipDecrypter" => _ZipDecrypter__f(),
        "_check_compression" => _check_compression__f(),
        "_get_compressor" => _get_compressor__f(),
        "_get_decompressor" => _get_decompressor__f(),
        "main" => main__f(),
        "Path" => __k(239),
        "CompleteDirs" => __k(240),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(118); static __K: p::Globals = p::Globals::new(241); }
static __CONSTS: &[fn() -> Val] = &[
    || p::native_attr(&p::codecs::binascii::module(), S::crc32),
    || p::stub("bz2"),
    || p::stub("lzma"),
    || Val::str("BadZipFile"),
    || Val::str("BadZipfile"),
    || Val::str("error"),
    || Val::str("ZIP_STORED"),
    || Val::str("ZIP_DEFLATED"),
    || Val::str("ZIP_BZIP2"),
    || Val::str("ZIP_LZMA"),
    || Val::str("is_zipfile"),
    || Val::str("ZipInfo"),
    || Val::str("ZipFile"),
    || Val::str("PyZipFile"),
    || Val::str("LargeZipFile"),
    || Val::str("Path"),
    || p::tval(T::Exception),
    || Val::bytes(b"<4s4H2LH"),
    || Val::bytes(b"PK\x05\x06"),
    || Val::str("<4s4B4HL2L5H2L"),
    || Val::bytes(b"PK\x01\x02"),
    || Val::str("<4s2B4HL2L2H"),
    || Val::bytes(b"PK\x03\x04"),
    || Val::str("<4sLQL"),
    || Val::bytes(b"PK\x06\x07"),
    || Val::str("<4sQ2H2L4Q"),
    || Val::bytes(b"PK\x06\x06"),
    || Val::str("<HH"),
    || Val::bytes(b""),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("rb"),
    || Val::str("Unknown I/O error"),
    || Val::str("zipfiles that span multiple disks are not supported"),
    || Val::str("Corrupt zip64 end of central directory locator"),
    || Val::str("Zip64 end of central directory record not found"),
    || Val::str("Corrupt zip64 end of central directory record"),
    || Val::bytes(b"\x00\x00"),
    || p::native_attr(&p::os::module(), S::sep),
    || Val::str("/"),
    || p::native_attr(&p::os::module(), S::altsep),
    || p::tval(T::Object),
    || {
        Val::tuple([
            Val::str("orig_filename"),
            Val::str("filename"),
            Val::str("date_time"),
            Val::str("compress_type"),
            Val::str("_compresslevel"),
            Val::str("comment"),
            Val::str("extra"),
            Val::str("create_system"),
            Val::str("create_version"),
            Val::str("extract_version"),
            Val::str("reserved"),
            Val::str("flag_bits"),
            Val::str("volume"),
            Val::str("internal_attr"),
            Val::str("external_attr"),
            Val::str("header_offset"),
            Val::str("CRC"),
            Val::str("compress_size"),
            Val::str("file_size"),
            Val::str("_raw_time"),
            Val::str("_end_offset"),
        ])
    },
    || Val::str("ZIP does not support timestamps before 1980"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::str("NoName"),
    || Val::tuple([Val::Int(1980i64), Val::Int(1i64), Val::Int(1i64), Val::Int(0i64), Val::Int(0i64), Val::Int(0i64)]),
    || Val::str("<%s filename=%r"),
    || Val::str(" compress_type=%s"),
    || p::native_attr(&p::os::stat_::module(), S::filemode),
    || Val::str(" filemode=%r"),
    || Val::str(" external_attr=%#x"),
    || Val::str(" file_size=%r"),
    || Val::str(" compress_size=%r"),
    || Val::str(">"),
    || Val::str("<HHQQ"),
    || Val::str("ascii"),
    || Val::str("utf-8"),
    || p::native_attr(&p::structs::module(), S::unpack),
    || Val::str("Corrupt extra field %04x (size=%d)"),
    || p::big_int("18446744073709551615"),
    || Val::str("File size"),
    || Val::str("<Q"),
    || Val::str("Compress size"),
    || Val::str("Header offset"),
    || p::native_attr(&p::structs::module(), S::error),
    || Val::str("<BL"),
    || Val::str("Empty unicode path extra field (0x7075)"),
    || Val::str("Corrupt unicode path extra field (0x7075)"),
    || Val::str("Corrupt unicode path extra field (0x7075): invalid utf-8 bytes"),
    || p::native_attr(&p::os::module(), S::PathLike),
    || {
        Val::tuple([
            Val::Int(2107i64),
            Val::Int(12i64),
            Val::Int(31i64),
            Val::Int(23i64),
            Val::Int(59i64),
            Val::Int(59i64),
        ])
    },
    || p::native_attr(&p::os::module(), S::path),
    || p::tval(T::ClassMethod),
    || p::builtins::function(S::map).unwrap_or_default(),
    || Val::str("id"),
    || Val::str("<BBH"),
    || p::tval(T::Property),
    || Val::str("<H"),
    || Val::str("store"),
    || Val::str("shrink"),
    || Val::str("reduce"),
    || Val::str("implode"),
    || Val::str("tokenize"),
    || Val::str("deflate"),
    || Val::str("deflate64"),
    || Val::str("bzip2"),
    || Val::str("lzma"),
    || Val::str("terse"),
    || Val::str("lz77"),
    || Val::str("wavpack"),
    || Val::str("ppmd"),
    || Val::str("Compression requires the (missing) zlib module"),
    || Val::str("Compression requires the (missing) bz2 module"),
    || Val::str("Compression requires the (missing) lzma module"),
    || Val::str("That compression method is not supported"),
    || Val::str("compression type %d (%s)"),
    || Val::str("compression type %d"),
    || {
        Val::str(
            "Can't reposition in the ZIP file while there is an open writing handle on it. Close the writing handle before trying to read.",
        )
    },
    || p::native_attr(&p::os::module(), S::SEEK_CUR),
    || {
        Val::str(
            "Can't read from the ZIP file while there is an open writing handle on it. Close the writing handle before trying to read.",
        )
    },
    || p::native_attr(&p::io::module(), S::BufferedIOBase),
    || Val::str("Bad password for file %r"),
    || Val::str("<%s.%s"),
    || Val::str(" name=%r mode=%r"),
    || Val::str(" [closed]"),
    || Val::bytes(b"\x0a"),
    || Val::str("I/O operation on closed file."),
    || Val::str("read from closed file."),
    || Val::str("Bad CRC-32 for file %r"),
    || p::tval(T::EOFError),
    || Val::str("seek on closed file."),
    || p::native_attr(&p::io::module(), S::UnsupportedOperation),
    || Val::str("underlying stream is not seekable"),
    || p::native_attr(&p::os::module(), S::SEEK_SET),
    || p::native_attr(&p::os::module(), S::SEEK_END),
    || Val::str("whence must be os.SEEK_SET (0), os.SEEK_CUR (1), or os.SEEK_END (2)"),
    || Val::str("tell on closed file."),
    || Val::str("File size too large, try using force_zip64"),
    || Val::str("Compressed size too large, try using force_zip64"),
    || Val::str("<LLQQ"),
    || Val::str("<LLLL"),
    || Val::tuple([Val::str("r"), Val::str("w"), Val::str("x"), Val::str("a")]),
    || Val::str("ZipFile requires mode 'r', 'w', 'x', or 'a'"),
    || Val::str("metadata_encoding is only supported for reading files"),
    || Val::str("r"),
    || Val::str("w"),
    || Val::str("w+b"),
    || Val::str("x"),
    || Val::str("x+b"),
    || Val::str("a"),
    || Val::str("r+b"),
    || Val::str("wb"),
    || Val::str("xb"),
    || Val::tuple([Val::str("w"), Val::str("x")]),
    || Val::str("Mode must be 'r', 'w', 'x', or 'a'"),
    || Val::str(" file=%r"),
    || Val::str(" filename=%r"),
    || Val::str(" mode=%r"),
    || Val::str("File is not a zip file"),
    || Val::str("given, inferred, offset"),
    || Val::str("Bad offset for central directory"),
    || Val::str("Truncated central directory"),
    || Val::str("Bad magic number for central directory"),
    || Val::str("cp437"),
    || Val::str("zip file version %.1f"),
    || Val::str("total"),
    || Val::tuple([Val::str("File Name"), Val::str("Modified    "), Val::str("Size")]),
    || Val::str("%-46s %19s %12s"),
    || Val::str("%d-%02d-%02d %02d:%02d:%02d"),
    || Val::str("%-46s %s %12d"),
    || Val::str("There is no item named %r in the archive"),
    || Val::str("pwd: expected bytes, got %s"),
    || Val::str("comment: expected bytes, got %s"),
    || Val::str("Archive comment is too long; truncating to %d bytes"),
    || p::const_set([Val::str("r"), Val::str("w")]),
    || Val::str("open() requires mode \"r\" or \"w\""),
    || Val::str("pwd is only supported for reading files"),
    || Val::str("Attempt to use ZIP archive that was already closed"),
    || Val::str("Truncated file header"),
    || Val::str("Bad magic number for file header"),
    || Val::str("compressed patched data (flag bit 5)"),
    || Val::str("strong encryption (flag bit 6)"),
    || Val::str("File name in directory %r and header %r differ."),
    || Val::str("/zipfile/__init__.py"),
    || Val::str("File %r is encrypted, password required for extraction"),
    || Val::str("force_zip64 is True, but allowZip64 was False when opening the ZIP file."),
    || {
        Val::str(
            "Can't write to the ZIP file while there is another write handle open on it. Close the first handle before opening another.",
        )
    },
    || Val::str("Filesize would require ZIP64 extensions"),
    || Val::str(":<>|\"?*"),
    || p::tval(T::Str),
    || Val::str("_"),
    || Val::str(" ."),
    || Val::str(""),
    || Val::str("Empty filename."),
    || Val::str("Duplicate name: %r"),
    || Val::tuple([Val::str("w"), Val::str("x"), Val::str("a")]),
    || Val::str("write() requires mode 'w', 'x', or 'a'"),
    || Val::str("Attempt to write ZIP archive that was already closed"),
    || Val::str("Files count"),
    || Val::str("Filesize"),
    || Val::str("Zipfile size"),
    || Val::str(" would require ZIP64 extensions"),
    || Val::str("Attempt to write to ZIP archive that was already closed"),
    || Val::str("Can't write to ZIP archive while an open writing handle exists"),
    || Val::str("Can't write to ZIP archive while an open writing handle exists."),
    || Val::str("The given ZipInfo does not describe a directory"),
    || Val::str("Expected type str or ZipInfo"),
    || {
        Val::str(
            "Can't close the ZIP file while there is an open writing handle on it. Close the writing handle before closing the zip.",
        )
    },
    || Val::tuple([Val::Int(1i64)]),
    || Val::str("Q"),
    || Val::str("Central directory offset"),
    || Val::str("Central directory size"),
    || Val::str("path"),
    || Val::str("file"),
    || Val::str("%s %r skipped by filterfunc"),
    || Val::str("__init__.py"),
    || Val::str("%s/%s"),
    || Val::str("Adding package in"),
    || Val::str("as"),
    || Val::str("Adding"),
    || Val::str("file %r skipped by filterfunc"),
    || Val::str("Adding files from directory"),
    || Val::str("Files added with writepy() must end with \".py\""),
    || Val::str("Adding file"),
    || Val::str("Compiling"),
    || p::stub("py_compile.compile"),
    || p::stub("py_compile.PyCompileError"),
    || Val::str(".py"),
    || Val::str(".pyc"),
    || p::native_attr(&p::weak::importlib::module(), S::util),
    || p::native_attr(&p::os::sys::module(), S::flags),
    || Val::str("invalid value for 'optimize': {!r}"),
    || Val::str("A simple command-line interface for zipfile module."),
    || p::stub("argparse.ArgumentParser"),
    || Val::str("-l"),
    || Val::str("--list"),
    || Val::str("<zipfile>"),
    || Val::str("Show listing of a zipfile"),
    || Val::str("-e"),
    || Val::str("--extract"),
    || Val::tuple([Val::str("<zipfile>"), Val::str("<output_dir>")]),
    || Val::str("Extract zipfile into target dir"),
    || Val::str("-c"),
    || Val::str("--create"),
    || Val::str("+"),
    || Val::tuple([Val::str("<name>"), Val::str("<file>")]),
    || Val::str("Create zipfile from sources"),
    || Val::str("-t"),
    || Val::str("--test"),
    || Val::str("Test if a zipfile is valid"),
    || Val::str("--metadata-encoding"),
    || Val::str("<encoding>"),
    || Val::str("Specify encoding of member names for -l, -e and -t"),
    || Val::str("The following enclosed file is corrupted: {!r}"),
    || Val::str("Done testing"),
    || Val::str("Non-conforming encodings not supported with -c."),
    || p::native_attr(&p::os::sys::module(), S::stderr),
    || p::native_attr(&p::os::module(), S::curdir),
    || p::native_attr(&p::os::module(), S::pardir),
    || p::stub("zipfile._path.Path"),
    || p::stub("zipfile._path.CompleteDirs"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "zlib",
    "crc32",
    "bz2",
    "lzma",
    "__all__",
    "BadZipFile",
    "LargeZipFile",
    "error",
    "BadZipfile",
    "ZIP64_LIMIT",
    "ZIP_FILECOUNT_LIMIT",
    "ZIP_MAX_COMMENT",
    "ZIP_STORED",
    "ZIP_DEFLATED",
    "ZIP_BZIP2",
    "ZIP_LZMA",
    "DEFAULT_VERSION",
    "ZIP64_VERSION",
    "BZIP2_VERSION",
    "LZMA_VERSION",
    "MAX_EXTRACT_VERSION",
    "structEndArchive",
    "stringEndArchive",
    "sizeEndCentDir",
    "_ECD_SIGNATURE",
    "_ECD_DISK_NUMBER",
    "_ECD_DISK_START",
    "_ECD_ENTRIES_THIS_DISK",
    "_ECD_ENTRIES_TOTAL",
    "_ECD_SIZE",
    "_ECD_OFFSET",
    "_ECD_COMMENT_SIZE",
    "_ECD_COMMENT",
    "_ECD_LOCATION",
    "structCentralDir",
    "stringCentralDir",
    "sizeCentralDir",
    "_CD_SIGNATURE",
    "_CD_CREATE_VERSION",
    "_CD_CREATE_SYSTEM",
    "_CD_EXTRACT_VERSION",
    "_CD_EXTRACT_SYSTEM",
    "_CD_FLAG_BITS",
    "_CD_COMPRESS_TYPE",
    "_CD_TIME",
    "_CD_DATE",
    "_CD_CRC",
    "_CD_COMPRESSED_SIZE",
    "_CD_UNCOMPRESSED_SIZE",
    "_CD_FILENAME_LENGTH",
    "_CD_EXTRA_FIELD_LENGTH",
    "_CD_COMMENT_LENGTH",
    "_CD_DISK_NUMBER_START",
    "_CD_INTERNAL_FILE_ATTRIBUTES",
    "_CD_EXTERNAL_FILE_ATTRIBUTES",
    "_CD_LOCAL_HEADER_OFFSET",
    "_MASK_ENCRYPTED",
    "_MASK_COMPRESS_OPTION_1",
    "_MASK_USE_DATA_DESCRIPTOR",
    "_MASK_COMPRESSED_PATCH",
    "_MASK_STRONG_ENCRYPTION",
    "_MASK_UTF_FILENAME",
    "structFileHeader",
    "stringFileHeader",
    "sizeFileHeader",
    "_FH_SIGNATURE",
    "_FH_EXTRACT_VERSION",
    "_FH_EXTRACT_SYSTEM",
    "_FH_GENERAL_PURPOSE_FLAG_BITS",
    "_FH_COMPRESSION_METHOD",
    "_FH_LAST_MOD_TIME",
    "_FH_LAST_MOD_DATE",
    "_FH_CRC",
    "_FH_COMPRESSED_SIZE",
    "_FH_UNCOMPRESSED_SIZE",
    "_FH_FILENAME_LENGTH",
    "_FH_EXTRA_FIELD_LENGTH",
    "structEndArchive64Locator",
    "stringEndArchive64Locator",
    "sizeEndCentDir64Locator",
    "structEndArchive64",
    "stringEndArchive64",
    "sizeEndCentDir64",
    "_CD64_SIGNATURE",
    "_CD64_DIRECTORY_RECSIZE",
    "_CD64_CREATE_VERSION",
    "_CD64_EXTRACT_VERSION",
    "_CD64_DISK_NUMBER",
    "_CD64_DISK_NUMBER_START",
    "_CD64_NUMBER_ENTRIES_THIS_DISK",
    "_CD64_NUMBER_ENTRIES_TOTAL",
    "_CD64_DIRECTORY_SIZE",
    "_CD64_OFFSET_START_CENTDIR",
    "_DD_SIGNATURE",
    "_EXTRA_FIELD_STRUCT",
    "ZipInfo",
    "_crctable",
    "LZMACompressor",
    "LZMADecompressor",
    "compressor_names",
    "_SharedFile",
    "_Tellable",
    "ZipExtFile",
    "_ZipWriteFile",
    "ZipFile",
    "PyZipFile",
    "_strip_extra",
    "_check_zipfile",
    "is_zipfile",
    "_EndRecData64",
    "_EndRecData",
    "_sanitize_filename",
    "_gen_crc",
    "_ZipDecrypter",
    "_check_compression",
    "_get_compressor",
    "_get_decompressor",
    "main",
];
pub fn _strip_extra(mut extra: Val, mut xids: Val) -> R {
    let mut unpack = Val::Unbound;
    let mut modified = Val::Unbound;
    let mut buffer = Val::Unbound;
    let mut start = Val::Unbound;
    let mut i = Val::Unbound;
    let mut xid = Val::Unbound;
    let mut xlen = Val::Unbound;
    let mut j = Val::Unbound;
    unpack = p::attr(&__g(94)?, S::unpack)?;
    modified = Val::Bool(false);
    buffer = Val::list(vec![]);
    let t11_ = Val::Int(0i64);
    start = t11_.clone();
    i = t11_;
    'l12_: while p::le(&p::add(&i, 4i64)?, p::len(&extra)?)? {
        let t13_ = p::call(&unpack, Args::from([p::slice(&extra, &i, &p::add(&i, 4i64)?, &Val::None)?]))?;
        let [t14_, t15_] = p::unpack::<2>(&t13_)?;
        xid = t14_;
        xlen = t15_;
        j = p::add(&p::add(&i, 4i64)?, &xlen)?;
        if p::contains(&xids, &xid)? {
            if p::ne(&i, &start)? {
                p::call_method(&buffer, S::append, Args::from([p::slice(&extra, &start, &i, &Val::None)?]))?;
            }
            start = j.clone();
            modified = Val::Bool(true);
        }
        i = j.clone();
    }
    if !p::truthy(&modified)? {
        return Ok(extra.clone());
    }
    if p::ne(&start, p::len(&extra)?)? {
        p::call_method(&buffer, S::append, Args::from([p::slice(&extra, &start, &Val::None, &Val::None)?]))?;
    }
    return Ok(p::call_method(&__k(28), S::join, Args::from([buffer.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _strip_extra__v(a: &mut [Val]) -> R {
    _strip_extra(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _strip_extra__D: p::FnDef = p::FnDef {
    name: "_strip_extra",
    qualname: "_strip_extra",
    module: __NAME,
    params: &[(S::extra, p::Kind::Normal), (S::xids, p::Kind::Normal)],
};
pub fn _strip_extra__f() -> Val {
    p::cached(&__G, 106, || p::Func::plain(&_strip_extra__D, _strip_extra__v, vec![]))
}
pub fn _check_zipfile(mut fp: Val) -> R {
    let r17_: R<()> = 'try16_: {
        if p::t!('try16_, p::truthy(&p::t!('try16_, _EndRecData(fp.clone())))) {
            return Ok(Val::Bool(true));
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r17_ {
        Ok(()) => {}
        Err(e18_) => {
            if e18_.is(T::OSError) {
            } else {
                return Err(e18_);
            }
        }
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_zipfile__v(a: &mut [Val]) -> R {
    _check_zipfile(std::mem::take(&mut a[0]))
}
static _check_zipfile__D: p::FnDef = p::FnDef {
    name: "_check_zipfile",
    qualname: "_check_zipfile",
    module: __NAME,
    params: &[(S::fp, p::Kind::Normal)],
};
pub fn _check_zipfile__f() -> Val {
    p::cached(&__G, 107, || p::Func::plain(&_check_zipfile__D, _check_zipfile__v, vec![]))
}
pub fn is_zipfile(mut filename: Val) -> R {
    let mut result = Val::Unbound;
    let mut fp = Val::Unbound;
    result = Val::Bool(false);
    let r20_: R<()> = 'try19_: {
        if p::t!('try19_, p::has_attr(&filename, S::read)) {
            result = p::t!('try19_, _check_zipfile(filename.clone()));
        } else {
            let cm22_ = p::t!('try19_, p::call(&__k(29), Args::from([filename.clone(), __k(30)])));
            let t25_ = p::t!('try19_, p::enter(&cm22_));
            let f24_ = 'fin23_: {
                fp = t25_;
                result = p::f!('fin23_, _check_zipfile(fp.clone()));
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::t!('try19_, p::leave(&cm22_, f24_)) {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'try19_ Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r20_ {
        Ok(()) => {}
        Err(e21_) => {
            if (e21_.is(T::OSError) || e21_.matches(&__g(5)?)?) {
            } else {
                return Err(e21_);
            }
        }
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn is_zipfile__v(a: &mut [Val]) -> R {
    is_zipfile(std::mem::take(&mut a[0]))
}
static is_zipfile__D: p::FnDef =
    p::FnDef { name: "is_zipfile", qualname: "is_zipfile", module: __NAME, params: &[(S::filename, p::Kind::Normal)] };
pub fn is_zipfile__f() -> Val {
    p::cached(&__G, 108, || p::Func::plain(&is_zipfile__D, is_zipfile__v, vec![]))
}
pub fn _EndRecData64(mut fpin: Val, mut offset: Val, mut endrec: Val) -> R {
    let mut data = Val::Unbound;
    let mut sig = Val::Unbound;
    let mut diskno = Val::Unbound;
    let mut reloff = Val::Unbound;
    let mut disks = Val::Unbound;
    let mut extrasz = Val::Unbound;
    let mut sz = Val::Unbound;
    let mut create_version = Val::Unbound;
    let mut read_version = Val::Unbound;
    let mut disk_num = Val::Unbound;
    let mut disk_dir = Val::Unbound;
    let mut dircount = Val::Unbound;
    let mut dircount2 = Val::Unbound;
    let mut dirsize = Val::Unbound;
    let mut diroffset = Val::Unbound;
    p::augment(p::Op::Sub, __g(79)?, &mut offset)?;
    if p::lt(&offset, 0i64)? {
        return Ok(endrec.clone());
    }
    p::call_method(&fpin, S::seek, Args::from([offset.clone()]))?;
    data = p::call_method(&fpin, S::read, Args::from([__g(79)?]))?;
    if p::ne(p::len(&data)?, &__g(79)?)? {
        {
            let e = p::raised(p::construct(T::OSError, Args::from([__k(31)]))?);
            return Err(e);
        }
    }
    let t26_ = p::structs::unpack(Args::from([__g(77)?, data.clone()]))?;
    let [t27_, t28_, t29_, t30_] = p::unpack::<4>(&t26_)?;
    sig = t27_;
    diskno = t28_;
    reloff = t29_;
    disks = t30_;
    if p::ne(&sig, &__g(78)?)? {
        return Ok(endrec.clone());
    }
    if (p::ne(&diskno, 0i64)? || p::gt(&disks, 1i64)?) {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(32)]))?);
            return Err(e);
        }
    }
    p::augment(p::Op::Sub, __g(82)?, &mut offset)?;
    if p::gt(&reloff, &offset)? {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(33)]))?);
            return Err(e);
        }
    }
    p::call_method(&fpin, S::seek, Args::from([reloff.clone()]))?;
    extrasz = p::sub(&offset, &reloff)?;
    data = p::call_method(&fpin, S::read, Args::from([__g(82)?]))?;
    if p::ne(p::len(&data)?, &__g(82)?)? {
        {
            let e = p::raised(p::construct(T::OSError, Args::from([__k(31)]))?);
            return Err(e);
        }
    }
    if (!p::truthy(&p::call_method(&data, S::startswith, Args::from([__g(81)?]))?)? && p::ne(&reloff, &offset)?) {
        p::call_method(&fpin, S::seek, Args::from([offset.clone()]))?;
        extrasz = Val::Int(0i64);
        data = p::call_method(&fpin, S::read, Args::from([__g(82)?]))?;
        if p::ne(p::len(&data)?, &__g(82)?)? {
            {
                let e = p::raised(p::construct(T::OSError, Args::from([__k(31)]))?);
                return Err(e);
            }
        }
    }
    if !p::truthy(&p::call_method(&data, S::startswith, Args::from([__g(81)?]))?)? {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(34)]))?);
            return Err(e);
        }
    }
    let t31_ = p::structs::unpack(Args::from([__g(80)?, data.clone()]))?;
    let [t32_, t33_, t34_, t35_, t36_, t37_, t38_, t39_, t40_, t41_] = p::unpack::<10>(&t31_)?;
    sig = t32_;
    sz = t33_;
    create_version = t34_;
    read_version = t35_;
    disk_num = t36_;
    disk_dir = t37_;
    dircount = t38_;
    dircount2 = t39_;
    dirsize = t40_;
    diroffset = t41_;
    if (p::ne(&p::add(&diroffset, &dirsize)?, &reloff)? || p::ne(&p::add(&sz, 12i64)?, &p::add(&__g(82)?, &extrasz)?)?)
    {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(35)]))?);
            return Err(e);
        }
    }
    let t42_ = sig.clone();
    p::setitem(&endrec, &__g(24)?, t42_)?;
    let t43_ = disk_num.clone();
    p::setitem(&endrec, &__g(25)?, t43_)?;
    let t44_ = disk_dir.clone();
    p::setitem(&endrec, &__g(26)?, t44_)?;
    let t45_ = dircount.clone();
    p::setitem(&endrec, &__g(27)?, t45_)?;
    let t46_ = dircount2.clone();
    p::setitem(&endrec, &__g(28)?, t46_)?;
    let t47_ = dirsize.clone();
    p::setitem(&endrec, &__g(29)?, t47_)?;
    let t48_ = diroffset.clone();
    p::setitem(&endrec, &__g(30)?, t48_)?;
    let t49_ = p::sub(&offset, &extrasz)?;
    p::setitem(&endrec, &__g(33)?, t49_)?;
    return Ok(endrec.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _EndRecData64__v(a: &mut [Val]) -> R {
    _EndRecData64(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _EndRecData64__D: p::FnDef = p::FnDef {
    name: "_EndRecData64",
    qualname: "_EndRecData64",
    module: __NAME,
    params: &[(S::fpin, p::Kind::Normal), (S::offset, p::Kind::Normal), (S::endrec, p::Kind::Normal)],
};
pub fn _EndRecData64__f() -> Val {
    p::cached(&__G, 109, || p::Func::plain(&_EndRecData64__D, _EndRecData64__v, vec![]))
}
pub fn _EndRecData(mut fpin: Val) -> R {
    let mut filesize = Val::Unbound;
    let mut data = Val::Unbound;
    let mut endrec = Val::Unbound;
    let mut maxCommentStart = Val::Unbound;
    let mut start = Val::Unbound;
    let mut recData = Val::Unbound;
    let mut commentSize = Val::Unbound;
    let mut comment = Val::Unbound;
    p::call_method(&fpin, S::seek, Args::from([Val::Int(0i64), Val::Int(2i64)]))?;
    filesize = p::call_method(&fpin, S::tell, Args::default())?;
    let r51_: R<()> = 'try50_: {
        p::t!('try50_, p::call_method(&fpin, S::seek, Args::from([p::t!('try50_, p::neg(&p::t!('try50_, __g(23)))), Val::Int(2i64)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r51_ {
        Ok(()) => {}
        Err(e52_) => {
            if e52_.is(T::OSError) {
                return Ok(Val::None);
            } else {
                return Err(e52_);
            }
        }
    }
    data = p::call_method(&fpin, S::read, Args::from([__g(23)?]))?;
    if (p::eq(p::len(&data)?, &__g(23)?)?
        && p::eq(&p::slice(&data, &Val::Int(0i64), &Val::Int(4i64), &Val::None)?, &__g(22)?)?
        && p::eq(&p::slice(&data, &Val::Int((-2i64)), &Val::None, &Val::None)?, &__k(36))?)
    {
        endrec = p::structs::unpack(Args::from([__g(21)?, data.clone()]))?;
        endrec = Val::list(p::to_vec(&endrec)?);
        p::call_method(&endrec, S::append, Args::from([__k(28)]))?;
        p::call_method(&endrec, S::append, Args::from([p::sub(&filesize, &__g(23)?)?]))?;
        return Ok(_EndRecData64(fpin.clone(), p::sub(&filesize, &__g(23)?)?, endrec.clone())?);
    }
    maxCommentStart = p::builtins::max2(p::sub(&p::sub(&filesize, &__g(11)?)?, &__g(23)?)?, Val::Int(0i64))?;
    p::call_method(&fpin, S::seek, Args::from([maxCommentStart.clone(), Val::Int(0i64)]))?;
    data = p::call_method(&fpin, S::read, Args::from([p::add(&__g(11)?, &__g(23)?)?]))?;
    start = p::call_method(&data, S::rfind, Args::from([__g(22)?]))?;
    if p::ge(&start, 0i64)? {
        recData = p::slice(&data, &start, &p::add(&start, &__g(23)?)?, &Val::None)?;
        if p::ne(p::len(&recData)?, &__g(23)?)? {
            return Ok(Val::None);
        }
        endrec = Val::list(p::to_vec(&p::structs::unpack(Args::from([__g(21)?, recData.clone()]))?)?);
        commentSize = p::getitem(&endrec, &__g(31)?)?;
        comment = p::slice(
            &data,
            &p::add(&start, &__g(23)?)?,
            &p::add(&p::add(&start, &__g(23)?)?, &commentSize)?,
            &Val::None,
        )?;
        p::call_method(&endrec, S::append, Args::from([comment.clone()]))?;
        p::call_method(&endrec, S::append, Args::from([p::add(&maxCommentStart, &start)?]))?;
        return Ok(_EndRecData64(fpin.clone(), p::add(&maxCommentStart, &start)?, endrec.clone())?);
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _EndRecData__v(a: &mut [Val]) -> R {
    _EndRecData(std::mem::take(&mut a[0]))
}
static _EndRecData__D: p::FnDef =
    p::FnDef { name: "_EndRecData", qualname: "_EndRecData", module: __NAME, params: &[(S::fpin, p::Kind::Normal)] };
pub fn _EndRecData__f() -> Val {
    p::cached(&__G, 110, || p::Func::plain(&_EndRecData__D, _EndRecData__v, vec![]))
}
pub fn _sanitize_filename(mut filename: Val) -> R {
    let mut null_byte = Val::Unbound;
    null_byte = p::call_method(&filename, S::find, Args::from([p::builtins::chr(&Val::Int(0i64))?]))?;
    if p::ge(&null_byte, 0i64)? {
        filename = p::slice(&filename, &Val::Int(0i64), &null_byte, &Val::None)?;
    }
    if (!p::eq_str(&__k(37), "/")? && p::contains(&filename, &__k(37))?) {
        filename = p::call_method(&filename, S::replace, Args::from([__k(37), __k(38)]))?;
    }
    if (p::truthy(&__k(39))? && !p::eq_str(&__k(39), "/")? && p::contains(&filename, &__k(39))?) {
        filename = p::call_method(&filename, S::replace, Args::from([__k(39), __k(38)]))?;
    }
    return Ok(filename.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _sanitize_filename__v(a: &mut [Val]) -> R {
    _sanitize_filename(std::mem::take(&mut a[0]))
}
static _sanitize_filename__D: p::FnDef = p::FnDef {
    name: "_sanitize_filename",
    qualname: "_sanitize_filename",
    module: __NAME,
    params: &[(S::filename, p::Kind::Normal)],
};
pub fn _sanitize_filename__f() -> Val {
    p::cached(&__G, 111, || p::Func::plain(&_sanitize_filename__D, _sanitize_filename__v, vec![]))
}
pub fn ZipInfo___init___53(mut self_: Val, mut filename: Val, mut date_time: Val) -> R {
    let t54_ = filename.clone();
    p::set_attr(&self_, S::orig_filename, t54_)?;
    filename = _sanitize_filename(filename.clone())?;
    let t55_ = filename.clone();
    p::set_attr(&self_, S::filename, t55_)?;
    let t56_ = date_time.clone();
    p::set_attr(&self_, S::date_time, t56_)?;
    if p::lt(&p::at(&date_time, 0i64)?, 1980i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(42)]))?);
            return Err(e);
        }
    }
    let t57_ = __g(12)?;
    p::set_attr(&self_, S::compress_type, t57_)?;
    let t58_ = Val::None;
    p::set_attr(&self_, S::_compresslevel, t58_)?;
    let t59_ = __k(28);
    p::set_attr(&self_, S::comment, t59_)?;
    let t60_ = __k(28);
    p::set_attr(&self_, S::extra, t60_)?;
    if p::eq_str(&__k(43), "win32")? {
        let t61_ = Val::Int(0i64);
        p::set_attr(&self_, S::create_system, t61_)?;
    } else {
        let t62_ = Val::Int(3i64);
        p::set_attr(&self_, S::create_system, t62_)?;
    }
    let t63_ = __g(16)?;
    p::set_attr(&self_, S::create_version, t63_)?;
    let t64_ = __g(16)?;
    p::set_attr(&self_, S::extract_version, t64_)?;
    let t65_ = Val::Int(0i64);
    p::set_attr(&self_, S::reserved, t65_)?;
    let t66_ = Val::Int(0i64);
    p::set_attr(&self_, S::flag_bits, t66_)?;
    let t67_ = Val::Int(0i64);
    p::set_attr(&self_, S::volume, t67_)?;
    let t68_ = Val::Int(0i64);
    p::set_attr(&self_, S::internal_attr, t68_)?;
    let t69_ = Val::Int(0i64);
    p::set_attr(&self_, S::external_attr, t69_)?;
    let t70_ = Val::Int(0i64);
    p::set_attr(&self_, S::compress_size, t70_)?;
    let t71_ = Val::Int(0i64);
    p::set_attr(&self_, S::file_size, t71_)?;
    let t72_ = Val::None;
    p::set_attr(&self_, S::_end_offset, t72_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo___init___53__v(a: &mut [Val]) -> R {
    ZipInfo___init___53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipInfo___init___53__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ZipInfo.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::filename, p::Kind::Normal), (S::date_time, p::Kind::Normal)],
};
pub fn ZipInfo___repr___73(mut self_: Val) -> R {
    let mut result = Val::Unbound;
    let mut hi = Val::Unbound;
    let mut lo = Val::Unbound;
    let mut isdir = Val::Unbound;
    result = Val::list(vec![p::modulo(
        &__k(46),
        &Val::tuple([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, p::attr(&self_, S::filename)?]),
    )?]);
    if p::ne(&p::attr(&self_, S::compress_type)?, &__g(12)?)? {
        p::call_method(
            &result,
            S::append,
            Args::from([p::modulo(
                &__k(47),
                &p::call_method(
                    &__g(99)?,
                    S::get,
                    Args::from([p::attr(&self_, S::compress_type)?, p::attr(&self_, S::compress_type)?]),
                )?,
            )?]),
        )?;
    }
    hi = p::shr(&p::attr(&self_, S::external_attr)?, 16i64)?;
    lo = p::bitand(&p::attr(&self_, S::external_attr)?, 65535i64)?;
    if p::truthy(&hi)? {
        p::call_method(
            &result,
            S::append,
            Args::from([p::modulo(&__k(49), &p::call(&__k(48), Args::from([hi.clone()]))?)?]),
        )?;
    }
    if p::truthy(&lo)? {
        p::call_method(&result, S::append, Args::from([p::modulo(&__k(50), &lo)?]))?;
    }
    isdir = p::call_method(&self_, S::is_dir, Args::default())?;
    if (!p::truthy(&isdir)? || p::truthy(&p::attr(&self_, S::file_size)?)?) {
        p::call_method(&result, S::append, Args::from([p::modulo(&__k(51), &p::attr(&self_, S::file_size)?)?]))?;
    }
    if ((!p::truthy(&isdir)? || p::truthy(&p::attr(&self_, S::compress_size)?)?)
        && (p::ne(&p::attr(&self_, S::compress_type)?, &__g(12)?)?
            || p::ne(&p::attr(&self_, S::file_size)?, &p::attr(&self_, S::compress_size)?)?))
    {
        p::call_method(&result, S::append, Args::from([p::modulo(&__k(52), &p::attr(&self_, S::compress_size)?)?]))?;
    }
    p::call_method(&result, S::append, Args::from([__k(53)]))?;
    return Ok(p::strs::join("", &result)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo___repr___73__v(a: &mut [Val]) -> R {
    ZipInfo___repr___73(std::mem::take(&mut a[0]))
}
static ZipInfo___repr___73__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "ZipInfo.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipInfo_FileHeader_74(mut self_: Val, mut zip64: Val) -> R {
    let mut dt = Val::Unbound;
    let mut dosdate = Val::Unbound;
    let mut dostime = Val::Unbound;
    let mut CRC = Val::Unbound;
    let mut compress_size = Val::Unbound;
    let mut file_size = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut min_version = Val::Unbound;
    let mut fmt = Val::Unbound;
    let mut filename = Val::Unbound;
    let mut flag_bits = Val::Unbound;
    let mut header = Val::Unbound;
    dt = p::attr(&self_, S::date_time)?;
    dosdate = p::bitor(
        &p::bitor(&p::shl(&p::sub(&p::at(&dt, 0i64)?, 1980i64)?, 9i64)?, &p::shl(&p::at(&dt, 1i64)?, 5i64)?)?,
        &p::at(&dt, 2i64)?,
    )?;
    dostime = p::bitor(
        &p::bitor(&p::shl(&p::at(&dt, 3i64)?, 11i64)?, &p::shl(&p::at(&dt, 4i64)?, 5i64)?)?,
        &p::floordiv(&p::at(&dt, 5i64)?, 2i64)?,
    )?;
    if p::truthy(&p::bitand(&p::attr(&self_, S::flag_bits)?, &__g(58)?)?)? {
        let t75_ = Val::Int(0i64);
        CRC = t75_.clone();
        compress_size = t75_.clone();
        file_size = t75_;
    } else {
        CRC = p::attr(&self_, S::CRC)?;
        compress_size = p::attr(&self_, S::compress_size)?;
        file_size = p::attr(&self_, S::file_size)?;
    }
    extra = p::attr(&self_, S::extra)?;
    min_version = Val::Int(0i64);
    if zip64.is_none() {
        zip64 = {
            let t76_ = p::gt_v(&file_size, &__g(9)?)?;
            if !p::truthy(&t76_)? { p::gt_v(&compress_size, &__g(9)?)? } else { t76_ }
        };
    }
    if p::truthy(&zip64)? {
        fmt = __k(54);
        extra = p::add(
            &extra,
            &p::structs::pack(Args::from([
                fmt.clone(),
                Val::Int(1i64),
                p::sub(&p::structs::calcsize(Args::from([fmt.clone()]))?, 4i64)?,
                file_size.clone(),
                compress_size.clone(),
            ]))?,
        )?;
        file_size = Val::Int(4294967295i64);
        compress_size = Val::Int(4294967295i64);
        min_version = __g(17)?;
    }
    if p::eq(&p::attr(&self_, S::compress_type)?, &__g(14)?)? {
        min_version = p::builtins::max2(__g(18)?, min_version.clone())?;
    } else {
        if p::eq(&p::attr(&self_, S::compress_type)?, &__g(15)?)? {
            min_version = p::builtins::max2(__g(19)?, min_version.clone())?;
        }
    }
    let t77_ = p::builtins::max2(min_version.clone(), p::attr(&self_, S::extract_version)?)?;
    p::set_attr(&self_, S::extract_version, t77_)?;
    let t78_ = p::builtins::max2(min_version.clone(), p::attr(&self_, S::create_version)?)?;
    p::set_attr(&self_, S::create_version, t78_)?;
    let t79_ = p::call_method(&self_, S::_encodeFilenameFlags, Args::default())?;
    let [t80_, t81_] = p::unpack::<2>(&t79_)?;
    filename = t80_;
    flag_bits = t81_;
    header = p::structs::pack(Args::from([
        __g(62)?,
        __g(63)?,
        p::attr(&self_, S::extract_version)?,
        p::attr(&self_, S::reserved)?,
        flag_bits.clone(),
        p::attr(&self_, S::compress_type)?,
        dostime.clone(),
        dosdate.clone(),
        CRC.clone(),
        compress_size.clone(),
        file_size.clone(),
        Val::Int(p::len(&filename)?),
        Val::Int(p::len(&extra)?),
    ]))?;
    return Ok(p::add(&p::add(&header, &filename)?, &extra)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo_FileHeader_74__v(a: &mut [Val]) -> R {
    ZipInfo_FileHeader_74(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipInfo_FileHeader_74__D: p::FnDef = p::FnDef {
    name: "FileHeader",
    qualname: "ZipInfo.FileHeader",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::zip64, p::Kind::Normal)],
};
pub fn ZipInfo__encodeFilenameFlags_82(mut self_: Val) -> R {
    let r84_: R<()> = 'try83_: {
        return Ok(Val::tuple([
            p::t!('try83_, p::call_method(&p::t!('try83_, p::attr(&self_, S::filename)), S::encode, Args::from([__k(55)]))),
            p::t!('try83_, p::attr(&self_, S::flag_bits)),
        ]));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r84_ {
        Ok(()) => {}
        Err(e85_) => {
            if e85_.is(T::UnicodeEncodeError) {
                return Ok(Val::tuple([
                    p::call_method(&p::attr(&self_, S::filename)?, S::encode, Args::from([__k(56)]))?,
                    p::bitor(&p::attr(&self_, S::flag_bits)?, &__g(61)?)?,
                ]));
            } else {
                return Err(e85_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo__encodeFilenameFlags_82__v(a: &mut [Val]) -> R {
    ZipInfo__encodeFilenameFlags_82(std::mem::take(&mut a[0]))
}
static ZipInfo__encodeFilenameFlags_82__D: p::FnDef = p::FnDef {
    name: "_encodeFilenameFlags",
    qualname: "ZipInfo._encodeFilenameFlags",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipInfo__decodeExtra_86(mut self_: Val, mut filename_crc: Val) -> R {
    let mut extra = Val::Unbound;
    let mut unpack = Val::Unbound;
    let mut tp = Val::Unbound;
    let mut ln = Val::Unbound;
    let mut data = Val::Unbound;
    let mut field = Val::Unbound;
    let mut up_version = Val::Unbound;
    let mut up_name_crc = Val::Unbound;
    let mut up_unicode_name = Val::Unbound;
    let mut e = Val::Unbound;
    extra = p::attr(&self_, S::extra)?;
    unpack = __k(57);
    'l87_: while p::ge(p::len(&extra)?, 4i64)? {
        let t88_ = p::call(&unpack, Args::from([__k(27), p::slice(&extra, &Val::None, &Val::Int(4i64), &Val::None)?]))?;
        let [t89_, t90_] = p::unpack::<2>(&t88_)?;
        tp = t89_;
        ln = t90_;
        if p::gt(&p::add(&ln, 4i64)?, p::len(&extra)?)? {
            {
                let e = p::raised(p::call(
                    &__g(5)?,
                    Args::from([p::modulo(&__k(58), &Val::tuple([tp.clone(), ln.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if p::eq(&tp, 1i64)? {
            data = p::slice(&extra, &Val::Int(4i64), &p::add(&ln, 4i64)?, &Val::None)?;
            let r92_: R<()> = 'try91_: {
                if p::t!('try91_, p::contains(&Val::tuple([__k(59), Val::Int(4294967295i64)]), &p::t!('try91_, p::attr(&self_, S::file_size))))
                {
                    field = __k(60);
                    let t94_ = p::t!('try91_, p::call(&unpack, Args::from([__k(61), p::t!('try91_, p::slice(&data, &Val::None, &Val::Int(8i64), &Val::None))])));
                    let [t95_] = p::t!('try91_, p::unpack::<1>(&t94_));
                    p::t!('try91_, p::set_attr(&self_, S::file_size, t95_));
                    data = p::t!('try91_, p::slice(&data, &Val::Int(8i64), &Val::None, &Val::None));
                }
                if p::t!('try91_, p::eq(&p::t!('try91_, p::attr(&self_, S::compress_size)), 4294967295i64)) {
                    field = __k(62);
                    let t96_ = p::t!('try91_, p::call(&unpack, Args::from([__k(61), p::t!('try91_, p::slice(&data, &Val::None, &Val::Int(8i64), &Val::None))])));
                    let [t97_] = p::t!('try91_, p::unpack::<1>(&t96_));
                    p::t!('try91_, p::set_attr(&self_, S::compress_size, t97_));
                    data = p::t!('try91_, p::slice(&data, &Val::Int(8i64), &Val::None, &Val::None));
                }
                if p::t!('try91_, p::eq(&p::t!('try91_, p::attr(&self_, S::header_offset)), 4294967295i64)) {
                    field = __k(63);
                    let t98_ = p::t!('try91_, p::call(&unpack, Args::from([__k(61), p::t!('try91_, p::slice(&data, &Val::None, &Val::Int(8i64), &Val::None))])));
                    let [t99_] = p::t!('try91_, p::unpack::<1>(&t98_));
                    p::t!('try91_, p::set_attr(&self_, S::header_offset, t99_));
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r92_ {
                Ok(()) => {}
                Err(e93_) => {
                    if e93_.matches(&__k(64))? {
                        {
                            let e = p::raised_from(
                                p::call(
                                    &__g(5)?,
                                    Args::from([{
                                        let mut s100_ = String::new();
                                        s100_.push_str("Corrupt zip64 extra field. ");
                                        p::piece(&mut s100_, &(*p::bound(&field, "field")?), ' ', "")?;
                                        s100_.push_str(" not found.");
                                        Val::str(s100_)
                                    }]),
                                )?,
                                Val::None,
                            )
                            .during(&e93_);
                            return Err(e);
                        }
                    } else {
                        return Err(e93_);
                    }
                }
            }
        } else {
            if p::eq(&tp, 28789i64)? {
                data = p::slice(&extra, &Val::Int(4i64), &p::add(&ln, 4i64)?, &Val::None)?;
                let r102_: R<()> = 'try101_: {
                    let t104_ = p::t!('try101_, p::call(&unpack, Args::from([__k(65), p::t!('try101_, p::slice(&data, &Val::None, &Val::Int(5i64), &Val::None))])));
                    let [t105_, t106_] = p::t!('try101_, p::unpack::<2>(&t104_));
                    up_version = t105_;
                    up_name_crc = t106_;
                    if (p::t!('try101_, p::eq(&up_version, 1i64))
                        && p::t!('try101_, p::eq(&up_name_crc, &filename_crc)))
                    {
                        up_unicode_name = p::t!('try101_, p::call_method(&p::t!('try101_, p::slice(&data, &Val::Int(5i64), &Val::None, &Val::None)), S::decode, Args::from([__k(56)])));
                        if p::t!('try101_, p::truthy(&up_unicode_name)) {
                            let t107_ = p::t!('try101_, _sanitize_filename(up_unicode_name.clone()));
                            p::t!('try101_, p::set_attr(&self_, S::filename, t107_));
                        } else {
                            p::t!('try101_, p::weak::warnings::warn(Args::from([__k(66)]).with(S::stacklevel, Val::Int(2i64))));
                        }
                    }
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r102_ {
                    Ok(()) => {}
                    Err(e103_) => {
                        if e103_.matches(&__k(64))? {
                            e = e103_.val();
                            {
                                let e =
                                    p::raised_from(p::call(&__g(5)?, Args::from([__k(67)]))?, e.clone()).during(&e103_);
                                return Err(e);
                            }
                        } else if e103_.is(T::UnicodeDecodeError) {
                            e = e103_.val();
                            {
                                let e =
                                    p::raised_from(p::call(&__g(5)?, Args::from([__k(68)]))?, e.clone()).during(&e103_);
                                return Err(e);
                            }
                        } else {
                            return Err(e103_);
                        }
                    }
                }
            }
        }
        extra = p::slice(&extra, &p::add(&ln, 4i64)?, &Val::None, &Val::None)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo__decodeExtra_86__v(a: &mut [Val]) -> R {
    ZipInfo__decodeExtra_86(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipInfo__decodeExtra_86__D: p::FnDef = p::FnDef {
    name: "_decodeExtra",
    qualname: "ZipInfo._decodeExtra",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::filename_crc, p::Kind::Normal)],
};
pub fn ZipInfo_from_file_108(mut cls: Val, mut filename: Val, mut arcname: Val, mut strict_timestamps: Val) -> R {
    let mut st = Val::Unbound;
    let mut isdir = Val::Unbound;
    let mut mtime = Val::Unbound;
    let mut date_time = Val::Unbound;
    let mut zinfo = Val::Unbound;
    if p::isinstance(&filename, &__k(69))? {
        filename = p::os::fspath(Args::from([filename.clone()]))?;
    }
    st = p::os::stat(Args::from([filename.clone()]))?;
    isdir = p::os::stat_::S_ISDIR(Args::from([p::attr(&st, S::st_mode)?]))?;
    mtime = p::time::localtime(Args::from([p::attr(&st, S::st_mtime)?]))?;
    date_time = p::slice(&mtime, &Val::Int(0i64), &Val::Int(6i64), &Val::None)?;
    if (!p::truthy(&strict_timestamps)? && p::lt(&p::at(&date_time, 0i64)?, 1980i64)?) {
        date_time = __k(45);
    } else {
        if (!p::truthy(&strict_timestamps)? && p::gt(&p::at(&date_time, 0i64)?, 2107i64)?) {
            date_time = __k(70);
        }
    }
    if arcname.is_none() {
        arcname = filename.clone();
    }
    arcname = p::call_method(
        &__k(71),
        S::normpath,
        Args::from([p::at(&p::call_method(&__k(71), S::splitdrive, Args::from([arcname.clone()]))?, 1i64)?]),
    )?;
    'l109_: while p::contains(&Val::tuple([__k(37), __k(39)]), &p::at(&arcname, 0i64)?)? {
        arcname = p::slice(&arcname, &Val::Int(1i64), &Val::None, &Val::None)?;
    }
    if p::truthy(&isdir)? {
        p::augment(p::Op::Add, __k(38), &mut arcname)?;
    }
    zinfo = p::call(&cls, Args::from([arcname.clone(), date_time.clone()]))?;
    let t110_ = p::shl(&p::bitand(&p::attr(&st, S::st_mode)?, 65535i64)?, 16i64)?;
    p::set_attr(&zinfo, S::external_attr, t110_)?;
    if p::truthy(&isdir)? {
        let t111_ = Val::Int(0i64);
        p::set_attr(&zinfo, S::file_size, t111_)?;
        let t112_ = zinfo.clone();
        let t113_ = p::attr(&t112_, S::external_attr)?;
        let t113_ = p::inplace(p::Op::Or, &t113_, 16i64)?;
        p::set_attr(&t112_, S::external_attr, t113_)?;
    } else {
        let t114_ = p::attr(&st, S::st_size)?;
        p::set_attr(&zinfo, S::file_size, t114_)?;
    }
    return Ok(zinfo.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo_from_file_108__v(a: &mut [Val]) -> R {
    ZipInfo_from_file_108(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ZipInfo_from_file_108__D: p::FnDef = p::FnDef {
    name: "from_file",
    qualname: "ZipInfo.from_file",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::arcname, p::Kind::Normal),
        (S::strict_timestamps, p::Kind::KeywordOnly),
    ],
};
pub fn ZipInfo_is_dir_115(mut self_: Val) -> R {
    if p::truthy(&p::call_method(&p::attr(&self_, S::filename)?, S::endswith, Args::from([__k(38)]))?)? {
        return Ok(Val::Bool(true));
    }
    if p::truthy(&p::attr(&__k(71), S::altsep)?)? {
        return Ok(p::call_method(
            &p::attr(&self_, S::filename)?,
            S::endswith,
            Args::from([Val::tuple([p::attr(&__k(71), S::sep)?, p::attr(&__k(71), S::altsep)?])]),
        )?);
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipInfo_is_dir_115__v(a: &mut [Val]) -> R {
    ZipInfo_is_dir_115(std::mem::take(&mut a[0]))
}
static ZipInfo_is_dir_115__D: p::FnDef =
    p::FnDef { name: "is_dir", qualname: "ZipInfo.is_dir", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _gen_crc(mut crc: Val) -> R {
    let mut j = Val::Unbound;
    let mut it116_ = p::range_iter(&[Val::Int(8i64)])?;
    'l118_: while let Some(t117_) = it116_.next()? {
        j = t117_;
        if p::truthy(&p::bitand(&crc, 1i64)?)? {
            crc = p::bitxor(&p::shr(&crc, 1i64)?, 3988292384i64)?;
        } else {
            p::augment(p::Op::Shr, Val::Int(1i64), &mut crc)?;
        }
    }
    return Ok(crc.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _gen_crc__v(a: &mut [Val]) -> R {
    _gen_crc(std::mem::take(&mut a[0]))
}
static _gen_crc__D: p::FnDef =
    p::FnDef { name: "_gen_crc", qualname: "_gen_crc", module: __NAME, params: &[(S::crc, p::Kind::Normal)] };
pub fn _gen_crc__f() -> Val {
    p::cached(&__G, 112, || p::Func::plain(&_gen_crc__D, _gen_crc__v, vec![]))
}
static _ZipDecrypter_crc32_119__D: p::FnDef = p::FnDef {
    name: "crc32",
    qualname: "_ZipDecrypter.<locals>.crc32",
    module: __NAME,
    params: &[(S::ch, p::Kind::Normal), (S::crc, p::Kind::Normal)],
};
static _ZipDecrypter_update_keys_120__D: p::FnDef = p::FnDef {
    name: "update_keys",
    qualname: "_ZipDecrypter.<locals>.update_keys",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal)],
};
static _ZipDecrypter_decrypter_124__D: p::FnDef = p::FnDef {
    name: "decrypter",
    qualname: "_ZipDecrypter.<locals>.decrypter",
    module: __NAME,
    params: &[(S::data, p::Kind::Normal)],
};
pub fn _ZipDecrypter(mut pwd: Val) -> R {
    let key0 = p::Cell::empty();
    let key1 = p::Cell::empty();
    let key2 = p::Cell::empty();
    let mut crctable = Val::Unbound;
    let mut crc32 = Val::Unbound;
    let mut update_keys = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut decrypter = Val::Unbound;
    key0.set(Val::Int(305419896i64));
    key1.set(Val::Int(591751049i64));
    key2.set(Val::Int(878082192i64));
    if __g(96)?.is_none() {
        __set(
            96,
            Val::list(p::to_vec(&p::call(
                &__k(73),
                Args::from([_gen_crc__f(), p::construct(T::Range, Args::from([Val::Int(256i64)]))?]),
            )?)?),
        );
    }
    crctable = __g(96)?;
    crc32 = {
        let crctable = crctable.clone();
        p::Func::closure(
            &_ZipDecrypter_crc32_119__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut crctable = crctable.clone();
                let mut ch = std::mem::take(&mut a__[0]);
                let mut crc = std::mem::take(&mut a__[1]);
                return Ok(p::bitxor(
                    &p::shr(&crc, 8i64)?,
                    &p::getitem(&crctable, &p::bitand(&p::bitxor(&crc, &ch)?, 255i64)?)?,
                )?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    update_keys = {
        let crc32 = crc32.clone();
        let key0 = key0.clone();
        let key1 = key1.clone();
        let key2 = key2.clone();
        p::Func::closure(
            &_ZipDecrypter_update_keys_120__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut crc32 = crc32.clone();
                let mut key0 = key0.clone();
                let mut key1 = key1.clone();
                let mut key2 = key2.clone();
                let mut c = std::mem::take(&mut a__[0]);
                key0.set(p::call(&crc32, Args::from([c.clone(), key0.get("key0")?]))?);
                key1.set(p::bitand(
                    &p::add(&key1.get("key1")?, &p::bitand(&key0.get("key0")?, 255i64)?)?,
                    4294967295i64,
                )?);
                key1.set(p::bitand(&p::add(&p::mul(&key1.get("key1")?, 134775813i64)?, 1i64)?, 4294967295i64)?);
                key2.set(p::call(&crc32, Args::from([p::shr(&key1.get("key1")?, 24i64)?, key2.get("key2")?]))?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let mut it121_ = p::iter(&pwd)?;
    'l123_: while let Some(t122_) = it121_.next()? {
        p_ = t122_;
        p::call(&update_keys, Args::from([p_.clone()]))?;
    }
    decrypter = {
        let key2 = key2.clone();
        let update_keys = update_keys.clone();
        p::Func::closure(
            &_ZipDecrypter_decrypter_124__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut key2 = key2.clone();
                let mut update_keys = update_keys.clone();
                let mut data = std::mem::take(&mut a__[0]);
                let mut result = Val::Unbound;
                let mut append = Val::Unbound;
                let mut c = Val::Unbound;
                let mut k = Val::Unbound;
                result = p::construct(T::ByteArray, Args::default())?;
                append = p::attr(&result, S::append)?;
                let mut it125_ = p::iter(&data)?;
                'l127_: while let Some(t126_) = it125_.next()? {
                    c = t126_;
                    k = p::bitor(&key2.get("key2")?, 2i64)?;
                    p::augment(
                        p::Op::Xor,
                        p::bitand(&p::shr(&p::mul(&k, &p::bitxor(&k, 1i64)?)?, 8i64)?, 255i64)?,
                        &mut c,
                    )?;
                    p::call(&update_keys, Args::from([c.clone()]))?;
                    p::call(&append, Args::from([c.clone()]))?;
                }
                return Ok(p::construct(T::Bytes, Args::from([result.clone()]))?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(decrypter.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ZipDecrypter__v(a: &mut [Val]) -> R {
    _ZipDecrypter(std::mem::take(&mut a[0]))
}
static _ZipDecrypter__D: p::FnDef =
    p::FnDef { name: "_ZipDecrypter", qualname: "_ZipDecrypter", module: __NAME, params: &[(S::pwd, p::Kind::Normal)] };
pub fn _ZipDecrypter__f() -> Val {
    p::cached(&__G, 113, || p::Func::plain(&_ZipDecrypter__D, _ZipDecrypter__v, vec![]))
}
pub fn LZMACompressor___init___128(mut self_: Val) -> R {
    let t129_ = Val::None;
    p::set_attr(&self_, S::_comp, t129_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMACompressor___init___128__v(a: &mut [Val]) -> R {
    LZMACompressor___init___128(std::mem::take(&mut a[0]))
}
static LZMACompressor___init___128__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "LZMACompressor.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn LZMACompressor__init_130(mut self_: Val) -> R {
    let mut props = Val::Unbound;
    props = p::call_method(
        &__g(3)?,
        S::_encode_filter_properties,
        Args::from([{
            let mut d131_ = p::Dict::with_capacity(1);
            d131_.insert(__k(74), p::attr(&__g(3)?, S::FILTER_LZMA1)?)?;
            Val::dict(d131_)
        }]),
    )?;
    let t132_ = p::call_method(
        &__g(3)?,
        S::LZMACompressor,
        Args::from([p::attr(&__g(3)?, S::FORMAT_RAW)?]).with(
            S::filters,
            Val::list(vec![p::call_method(
                &__g(3)?,
                S::_decode_filter_properties,
                Args::from([p::attr(&__g(3)?, S::FILTER_LZMA1)?, props.clone()]),
            )?]),
        ),
    )?;
    p::set_attr(&self_, S::_comp, t132_)?;
    return Ok(p::add(
        &p::structs::pack(Args::from([__k(75), Val::Int(9i64), Val::Int(4i64), Val::Int(p::len(&props)?)]))?,
        &props,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMACompressor__init_130__v(a: &mut [Val]) -> R {
    LZMACompressor__init_130(std::mem::take(&mut a[0]))
}
static LZMACompressor__init_130__D: p::FnDef = p::FnDef {
    name: "_init",
    qualname: "LZMACompressor._init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn LZMACompressor_compress_133(mut self_: Val, mut data: Val) -> R {
    if p::attr(&self_, S::_comp)?.is_none() {
        return Ok(p::add(
            &p::call_method(&self_, S::_init, Args::default())?,
            &p::call_method(&p::attr(&self_, S::_comp)?, S::compress, Args::from([data.clone()]))?,
        )?);
    }
    return Ok(p::call_method(&p::attr(&self_, S::_comp)?, S::compress, Args::from([data.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMACompressor_compress_133__v(a: &mut [Val]) -> R {
    LZMACompressor_compress_133(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static LZMACompressor_compress_133__D: p::FnDef = p::FnDef {
    name: "compress",
    qualname: "LZMACompressor.compress",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn LZMACompressor_flush_134(mut self_: Val) -> R {
    if p::attr(&self_, S::_comp)?.is_none() {
        return Ok(p::add(
            &p::call_method(&self_, S::_init, Args::default())?,
            &p::call_method(&p::attr(&self_, S::_comp)?, S::flush, Args::default())?,
        )?);
    }
    return Ok(p::call_method(&p::attr(&self_, S::_comp)?, S::flush, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMACompressor_flush_134__v(a: &mut [Val]) -> R {
    LZMACompressor_flush_134(std::mem::take(&mut a[0]))
}
static LZMACompressor_flush_134__D: p::FnDef = p::FnDef {
    name: "flush",
    qualname: "LZMACompressor.flush",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn LZMADecompressor___init___135(mut self_: Val) -> R {
    let t136_ = Val::None;
    p::set_attr(&self_, S::_decomp, t136_)?;
    let t137_ = __k(28);
    p::set_attr(&self_, S::_unconsumed, t137_)?;
    let t138_ = Val::Bool(false);
    p::set_attr(&self_, S::eof, t138_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMADecompressor___init___135__v(a: &mut [Val]) -> R {
    LZMADecompressor___init___135(std::mem::take(&mut a[0]))
}
static LZMADecompressor___init___135__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "LZMADecompressor.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn LZMADecompressor_needs_input_139(mut self_: Val) -> R {
    if p::attr(&self_, S::_decomp)?.is_none() {
        return Ok(Val::Bool(true));
    }
    return Ok(p::attr(&p::attr(&self_, S::_decomp)?, S::needs_input)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMADecompressor_needs_input_139__v(a: &mut [Val]) -> R {
    LZMADecompressor_needs_input_139(std::mem::take(&mut a[0]))
}
static LZMADecompressor_needs_input_139__D: p::FnDef = p::FnDef {
    name: "needs_input",
    qualname: "LZMADecompressor.needs_input",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn LZMADecompressor_decompress_140(mut self_: Val, mut data: Val, mut max_length: Val) -> R {
    let mut psize = Val::Unbound;
    let mut result = Val::Unbound;
    if p::attr(&self_, S::_decomp)?.is_none() {
        let t141_ = self_.clone();
        let t142_ = p::attr(&t141_, S::_unconsumed)?;
        let t142_ = p::inplace(p::Op::Add, &t142_, &data)?;
        p::set_attr(&t141_, S::_unconsumed, t142_)?;
        if p::le(p::len(&p::attr(&self_, S::_unconsumed)?)?, 4i64)? {
            return Ok(__k(28));
        }
        let t143_ = p::structs::unpack(Args::from([
            __k(77),
            p::slice(&p::attr(&self_, S::_unconsumed)?, &Val::Int(2i64), &Val::Int(4i64), &Val::None)?,
        ]))?;
        let [t144_] = p::unpack::<1>(&t143_)?;
        psize = t144_;
        if p::le(p::len(&p::attr(&self_, S::_unconsumed)?)?, &p::add(4i64, &psize)?)? {
            return Ok(__k(28));
        }
        let t145_ = p::call_method(
            &__g(3)?,
            S::LZMADecompressor,
            Args::from([p::attr(&__g(3)?, S::FORMAT_RAW)?]).with(
                S::filters,
                Val::list(vec![p::call_method(
                    &__g(3)?,
                    S::_decode_filter_properties,
                    Args::from([
                        p::attr(&__g(3)?, S::FILTER_LZMA1)?,
                        p::slice(
                            &p::attr(&self_, S::_unconsumed)?,
                            &Val::Int(4i64),
                            &p::add(4i64, &psize)?,
                            &Val::None,
                        )?,
                    ]),
                )?]),
            ),
        )?;
        p::set_attr(&self_, S::_decomp, t145_)?;
        data = p::slice(&p::attr(&self_, S::_unconsumed)?, &p::add(4i64, &psize)?, &Val::None, &Val::None)?;
        p::del_attr(&self_, S::_unconsumed)?;
    }
    result =
        p::call_method(&p::attr(&self_, S::_decomp)?, S::decompress, Args::from([data.clone(), max_length.clone()]))?;
    let t146_ = p::attr(&p::attr(&self_, S::_decomp)?, S::eof)?;
    p::set_attr(&self_, S::eof, t146_)?;
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LZMADecompressor_decompress_140__v(a: &mut [Val]) -> R {
    LZMADecompressor_decompress_140(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static LZMADecompressor_decompress_140__D: p::FnDef = p::FnDef {
    name: "decompress",
    qualname: "LZMADecompressor.decompress",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal), (S::max_length, p::Kind::Normal)],
};
pub fn _check_compression(mut compression: Val) -> R {
    if p::eq(&compression, &__g(12)?)? {
    } else {
        if p::eq(&compression, &__g(13)?)? {
            if !p::truthy(&__g(0)?)? {
                {
                    let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(91)]))?);
                    return Err(e);
                }
            }
        } else {
            if p::eq(&compression, &__g(14)?)? {
                if !p::truthy(&__g(2)?)? {
                    {
                        let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(92)]))?);
                        return Err(e);
                    }
                }
            } else {
                if p::eq(&compression, &__g(15)?)? {
                    if !p::truthy(&__g(3)?)? {
                        {
                            let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(93)]))?);
                            return Err(e);
                        }
                    }
                } else {
                    {
                        let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(94)]))?);
                        return Err(e);
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_compression__v(a: &mut [Val]) -> R {
    _check_compression(std::mem::take(&mut a[0]))
}
static _check_compression__D: p::FnDef = p::FnDef {
    name: "_check_compression",
    qualname: "_check_compression",
    module: __NAME,
    params: &[(S::compression, p::Kind::Normal)],
};
pub fn _check_compression__f() -> Val {
    p::cached(&__G, 114, || p::Func::plain(&_check_compression__D, _check_compression__v, vec![]))
}
pub fn _get_compressor(mut compress_type: Val, mut compresslevel: Val) -> R {
    if p::eq(&compress_type, &__g(13)?)? {
        if !compresslevel.is_none() {
            return Ok(p::call_method(
                &__g(0)?,
                S::compressobj,
                Args::from([compresslevel.clone(), p::attr(&__g(0)?, S::DEFLATED)?, Val::Int((-15i64))]),
            )?);
        }
        return Ok(p::call_method(
            &__g(0)?,
            S::compressobj,
            Args::from([
                p::attr(&__g(0)?, S::Z_DEFAULT_COMPRESSION)?,
                p::attr(&__g(0)?, S::DEFLATED)?,
                Val::Int((-15i64)),
            ]),
        )?);
    } else {
        if p::eq(&compress_type, &__g(14)?)? {
            if !compresslevel.is_none() {
                return Ok(p::call_method(&__g(2)?, S::BZ2Compressor, Args::from([compresslevel.clone()]))?);
            }
            return Ok(p::call_method(&__g(2)?, S::BZ2Compressor, Args::default())?);
        } else {
            if p::eq(&compress_type, &__g(15)?)? {
                return Ok(p::call(&__g(97)?, Args::default())?);
            } else {
                return Ok(Val::None);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_compressor__v(a: &mut [Val]) -> R {
    _get_compressor(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _get_compressor__D: p::FnDef = p::FnDef {
    name: "_get_compressor",
    qualname: "_get_compressor",
    module: __NAME,
    params: &[(S::compress_type, p::Kind::Normal), (S::compresslevel, p::Kind::Normal)],
};
pub fn _get_compressor__f() -> Val {
    p::cached(&__G, 115, || p::Func::plain(&_get_compressor__D, _get_compressor__v, vec![Val::Unbound, Val::None]))
}
pub fn _get_decompressor(mut compress_type: Val) -> R {
    let mut descr = Val::Unbound;
    _check_compression(compress_type.clone())?;
    if p::eq(&compress_type, &__g(12)?)? {
        return Ok(Val::None);
    } else {
        if p::eq(&compress_type, &__g(13)?)? {
            return Ok(p::call_method(&__g(0)?, S::decompressobj, Args::from([Val::Int((-15i64))]))?);
        } else {
            if p::eq(&compress_type, &__g(14)?)? {
                return Ok(p::call_method(&__g(2)?, S::BZ2Decompressor, Args::default())?);
            } else {
                if p::eq(&compress_type, &__g(15)?)? {
                    return Ok(p::call(&__g(98)?, Args::default())?);
                } else {
                    descr = p::call_method(&__g(99)?, S::get, Args::from([compress_type.clone()]))?;
                    if p::truthy(&descr)? {
                        {
                            let e = p::raised(p::construct(
                                T::NotImplementedError,
                                Args::from([p::modulo(&__k(95), &Val::tuple([compress_type.clone(), descr.clone()]))?]),
                            )?);
                            return Err(e);
                        }
                    } else {
                        {
                            let e = p::raised(p::construct(
                                T::NotImplementedError,
                                Args::from([p::modulo(&__k(96), &Val::tuple([compress_type.clone()]))?]),
                            )?);
                            return Err(e);
                        }
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_decompressor__v(a: &mut [Val]) -> R {
    _get_decompressor(std::mem::take(&mut a[0]))
}
static _get_decompressor__D: p::FnDef = p::FnDef {
    name: "_get_decompressor",
    qualname: "_get_decompressor",
    module: __NAME,
    params: &[(S::compress_type, p::Kind::Normal)],
};
pub fn _get_decompressor__f() -> Val {
    p::cached(&__G, 116, || p::Func::plain(&_get_decompressor__D, _get_decompressor__v, vec![]))
}
pub fn _SharedFile___init___148(
    mut self_: Val,
    mut file: Val,
    mut pos: Val,
    mut close: Val,
    mut lock: Val,
    mut writing: Val,
) -> R {
    let t149_ = file.clone();
    p::set_attr(&self_, S::_file, t149_)?;
    let t150_ = pos.clone();
    p::set_attr(&self_, S::_pos, t150_)?;
    let t151_ = close.clone();
    p::set_attr(&self_, S::_close, t151_)?;
    let t152_ = lock.clone();
    p::set_attr(&self_, S::_lock, t152_)?;
    let t153_ = writing.clone();
    p::set_attr(&self_, S::_writing, t153_)?;
    let t154_ = p::attr(&file, S::seekable)?;
    p::set_attr(&self_, S::seekable, t154_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _SharedFile___init___148__v(a: &mut [Val]) -> R {
    _SharedFile___init___148(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static _SharedFile___init___148__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_SharedFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file, p::Kind::Normal),
        (S::pos, p::Kind::Normal),
        (S::close, p::Kind::Normal),
        (S::lock, p::Kind::Normal),
        (S::writing, p::Kind::Normal),
    ],
};
pub fn _SharedFile_tell_155(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_pos)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _SharedFile_tell_155__v(a: &mut [Val]) -> R {
    _SharedFile_tell_155(std::mem::take(&mut a[0]))
}
static _SharedFile_tell_155__D: p::FnDef =
    p::FnDef { name: "tell", qualname: "_SharedFile.tell", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _SharedFile_seek_156(mut self_: Val, mut offset: Val, mut whence: Val) -> R {
    let cm157_ = p::attr(&self_, S::_lock)?;
    p::enter(&cm157_)?;
    let f159_ = 'fin158_: {
        if p::f!('fin158_, p::truthy(&p::f!('fin158_, p::call_method(&self_, S::_writing, Args::default())))) {
            {
                let e = p::raised(p::f!('fin158_, p::construct(T::ValueError, Args::from([__k(97)]))));
                break 'fin158_ p::Flow::Raise(e);
            }
        }
        if p::f!('fin158_, p::eq(&whence, &__k(98))) {
            p::f!('fin158_, p::call_method(&p::f!('fin158_, p::attr(&self_, S::_file)), S::seek, Args::from([p::f!('fin158_, p::add(&p::f!('fin158_, p::attr(&self_, S::_pos)), &offset))])));
        } else {
            p::f!('fin158_, p::call_method(&p::f!('fin158_, p::attr(&self_, S::_file)), S::seek, Args::from([offset.clone(), whence.clone()])));
        }
        let t160_ =
            p::f!('fin158_, p::call_method(&p::f!('fin158_, p::attr(&self_, S::_file)), S::tell, Args::default()));
        p::f!('fin158_, p::set_attr(&self_, S::_pos, t160_));
        break 'fin158_ p::Flow::Return(p::f!('fin158_, p::attr(&self_, S::_pos)));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm157_, f159_)? {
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
fn _SharedFile_seek_156__v(a: &mut [Val]) -> R {
    _SharedFile_seek_156(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _SharedFile_seek_156__D: p::FnDef = p::FnDef {
    name: "seek",
    qualname: "_SharedFile.seek",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::offset, p::Kind::Normal), (S::whence, p::Kind::Normal)],
};
pub fn _SharedFile_read_161(mut self_: Val, mut n: Val) -> R {
    let mut data = Val::Unbound;
    let cm162_ = p::attr(&self_, S::_lock)?;
    p::enter(&cm162_)?;
    let f164_ = 'fin163_: {
        if p::f!('fin163_, p::truthy(&p::f!('fin163_, p::call_method(&self_, S::_writing, Args::default())))) {
            {
                let e = p::raised(p::f!('fin163_, p::construct(T::ValueError, Args::from([__k(99)]))));
                break 'fin163_ p::Flow::Raise(e);
            }
        }
        p::f!('fin163_, p::call_method(&p::f!('fin163_, p::attr(&self_, S::_file)), S::seek, Args::from([p::f!('fin163_, p::attr(&self_, S::_pos))])));
        data = p::f!('fin163_, p::call_method(&p::f!('fin163_, p::attr(&self_, S::_file)), S::read, Args::from([n.clone()])));
        let t165_ =
            p::f!('fin163_, p::call_method(&p::f!('fin163_, p::attr(&self_, S::_file)), S::tell, Args::default()));
        p::f!('fin163_, p::set_attr(&self_, S::_pos, t165_));
        break 'fin163_ p::Flow::Return(data.clone());
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm162_, f164_)? {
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
fn _SharedFile_read_161__v(a: &mut [Val]) -> R {
    _SharedFile_read_161(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _SharedFile_read_161__D: p::FnDef = p::FnDef {
    name: "read",
    qualname: "_SharedFile.read",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn _SharedFile_close_166(mut self_: Val) -> R {
    let mut fileobj = Val::Unbound;
    if !p::attr(&self_, S::_file)?.is_none() {
        fileobj = p::attr(&self_, S::_file)?;
        let t167_ = Val::None;
        p::set_attr(&self_, S::_file, t167_)?;
        p::call_method(&self_, S::_close, Args::from([fileobj.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _SharedFile_close_166__v(a: &mut [Val]) -> R {
    _SharedFile_close_166(std::mem::take(&mut a[0]))
}
static _SharedFile_close_166__D: p::FnDef =
    p::FnDef { name: "close", qualname: "_SharedFile.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _Tellable___init___168(mut self_: Val, mut fp: Val) -> R {
    let t169_ = fp.clone();
    p::set_attr(&self_, S::fp, t169_)?;
    let t170_ = Val::Int(0i64);
    p::set_attr(&self_, S::offset, t170_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Tellable___init___168__v(a: &mut [Val]) -> R {
    _Tellable___init___168(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Tellable___init___168__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_Tellable.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal)],
};
pub fn _Tellable_write_171(mut self_: Val, mut data: Val) -> R {
    let mut n = Val::Unbound;
    n = p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([data.clone()]))?;
    let t172_ = self_.clone();
    let t173_ = p::attr(&t172_, S::offset)?;
    let t173_ = p::inplace(p::Op::Add, &t173_, &n)?;
    p::set_attr(&t172_, S::offset, t173_)?;
    return Ok(n.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Tellable_write_171__v(a: &mut [Val]) -> R {
    _Tellable_write_171(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Tellable_write_171__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "_Tellable.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn _Tellable_tell_174(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::offset)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Tellable_tell_174__v(a: &mut [Val]) -> R {
    _Tellable_tell_174(std::mem::take(&mut a[0]))
}
static _Tellable_tell_174__D: p::FnDef =
    p::FnDef { name: "tell", qualname: "_Tellable.tell", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _Tellable_flush_175(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::fp)?, S::flush, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Tellable_flush_175__v(a: &mut [Val]) -> R {
    _Tellable_flush_175(std::mem::take(&mut a[0]))
}
static _Tellable_flush_175__D: p::FnDef =
    p::FnDef { name: "flush", qualname: "_Tellable.flush", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _Tellable_close_176(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::fp)?, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Tellable_close_176__v(a: &mut [Val]) -> R {
    _Tellable_close_176(std::mem::take(&mut a[0]))
}
static _Tellable_close_176__D: p::FnDef =
    p::FnDef { name: "close", qualname: "_Tellable.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipExtFile___init___177(
    mut self_: Val,
    mut fileobj: Val,
    mut mode: Val,
    mut zipinfo: Val,
    mut pwd: Val,
    mut close_fileobj: Val,
) -> R {
    let mut check_byte = Val::Unbound;
    let mut h = Val::Unbound;
    let t178_ = fileobj.clone();
    p::set_attr(&self_, S::_fileobj, t178_)?;
    let t179_ = pwd.clone();
    p::set_attr(&self_, S::_pwd, t179_)?;
    let t180_ = close_fileobj.clone();
    p::set_attr(&self_, S::_close_fileobj, t180_)?;
    let t181_ = p::attr(&zipinfo, S::compress_type)?;
    p::set_attr(&self_, S::_compress_type, t181_)?;
    let t182_ = p::attr(&zipinfo, S::compress_size)?;
    p::set_attr(&self_, S::_compress_left, t182_)?;
    let t183_ = p::attr(&zipinfo, S::file_size)?;
    p::set_attr(&self_, S::_left, t183_)?;
    let t184_ = _get_decompressor(p::attr(&self_, S::_compress_type)?)?;
    p::set_attr(&self_, S::_decompressor, t184_)?;
    let t185_ = Val::Bool(false);
    p::set_attr(&self_, S::_eof, t185_)?;
    let t186_ = __k(28);
    p::set_attr(&self_, S::_readbuffer, t186_)?;
    let t187_ = Val::Int(0i64);
    p::set_attr(&self_, S::_offset, t187_)?;
    let t188_ = Val::None;
    p::set_attr(&self_, S::newlines, t188_)?;
    let t189_ = mode.clone();
    p::set_attr(&self_, S::mode, t189_)?;
    let t190_ = p::attr(&zipinfo, S::filename)?;
    p::set_attr(&self_, S::name, t190_)?;
    if p::has_attr(&zipinfo, S::CRC)? {
        let t191_ = p::attr(&zipinfo, S::CRC)?;
        p::set_attr(&self_, S::_expected_crc, t191_)?;
        let t192_ = p::call(&__g(1)?, Args::from([__k(28)]))?;
        p::set_attr(&self_, S::_running_crc, t192_)?;
    } else {
        let t193_ = Val::None;
        p::set_attr(&self_, S::_expected_crc, t193_)?;
    }
    let t194_ = Val::Bool(false);
    p::set_attr(&self_, S::_seekable, t194_)?;
    let r196_: R<()> = 'try195_: {
        if p::t!('try195_, p::truthy(&p::t!('try195_, p::call_method(&fileobj, S::seekable, Args::default())))) {
            let t198_ = p::t!('try195_, p::call_method(&fileobj, S::tell, Args::default()));
            p::t!('try195_, p::set_attr(&self_, S::_orig_compress_start, t198_));
            let t199_ = p::t!('try195_, p::attr(&zipinfo, S::compress_size));
            p::t!('try195_, p::set_attr(&self_, S::_orig_compress_size, t199_));
            let t200_ = p::t!('try195_, p::attr(&zipinfo, S::file_size));
            p::t!('try195_, p::set_attr(&self_, S::_orig_file_size, t200_));
            let t201_ = p::t!('try195_, p::attr(&self_, S::_running_crc));
            p::t!('try195_, p::set_attr(&self_, S::_orig_start_crc, t201_));
            let t202_ = p::t!('try195_, p::attr(&self_, S::_expected_crc));
            p::t!('try195_, p::set_attr(&self_, S::_orig_crc, t202_));
            let t203_ = Val::Bool(true);
            p::t!('try195_, p::set_attr(&self_, S::_seekable, t203_));
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r196_ {
        Ok(()) => {}
        Err(e197_) => {
            if e197_.is(T::AttributeError) {
            } else {
                return Err(e197_);
            }
        }
    }
    let t204_ = Val::None;
    p::set_attr(&self_, S::_decrypter, t204_)?;
    if p::truthy(&pwd)? {
        if p::truthy(&p::bitand(&p::attr(&zipinfo, S::flag_bits)?, &__g(58)?)?)? {
            check_byte = p::bitand(&p::shr(&p::attr(&zipinfo, S::_raw_time)?, 8i64)?, 255i64)?;
        } else {
            check_byte = p::bitand(&p::shr(&p::attr(&zipinfo, S::CRC)?, 24i64)?, 255i64)?;
        }
        h = p::call_method(&self_, S::_init_decrypter, Args::default())?;
        if p::ne(&h, &check_byte)? {
            {
                let e = p::raised(p::construct(
                    T::RuntimeError,
                    Args::from([p::modulo(&__k(101), &p::attr(&zipinfo, S::orig_filename)?)?]),
                )?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile___init___177__v(a: &mut [Val]) -> R {
    ZipExtFile___init___177(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static ZipExtFile___init___177__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ZipExtFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fileobj, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::zipinfo, p::Kind::Normal),
        (S::pwd, p::Kind::Normal),
        (S::close_fileobj, p::Kind::Normal),
    ],
};
pub fn ZipExtFile__init_decrypter_205(mut self_: Val) -> R {
    let mut header = Val::Unbound;
    let t206_ = _ZipDecrypter(p::attr(&self_, S::_pwd)?)?;
    p::set_attr(&self_, S::_decrypter, t206_)?;
    header = p::call_method(&p::attr(&self_, S::_fileobj)?, S::read, Args::from([Val::Int(12i64)]))?;
    let t207_ = self_.clone();
    let t208_ = p::attr(&t207_, S::_compress_left)?;
    let t208_ = p::inplace(p::Op::Sub, &t208_, 12i64)?;
    p::set_attr(&t207_, S::_compress_left, t208_)?;
    return Ok(p::at(&p::call_method(&self_, S::_decrypter, Args::from([header.clone()]))?, 11i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile__init_decrypter_205__v(a: &mut [Val]) -> R {
    ZipExtFile__init_decrypter_205(std::mem::take(&mut a[0]))
}
static ZipExtFile__init_decrypter_205__D: p::FnDef = p::FnDef {
    name: "_init_decrypter",
    qualname: "ZipExtFile._init_decrypter",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipExtFile___repr___209(mut self_: Val) -> R {
    let mut result = Val::Unbound;
    result = Val::list(vec![p::modulo(
        &__k(102),
        &Val::tuple([
            p::attr(&p::attr(&self_, S::__class__)?, S::__module__)?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
        ]),
    )?]);
    if !p::truthy(&p::attr(&self_, S::closed)?)? {
        p::call_method(
            &result,
            S::append,
            Args::from([p::modulo(&__k(103), &Val::tuple([p::attr(&self_, S::name)?, p::attr(&self_, S::mode)?]))?]),
        )?;
        if p::ne(&p::attr(&self_, S::_compress_type)?, &__g(12)?)? {
            p::call_method(
                &result,
                S::append,
                Args::from([p::modulo(
                    &__k(47),
                    &p::call_method(
                        &__g(99)?,
                        S::get,
                        Args::from([p::attr(&self_, S::_compress_type)?, p::attr(&self_, S::_compress_type)?]),
                    )?,
                )?]),
            )?;
        }
    } else {
        p::call_method(&result, S::append, Args::from([__k(104)]))?;
    }
    p::call_method(&result, S::append, Args::from([__k(53)]))?;
    return Ok(p::strs::join("", &result)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile___repr___209__v(a: &mut [Val]) -> R {
    ZipExtFile___repr___209(std::mem::take(&mut a[0]))
}
static ZipExtFile___repr___209__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "ZipExtFile.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipExtFile_readline_210(mut self_: Val, mut limit: Val) -> R {
    let mut i = Val::Unbound;
    let mut line = Val::Unbound;
    if p::lt(&limit, 0i64)? {
        i = p::add(
            &p::call_method(
                &p::attr(&self_, S::_readbuffer)?,
                S::find,
                Args::from([__k(105), p::attr(&self_, S::_offset)?]),
            )?,
            1i64,
        )?;
        if p::gt(&i, 0i64)? {
            line = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &i, &Val::None)?;
            let t211_ = i.clone();
            p::set_attr(&self_, S::_offset, t211_)?;
            return Ok(line.clone());
        }
    }
    return Ok(p::call_method(&__k(100), S::readline, Args::from([self_.clone(), limit.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_readline_210__v(a: &mut [Val]) -> R {
    ZipExtFile_readline_210(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile_readline_210__D: p::FnDef = p::FnDef {
    name: "readline",
    qualname: "ZipExtFile.readline",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::limit, p::Kind::Normal)],
};
pub fn ZipExtFile_peek_212(mut self_: Val, mut n: Val) -> R {
    let mut chunk = Val::Unbound;
    if p::gt(&n, &p::sub(p::len(&p::attr(&self_, S::_readbuffer)?)?, &p::attr(&self_, S::_offset)?)?)? {
        chunk = p::call_method(&self_, S::read, Args::from([n.clone()]))?;
        if p::gt(p::len(&chunk)?, &p::attr(&self_, S::_offset)?)? {
            let t213_ = p::add(
                &chunk,
                &p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &Val::None, &Val::None)?,
            )?;
            p::set_attr(&self_, S::_readbuffer, t213_)?;
            let t214_ = Val::Int(0i64);
            p::set_attr(&self_, S::_offset, t214_)?;
        } else {
            let t215_ = self_.clone();
            let t216_ = p::attr(&t215_, S::_offset)?;
            let t216_ = p::inplace(p::Op::Sub, &t216_, p::len(&chunk)?)?;
            p::set_attr(&t215_, S::_offset, t216_)?;
        }
    }
    return Ok(p::slice(
        &p::attr(&self_, S::_readbuffer)?,
        &p::attr(&self_, S::_offset)?,
        &p::add(&p::attr(&self_, S::_offset)?, 512i64)?,
        &Val::None,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_peek_212__v(a: &mut [Val]) -> R {
    ZipExtFile_peek_212(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile_peek_212__D: p::FnDef = p::FnDef {
    name: "peek",
    qualname: "ZipExtFile.peek",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn ZipExtFile_readable_217(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(106)]))?);
            return Err(e);
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_readable_217__v(a: &mut [Val]) -> R {
    ZipExtFile_readable_217(std::mem::take(&mut a[0]))
}
static ZipExtFile_readable_217__D: p::FnDef = p::FnDef {
    name: "readable",
    qualname: "ZipExtFile.readable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipExtFile_read_218(mut self_: Val, mut n: Val) -> R {
    let mut buf = Val::Unbound;
    let mut end = Val::Unbound;
    let mut data = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(107)]))?);
            return Err(e);
        }
    }
    if (n.is_none() || p::lt(&n, 0i64)?) {
        buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &Val::None, &Val::None)?;
        let t219_ = __k(28);
        p::set_attr(&self_, S::_readbuffer, t219_)?;
        let t220_ = Val::Int(0i64);
        p::set_attr(&self_, S::_offset, t220_)?;
        'l221_: while !p::truthy(&p::attr(&self_, S::_eof)?)? {
            p::augment(
                p::Op::Add,
                p::call_method(&self_, S::_read1, Args::from([p::attr(&self_, S::MAX_N)?]))?,
                &mut buf,
            )?;
        }
        return Ok(buf.clone());
    }
    end = p::add(&n, &p::attr(&self_, S::_offset)?)?;
    if p::lt(&end, p::len(&p::attr(&self_, S::_readbuffer)?)?)? {
        buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &end, &Val::None)?;
        let t222_ = end.clone();
        p::set_attr(&self_, S::_offset, t222_)?;
        return Ok(buf.clone());
    }
    n = p::sub(&end, p::len(&p::attr(&self_, S::_readbuffer)?)?)?;
    buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &Val::None, &Val::None)?;
    let t223_ = __k(28);
    p::set_attr(&self_, S::_readbuffer, t223_)?;
    let t224_ = Val::Int(0i64);
    p::set_attr(&self_, S::_offset, t224_)?;
    'l225_: while (p::gt(&n, 0i64)? && !p::truthy(&p::attr(&self_, S::_eof)?)?) {
        data = p::call_method(&self_, S::_read1, Args::from([n.clone()]))?;
        if p::lt(&n, p::len(&data)?)? {
            let t226_ = data.clone();
            p::set_attr(&self_, S::_readbuffer, t226_)?;
            let t227_ = n.clone();
            p::set_attr(&self_, S::_offset, t227_)?;
            p::augment(p::Op::Add, p::slice(&data, &Val::None, &n, &Val::None)?, &mut buf)?;
            break 'l225_;
        }
        p::augment(p::Op::Add, data.clone(), &mut buf)?;
        p::augment(p::Op::Sub, Val::Int(p::len(&data)?), &mut n)?;
    }
    return Ok(buf.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_read_218__v(a: &mut [Val]) -> R {
    ZipExtFile_read_218(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile_read_218__D: p::FnDef = p::FnDef {
    name: "read",
    qualname: "ZipExtFile.read",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn ZipExtFile__update_crc_228(mut self_: Val, mut newdata: Val) -> R {
    if p::attr(&self_, S::_expected_crc)?.is_none() {
        return Ok(Val::None);
    }
    let t229_ = p::call(&__g(1)?, Args::from([newdata.clone(), p::attr(&self_, S::_running_crc)?]))?;
    p::set_attr(&self_, S::_running_crc, t229_)?;
    if (p::truthy(&p::attr(&self_, S::_eof)?)?
        && p::ne(&p::attr(&self_, S::_running_crc)?, &p::attr(&self_, S::_expected_crc)?)?)
    {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([p::modulo(&__k(108), &p::attr(&self_, S::name)?)?]))?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile__update_crc_228__v(a: &mut [Val]) -> R {
    ZipExtFile__update_crc_228(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile__update_crc_228__D: p::FnDef = p::FnDef {
    name: "_update_crc",
    qualname: "ZipExtFile._update_crc",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::newdata, p::Kind::Normal)],
};
pub fn ZipExtFile_read1_230(mut self_: Val, mut n: Val) -> R {
    let mut buf = Val::Unbound;
    let mut data = Val::Unbound;
    let mut end = Val::Unbound;
    if (n.is_none() || p::lt(&n, 0i64)?) {
        buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &Val::None, &Val::None)?;
        let t231_ = __k(28);
        p::set_attr(&self_, S::_readbuffer, t231_)?;
        let t232_ = Val::Int(0i64);
        p::set_attr(&self_, S::_offset, t232_)?;
        'l233_: while !p::truthy(&p::attr(&self_, S::_eof)?)? {
            data = p::call_method(&self_, S::_read1, Args::from([p::attr(&self_, S::MAX_N)?]))?;
            if p::truthy(&data)? {
                p::augment(p::Op::Add, data.clone(), &mut buf)?;
                break 'l233_;
            }
        }
        return Ok(buf.clone());
    }
    end = p::add(&n, &p::attr(&self_, S::_offset)?)?;
    if p::lt(&end, p::len(&p::attr(&self_, S::_readbuffer)?)?)? {
        buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &end, &Val::None)?;
        let t234_ = end.clone();
        p::set_attr(&self_, S::_offset, t234_)?;
        return Ok(buf.clone());
    }
    n = p::sub(&end, p::len(&p::attr(&self_, S::_readbuffer)?)?)?;
    buf = p::slice(&p::attr(&self_, S::_readbuffer)?, &p::attr(&self_, S::_offset)?, &Val::None, &Val::None)?;
    let t235_ = __k(28);
    p::set_attr(&self_, S::_readbuffer, t235_)?;
    let t236_ = Val::Int(0i64);
    p::set_attr(&self_, S::_offset, t236_)?;
    if p::gt(&n, 0i64)? {
        'l237_: while !p::truthy(&p::attr(&self_, S::_eof)?)? {
            data = p::call_method(&self_, S::_read1, Args::from([n.clone()]))?;
            if p::lt(&n, p::len(&data)?)? {
                let t238_ = data.clone();
                p::set_attr(&self_, S::_readbuffer, t238_)?;
                let t239_ = n.clone();
                p::set_attr(&self_, S::_offset, t239_)?;
                p::augment(p::Op::Add, p::slice(&data, &Val::None, &n, &Val::None)?, &mut buf)?;
                break 'l237_;
            }
            if p::truthy(&data)? {
                p::augment(p::Op::Add, data.clone(), &mut buf)?;
                break 'l237_;
            }
        }
    }
    return Ok(buf.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_read1_230__v(a: &mut [Val]) -> R {
    ZipExtFile_read1_230(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile_read1_230__D: p::FnDef = p::FnDef {
    name: "read1",
    qualname: "ZipExtFile.read1",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn ZipExtFile__read1_240(mut self_: Val, mut n: Val) -> R {
    let mut data = Val::Unbound;
    if (p::truthy(&p::attr(&self_, S::_eof)?)? || p::le(&n, 0i64)?) {
        return Ok(__k(28));
    }
    if p::eq(&p::attr(&self_, S::_compress_type)?, &__g(13)?)? {
        data = p::attr(&p::attr(&self_, S::_decompressor)?, S::unconsumed_tail)?;
        if p::gt(&n, p::len(&data)?)? {
            p::augment(
                p::Op::Add,
                p::call_method(&self_, S::_read2, Args::from([p::sub(&n, p::len(&data)?)?]))?,
                &mut data,
            )?;
        }
    } else {
        if p::eq(&p::attr(&self_, S::_compress_type)?, &__g(12)?)? {
            data = p::call_method(&self_, S::_read2, Args::from([n.clone()]))?;
        } else {
            if p::truthy(&p::attr_or(&p::attr(&self_, S::_decompressor)?, S::needs_input, Val::Bool(true))?)? {
                data = p::call_method(&self_, S::_read2, Args::from([n.clone()]))?;
            } else {
                data = __k(28);
            }
        }
    }
    if p::eq(&p::attr(&self_, S::_compress_type)?, &__g(12)?)? {
        let t241_ = p::le_v(&p::attr(&self_, S::_compress_left)?, 0i64)?;
        p::set_attr(&self_, S::_eof, t241_)?;
    } else {
        if p::eq(&p::attr(&self_, S::_compress_type)?, &__g(13)?)? {
            n = p::builtins::max2(n.clone(), p::attr(&self_, S::MIN_READ_SIZE)?)?;
            data = p::call_method(
                &p::attr(&self_, S::_decompressor)?,
                S::decompress,
                Args::from([data.clone(), n.clone()]),
            )?;
            let t242_ = {
                let t244_ = p::attr(&p::attr(&self_, S::_decompressor)?, S::eof)?;
                if !p::truthy(&t244_)? {
                    {
                        let t243_ = p::le_v(&p::attr(&self_, S::_compress_left)?, 0i64)?;
                        if p::truthy(&t243_)? {
                            Val::Bool(!p::truthy(&p::attr(&p::attr(&self_, S::_decompressor)?, S::unconsumed_tail)?)?)
                        } else {
                            t243_
                        }
                    }
                } else {
                    t244_
                }
            };
            p::set_attr(&self_, S::_eof, t242_)?;
            if p::truthy(&p::attr(&self_, S::_eof)?)? {
                p::augment(
                    p::Op::Add,
                    p::call_method(&p::attr(&self_, S::_decompressor)?, S::flush, Args::default())?,
                    &mut data,
                )?;
            }
        } else {
            let r246_: R<()> = 'try245_: {
                data = p::t!('try245_, p::call_method(&p::t!('try245_, p::attr(&self_, S::_decompressor)), S::decompress, Args::from([data.clone(), p::t!('try245_, p::builtins::max2(n.clone(), p::t!('try245_, p::attr(&self_, S::MIN_READ_SIZE))))])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r246_ {
                Ok(()) => {}
                Err(e247_) => {
                    if e247_.is(T::TypeError) {
                        data = p::call_method(
                            &p::attr(&self_, S::_decompressor)?,
                            S::decompress,
                            Args::from([data.clone()]),
                        )?;
                    } else {
                        return Err(e247_);
                    }
                }
            }
            let t248_ = {
                let t250_ = p::attr(&p::attr(&self_, S::_decompressor)?, S::eof)?;
                if !p::truthy(&t250_)? {
                    {
                        let t249_ = p::le_v(&p::attr(&self_, S::_compress_left)?, 0i64)?;
                        if p::truthy(&t249_)? {
                            p::attr_or(&p::attr(&self_, S::_decompressor)?, S::needs_input, Val::Bool(true))?
                        } else {
                            t249_
                        }
                    }
                } else {
                    t250_
                }
            };
            p::set_attr(&self_, S::_eof, t248_)?;
        }
    }
    data = p::slice(&data, &Val::None, &p::attr(&self_, S::_left)?, &Val::None)?;
    let t251_ = self_.clone();
    let t252_ = p::attr(&t251_, S::_left)?;
    let t252_ = p::inplace(p::Op::Sub, &t252_, p::len(&data)?)?;
    p::set_attr(&t251_, S::_left, t252_)?;
    if p::le(&p::attr(&self_, S::_left)?, 0i64)? {
        let t253_ = Val::Bool(true);
        p::set_attr(&self_, S::_eof, t253_)?;
    }
    p::call_method(&self_, S::_update_crc, Args::from([data.clone()]))?;
    return Ok(data.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile__read1_240__v(a: &mut [Val]) -> R {
    ZipExtFile__read1_240(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile__read1_240__D: p::FnDef = p::FnDef {
    name: "_read1",
    qualname: "ZipExtFile._read1",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn ZipExtFile__read2_254(mut self_: Val, mut n: Val) -> R {
    let mut data = Val::Unbound;
    if p::le(&p::attr(&self_, S::_compress_left)?, 0i64)? {
        return Ok(__k(28));
    }
    n = p::builtins::max2(n.clone(), p::attr(&self_, S::MIN_READ_SIZE)?)?;
    n = p::builtins::min2(n.clone(), p::attr(&self_, S::_compress_left)?)?;
    data = p::call_method(&p::attr(&self_, S::_fileobj)?, S::read, Args::from([n.clone()]))?;
    let t255_ = self_.clone();
    let t256_ = p::attr(&t255_, S::_compress_left)?;
    let t256_ = p::inplace(p::Op::Sub, &t256_, p::len(&data)?)?;
    p::set_attr(&t255_, S::_compress_left, t256_)?;
    if !p::truthy(&data)? {
        {
            let e = p::raised(__k(109));
            return Err(e);
        }
    }
    if !p::attr(&self_, S::_decrypter)?.is_none() {
        data = p::call_method(&self_, S::_decrypter, Args::from([data.clone()]))?;
    }
    return Ok(data.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile__read2_254__v(a: &mut [Val]) -> R {
    ZipExtFile__read2_254(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipExtFile__read2_254__D: p::FnDef = p::FnDef {
    name: "_read2",
    qualname: "ZipExtFile._read2",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn ZipExtFile_close_257(mut self_: Val) -> R {
    let f259_ = 'fin258_: {
        if p::f!('fin258_, p::truthy(&p::f!('fin258_, p::attr(&self_, S::_close_fileobj)))) {
            p::f!('fin258_, p::call_method(&p::f!('fin258_, p::attr(&self_, S::_fileobj)), S::close, Args::default()));
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    p::super_call(&__g(102)?, &self_, S::close, Args::default())?;
    match f259_ {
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
fn ZipExtFile_close_257__v(a: &mut [Val]) -> R {
    ZipExtFile_close_257(std::mem::take(&mut a[0]))
}
static ZipExtFile_close_257__D: p::FnDef =
    p::FnDef { name: "close", qualname: "ZipExtFile.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipExtFile_seekable_260(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(106)]))?);
            return Err(e);
        }
    }
    return Ok(p::attr(&self_, S::_seekable)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_seekable_260__v(a: &mut [Val]) -> R {
    ZipExtFile_seekable_260(std::mem::take(&mut a[0]))
}
static ZipExtFile_seekable_260__D: p::FnDef = p::FnDef {
    name: "seekable",
    qualname: "ZipExtFile.seekable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipExtFile_seek_261(mut self_: Val, mut offset: Val, mut whence: Val) -> R {
    let mut curr_pos = Val::Unbound;
    let mut new_pos = Val::Unbound;
    let mut read_offset = Val::Unbound;
    let mut buff_offset = Val::Unbound;
    let mut read_len = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(110)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&p::attr(&self_, S::_seekable)?)? {
        {
            let e = p::raised(p::call(&__k(111), Args::from([__k(112)]))?);
            return Err(e);
        }
    }
    curr_pos = p::call_method(&self_, S::tell, Args::default())?;
    if p::eq(&whence, &__k(113))? {
        new_pos = offset.clone();
    } else {
        if p::eq(&whence, &__k(98))? {
            new_pos = p::add(&curr_pos, &offset)?;
        } else {
            if p::eq(&whence, &__k(114))? {
                new_pos = p::add(&p::attr(&self_, S::_orig_file_size)?, &offset)?;
            } else {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(115)]))?);
                    return Err(e);
                }
            }
        }
    }
    if p::gt(&new_pos, &p::attr(&self_, S::_orig_file_size)?)? {
        new_pos = p::attr(&self_, S::_orig_file_size)?;
    }
    if p::lt(&new_pos, 0i64)? {
        new_pos = Val::Int(0i64);
    }
    read_offset = p::sub(&new_pos, &curr_pos)?;
    buff_offset = p::add(&read_offset, &p::attr(&self_, S::_offset)?)?;
    if (p::ge(&buff_offset, 0i64)? && p::lt(&buff_offset, p::len(&p::attr(&self_, S::_readbuffer)?)?)?) {
        let t262_ = buff_offset.clone();
        p::set_attr(&self_, S::_offset, t262_)?;
        read_offset = Val::Int(0i64);
    } else {
        if (p::eq(&p::attr(&self_, S::_compress_type)?, &__g(12)?)?
            && p::attr(&self_, S::_decrypter)?.is_none()
            && p::ne(&read_offset, 0i64)?)
        {
            let t263_ = Val::None;
            p::set_attr(&self_, S::_expected_crc, t263_)?;
            p::augment(
                p::Op::Sub,
                p::sub(p::len(&p::attr(&self_, S::_readbuffer)?)?, &p::attr(&self_, S::_offset)?)?,
                &mut read_offset,
            )?;
            p::call_method(&p::attr(&self_, S::_fileobj)?, S::seek, Args::from([read_offset.clone(), __k(98)]))?;
            let t264_ = self_.clone();
            let t265_ = p::attr(&t264_, S::_left)?;
            let t265_ = p::inplace(p::Op::Sub, &t265_, &read_offset)?;
            p::set_attr(&t264_, S::_left, t265_)?;
            let t266_ = self_.clone();
            let t267_ = p::attr(&t266_, S::_compress_left)?;
            let t267_ = p::inplace(p::Op::Sub, &t267_, &read_offset)?;
            p::set_attr(&t266_, S::_compress_left, t267_)?;
            let t268_ = p::le_v(&p::attr(&self_, S::_left)?, 0i64)?;
            p::set_attr(&self_, S::_eof, t268_)?;
            read_offset = Val::Int(0i64);
            let t269_ = __k(28);
            p::set_attr(&self_, S::_readbuffer, t269_)?;
            let t270_ = Val::Int(0i64);
            p::set_attr(&self_, S::_offset, t270_)?;
        } else {
            if p::lt(&read_offset, 0i64)? {
                p::call_method(
                    &p::attr(&self_, S::_fileobj)?,
                    S::seek,
                    Args::from([p::attr(&self_, S::_orig_compress_start)?]),
                )?;
                let t271_ = p::attr(&self_, S::_orig_start_crc)?;
                p::set_attr(&self_, S::_running_crc, t271_)?;
                let t272_ = p::attr(&self_, S::_orig_crc)?;
                p::set_attr(&self_, S::_expected_crc, t272_)?;
                let t273_ = p::attr(&self_, S::_orig_compress_size)?;
                p::set_attr(&self_, S::_compress_left, t273_)?;
                let t274_ = p::attr(&self_, S::_orig_file_size)?;
                p::set_attr(&self_, S::_left, t274_)?;
                let t275_ = __k(28);
                p::set_attr(&self_, S::_readbuffer, t275_)?;
                let t276_ = Val::Int(0i64);
                p::set_attr(&self_, S::_offset, t276_)?;
                let t277_ = _get_decompressor(p::attr(&self_, S::_compress_type)?)?;
                p::set_attr(&self_, S::_decompressor, t277_)?;
                let t278_ = Val::Bool(false);
                p::set_attr(&self_, S::_eof, t278_)?;
                read_offset = new_pos.clone();
                if !p::attr(&self_, S::_decrypter)?.is_none() {
                    p::call_method(&self_, S::_init_decrypter, Args::default())?;
                }
            }
        }
    }
    'l279_: while p::gt(&read_offset, 0i64)? {
        read_len = p::builtins::min2(p::attr(&self_, S::MAX_SEEK_READ)?, read_offset.clone())?;
        p::call_method(&self_, S::read, Args::from([read_len.clone()]))?;
        p::augment(p::Op::Sub, read_len.clone(), &mut read_offset)?;
    }
    return Ok(p::call_method(&self_, S::tell, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_seek_261__v(a: &mut [Val]) -> R {
    ZipExtFile_seek_261(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipExtFile_seek_261__D: p::FnDef = p::FnDef {
    name: "seek",
    qualname: "ZipExtFile.seek",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::offset, p::Kind::Normal), (S::whence, p::Kind::Normal)],
};
pub fn ZipExtFile_tell_280(mut self_: Val) -> R {
    let mut filepos = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(116)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&p::attr(&self_, S::_seekable)?)? {
        {
            let e = p::raised(p::call(&__k(111), Args::from([__k(112)]))?);
            return Err(e);
        }
    }
    filepos = p::add(
        &p::sub(
            &p::sub(&p::attr(&self_, S::_orig_file_size)?, &p::attr(&self_, S::_left)?)?,
            p::len(&p::attr(&self_, S::_readbuffer)?)?,
        )?,
        &p::attr(&self_, S::_offset)?,
    )?;
    return Ok(filepos.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipExtFile_tell_280__v(a: &mut [Val]) -> R {
    ZipExtFile_tell_280(std::mem::take(&mut a[0]))
}
static ZipExtFile_tell_280__D: p::FnDef =
    p::FnDef { name: "tell", qualname: "ZipExtFile.tell", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _ZipWriteFile___init___281(mut self_: Val, mut zf: Val, mut zinfo: Val, mut zip64: Val) -> R {
    let t282_ = zinfo.clone();
    p::set_attr(&self_, S::_zinfo, t282_)?;
    let t283_ = zip64.clone();
    p::set_attr(&self_, S::_zip64, t283_)?;
    let t284_ = zf.clone();
    p::set_attr(&self_, S::_zipfile, t284_)?;
    let t285_ = _get_compressor(p::attr(&zinfo, S::compress_type)?, p::attr(&zinfo, S::_compresslevel)?)?;
    p::set_attr(&self_, S::_compressor, t285_)?;
    let t286_ = Val::Int(0i64);
    p::set_attr(&self_, S::_file_size, t286_)?;
    let t287_ = Val::Int(0i64);
    p::set_attr(&self_, S::_compress_size, t287_)?;
    let t288_ = Val::Int(0i64);
    p::set_attr(&self_, S::_crc, t288_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ZipWriteFile___init___281__v(a: &mut [Val]) -> R {
    _ZipWriteFile___init___281(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _ZipWriteFile___init___281__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_ZipWriteFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::zf, p::Kind::Normal),
        (S::zinfo, p::Kind::Normal),
        (S::zip64, p::Kind::Normal),
    ],
};
pub fn _ZipWriteFile__fileobj_289(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::_zipfile)?, S::fp)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ZipWriteFile__fileobj_289__v(a: &mut [Val]) -> R {
    _ZipWriteFile__fileobj_289(std::mem::take(&mut a[0]))
}
static _ZipWriteFile__fileobj_289__D: p::FnDef = p::FnDef {
    name: "_fileobj",
    qualname: "_ZipWriteFile._fileobj",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ZipWriteFile_writable_290(mut self_: Val) -> R {
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ZipWriteFile_writable_290__v(a: &mut [Val]) -> R {
    _ZipWriteFile_writable_290(std::mem::take(&mut a[0]))
}
static _ZipWriteFile_writable_290__D: p::FnDef = p::FnDef {
    name: "writable",
    qualname: "_ZipWriteFile.writable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ZipWriteFile_write_291(mut self_: Val, mut data: Val) -> R {
    let mut nbytes = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(106)]))?);
            return Err(e);
        }
    }
    if (p::is_a(&data, T::Bytes) || p::is_a(&data, T::ByteArray)) {
        nbytes = Val::Int(p::len(&data)?);
    } else {
        data = p::construct(T::MemoryView, Args::from([data.clone()]))?;
        nbytes = p::attr(&data, S::nbytes)?;
    }
    let t292_ = self_.clone();
    let t293_ = p::attr(&t292_, S::_file_size)?;
    let t293_ = p::inplace(p::Op::Add, &t293_, &nbytes)?;
    p::set_attr(&t292_, S::_file_size, t293_)?;
    let t294_ = p::call(&__g(1)?, Args::from([data.clone(), p::attr(&self_, S::_crc)?]))?;
    p::set_attr(&self_, S::_crc, t294_)?;
    if p::truthy(&p::attr(&self_, S::_compressor)?)? {
        data = p::call_method(&p::attr(&self_, S::_compressor)?, S::compress, Args::from([data.clone()]))?;
        let t295_ = self_.clone();
        let t296_ = p::attr(&t295_, S::_compress_size)?;
        let t296_ = p::inplace(p::Op::Add, &t296_, p::len(&data)?)?;
        p::set_attr(&t295_, S::_compress_size, t296_)?;
    }
    p::call_method(&p::attr(&self_, S::_fileobj)?, S::write, Args::from([data.clone()]))?;
    return Ok(nbytes.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ZipWriteFile_write_291__v(a: &mut [Val]) -> R {
    _ZipWriteFile_write_291(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _ZipWriteFile_write_291__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "_ZipWriteFile.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn _ZipWriteFile_close_297(mut self_: Val) -> R {
    let mut buf = Val::Unbound;
    let mut fmt = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::closed)?)? {
        return Ok(Val::None);
    }
    let f299_ = 'fin298_: {
        p::f!('fin298_, p::super_call(&p::f!('fin298_, __g(103)), &self_, S::close, Args::default()));
        if p::f!('fin298_, p::truthy(&p::f!('fin298_, p::attr(&self_, S::_compressor)))) {
            buf = p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_compressor)), S::flush, Args::default()));
            let t300_ = self_.clone();
            let t301_ = p::f!('fin298_, p::attr(&t300_, S::_compress_size));
            let t301_ = p::f!('fin298_, p::inplace(p::Op::Add, &t301_, p::f!('fin298_, p::len(&buf))));
            p::f!('fin298_, p::set_attr(&t300_, S::_compress_size, t301_));
            p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::write, Args::from([buf.clone()])));
            let t302_ = p::f!('fin298_, p::attr(&self_, S::_compress_size));
            p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::compress_size, t302_));
        } else {
            let t303_ = p::f!('fin298_, p::attr(&self_, S::_file_size));
            p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::compress_size, t303_));
        }
        let t304_ = p::f!('fin298_, p::attr(&self_, S::_crc));
        p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::CRC, t304_));
        let t305_ = p::f!('fin298_, p::attr(&self_, S::_file_size));
        p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::file_size, t305_));
        if !p::f!('fin298_, p::truthy(&p::f!('fin298_, p::attr(&self_, S::_zip64)))) {
            if p::f!('fin298_, p::gt(&p::f!('fin298_, p::attr(&self_, S::_file_size)), &p::f!('fin298_, __g(9)))) {
                {
                    let e = p::raised(p::f!('fin298_, p::construct(T::RuntimeError, Args::from([__k(117)]))));
                    break 'fin298_ p::Flow::Raise(e);
                }
            }
            if p::f!('fin298_, p::gt(&p::f!('fin298_, p::attr(&self_, S::_compress_size)), &p::f!('fin298_, __g(9)))) {
                {
                    let e = p::raised(p::f!('fin298_, p::construct(T::RuntimeError, Args::from([__k(118)]))));
                    break 'fin298_ p::Flow::Raise(e);
                }
            }
        }
        if p::f!('fin298_, p::truthy(&p::f!('fin298_, p::bitand(&p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::flag_bits)), &p::f!('fin298_, __g(58))))))
        {
            fmt = (if p::f!('fin298_, p::truthy(&p::f!('fin298_, p::attr(&self_, S::_zip64)))) {
                __k(119)
            } else {
                __k(120)
            });
            p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::write, Args::from([p::f!('fin298_, p::structs::pack(Args::from([fmt.clone(), p::f!('fin298_, __g(93)), p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::CRC)), p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::compress_size)), p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::file_size))])))])));
            let t306_ = p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::tell, Args::default()));
            p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zipfile)), S::start_dir, t306_));
        } else {
            let t307_ = p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::tell, Args::default()));
            p::f!('fin298_, p::set_attr(&p::f!('fin298_, p::attr(&self_, S::_zipfile)), S::start_dir, t307_));
            p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::seek, Args::from([p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::header_offset))])));
            p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::write, Args::from([p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::FileHeader, Args::from([p::f!('fin298_, p::attr(&self_, S::_zip64))])))])));
            p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&self_, S::_fileobj)), S::seek, Args::from([p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zipfile)), S::start_dir))])));
        }
        p::f!('fin298_, p::call_method(&p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zipfile)), S::filelist)), S::append, Args::from([p::f!('fin298_, p::attr(&self_, S::_zinfo))])));
        let t308_ = p::f!('fin298_, p::attr(&self_, S::_zinfo));
        p::f!('fin298_, p::setitem(&p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zipfile)), S::NameToInfo)), &p::f!('fin298_, p::attr(&p::f!('fin298_, p::attr(&self_, S::_zinfo)), S::filename)), t308_));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    let t309_ = Val::Bool(false);
    p::set_attr(&p::attr(&self_, S::_zipfile)?, S::_writing, t309_)?;
    match f299_ {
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
fn _ZipWriteFile_close_297__v(a: &mut [Val]) -> R {
    _ZipWriteFile_close_297(std::mem::take(&mut a[0]))
}
static _ZipWriteFile_close_297__D: p::FnDef =
    p::FnDef { name: "close", qualname: "_ZipWriteFile.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile___init___310(
    mut self_: Val,
    mut file: Val,
    mut mode: Val,
    mut compression: Val,
    mut allowZip64: Val,
    mut compresslevel: Val,
    mut strict_timestamps: Val,
    mut metadata_encoding: Val,
) -> R {
    let mut modeDict = Val::Unbound;
    let mut filemode = Val::Unbound;
    let mut fp = Val::Unbound;
    if !p::contains(&__k(121), &mode)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(122)]))?);
            return Err(e);
        }
    }
    _check_compression(compression.clone())?;
    let t311_ = allowZip64.clone();
    p::set_attr(&self_, S::_allowZip64, t311_)?;
    let t312_ = Val::Bool(false);
    p::set_attr(&self_, S::_didModify, t312_)?;
    let t313_ = Val::Int(0i64);
    p::set_attr(&self_, S::debug, t313_)?;
    let t314_ = Val::dict(Default::default());
    p::set_attr(&self_, S::NameToInfo, t314_)?;
    let t315_ = Val::list(vec![]);
    p::set_attr(&self_, S::filelist, t315_)?;
    let t316_ = compression.clone();
    p::set_attr(&self_, S::compression, t316_)?;
    let t317_ = compresslevel.clone();
    p::set_attr(&self_, S::compresslevel, t317_)?;
    let t318_ = mode.clone();
    p::set_attr(&self_, S::mode, t318_)?;
    let t319_ = Val::None;
    p::set_attr(&self_, S::pwd, t319_)?;
    let t320_ = __k(28);
    p::set_attr(&self_, S::_comment, t320_)?;
    let t321_ = strict_timestamps.clone();
    p::set_attr(&self_, S::_strict_timestamps, t321_)?;
    let t322_ = metadata_encoding.clone();
    p::set_attr(&self_, S::metadata_encoding, t322_)?;
    if (p::truthy(&p::attr(&self_, S::metadata_encoding)?)? && !p::eq_str(&mode, "r")?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(123)]))?);
            return Err(e);
        }
    }
    if p::isinstance(&file, &__k(69))? {
        file = p::os::fspath(Args::from([file.clone()]))?;
    }
    if p::is_a(&file, T::Str) {
        let t323_ = Val::Int(0i64);
        p::set_attr(&self_, S::_filePassed, t323_)?;
        let t324_ = file.clone();
        p::set_attr(&self_, S::filename, t324_)?;
        modeDict = {
            let mut d325_ = p::Dict::with_capacity(7);
            d325_.insert(__k(124), __k(30))?;
            d325_.insert(__k(125), __k(126))?;
            d325_.insert(__k(127), __k(128))?;
            d325_.insert(__k(129), __k(130))?;
            d325_.insert(__k(130), __k(126))?;
            d325_.insert(__k(126), __k(131))?;
            d325_.insert(__k(128), __k(132))?;
            Val::dict(d325_)
        };
        filemode = p::getitem(&modeDict, &mode)?;
        'l326_: loop {
            let r328_: R<()> = 'try327_: {
                let t330_ = p::t!('try327_, p::io::open(Args::from([file.clone(), filemode.clone()])));
                p::t!('try327_, p::set_attr(&self_, S::fp, t330_));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r328_ {
                Ok(()) => {}
                Err(e329_) => {
                    if e329_.is(T::OSError) {
                        if p::contains(&modeDict, &filemode)? {
                            filemode = p::getitem(&modeDict, &filemode)?;
                            continue 'l326_;
                        }
                        return Err(e329_.clone());
                    } else {
                        return Err(e329_);
                    }
                }
            }
            break 'l326_;
        }
    } else {
        let t331_ = Val::Int(1i64);
        p::set_attr(&self_, S::_filePassed, t331_)?;
        let t332_ = file.clone();
        p::set_attr(&self_, S::fp, t332_)?;
        let t333_ = p::attr_or(&file, S::name, Val::None)?;
        p::set_attr(&self_, S::filename, t333_)?;
    }
    let t334_ = Val::Int(1i64);
    p::set_attr(&self_, S::_fileRefCnt, t334_)?;
    let t335_ = p::threading::RLock(Args::default())?;
    p::set_attr(&self_, S::_lock, t335_)?;
    let t336_ = Val::Bool(true);
    p::set_attr(&self_, S::_seekable, t336_)?;
    let t337_ = Val::Bool(false);
    p::set_attr(&self_, S::_writing, t337_)?;
    let r339_: R<()> = 'try338_: {
        if p::t!('try338_, p::eq_str(&mode, "r")) {
            p::t!('try338_, p::call_method(&self_, S::_RealGetContents, Args::default()));
        } else {
            if p::t!('try338_, p::contains(&__k(133), &mode)) {
                let t341_ = Val::Bool(true);
                p::t!('try338_, p::set_attr(&self_, S::_didModify, t341_));
                let r343_: R<()> = 'try342_: {
                    let t345_ = p::t!('try342_, p::call_method(&p::t!('try342_, p::attr(&self_, S::fp)), S::tell, Args::default()));
                    p::t!('try342_, p::set_attr(&self_, S::start_dir, t345_));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r343_ {
                    Ok(()) => {
                        let r347_: R<()> = 'try346_: {
                            p::t!('try346_, p::call_method(&p::t!('try346_, p::attr(&self_, S::fp)), S::seek, Args::from([p::t!('try346_, p::attr(&self_, S::start_dir))])));
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r347_ {
                            Ok(()) => {}
                            Err(e348_) => {
                                if (e348_.is(T::AttributeError) || e348_.is(T::OSError)) {
                                    let t349_ = Val::Bool(false);
                                    p::t!('try338_, p::set_attr(&self_, S::_seekable, t349_));
                                } else {
                                    break 'try338_ Err(e348_);
                                }
                            }
                        }
                    }
                    Err(e344_) => {
                        if (e344_.is(T::AttributeError) || e344_.is(T::OSError)) {
                            let t350_ = p::t!('try338_, p::call(&p::t!('try338_, __g(101)), Args::from([p::t!('try338_, p::attr(&self_, S::fp))])));
                            p::t!('try338_, p::set_attr(&self_, S::fp, t350_));
                            let t351_ = Val::Int(0i64);
                            p::t!('try338_, p::set_attr(&self_, S::start_dir, t351_));
                            let t352_ = Val::Bool(false);
                            p::t!('try338_, p::set_attr(&self_, S::_seekable, t352_));
                        } else {
                            break 'try338_ Err(e344_);
                        }
                    }
                }
            } else {
                if p::t!('try338_, p::eq_str(&mode, "a")) {
                    let r354_: R<()> = 'try353_: {
                        p::t!('try353_, p::call_method(&self_, S::_RealGetContents, Args::default()));
                        p::t!('try353_, p::call_method(&p::t!('try353_, p::attr(&self_, S::fp)), S::seek, Args::from([p::t!('try353_, p::attr(&self_, S::start_dir))])));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r354_ {
                        Ok(()) => {}
                        Err(e355_) => {
                            if p::t!('try338_, e355_.matches(&p::t!('try338_, __g(5)))) {
                                p::t!('try338_, p::call_method(&p::t!('try338_, p::attr(&self_, S::fp)), S::seek, Args::from([Val::Int(0i64), Val::Int(2i64)])));
                                let t356_ = Val::Bool(true);
                                p::t!('try338_, p::set_attr(&self_, S::_didModify, t356_));
                                let t357_ = p::t!('try338_, p::call_method(&p::t!('try338_, p::attr(&self_, S::fp)), S::tell, Args::default()));
                                p::t!('try338_, p::set_attr(&self_, S::start_dir, t357_));
                            } else {
                                break 'try338_ Err(e355_);
                            }
                        }
                    }
                } else {
                    {
                        let e = p::raised(p::t!('try338_, p::construct(T::ValueError, Args::from([__k(134)]))));
                        break 'try338_ Err(e);
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r339_ {
        Ok(()) => {}
        Err(e340_) => {
            fp = p::attr(&self_, S::fp)?;
            let t358_ = Val::None;
            p::set_attr(&self_, S::fp, t358_)?;
            p::call_method(&self_, S::_fpclose, Args::from([fp.clone()]))?;
            return Err(e340_.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile___init___310__v(a: &mut [Val]) -> R {
    ZipFile___init___310(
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
static ZipFile___init___310__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ZipFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::compression, p::Kind::Normal),
        (S::allowZip64, p::Kind::Normal),
        (S::compresslevel, p::Kind::Normal),
        (S::strict_timestamps, p::Kind::KeywordOnly),
        (S::metadata_encoding, p::Kind::KeywordOnly),
    ],
};
pub fn ZipFile___enter___359(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile___enter___359__v(a: &mut [Val]) -> R {
    ZipFile___enter___359(std::mem::take(&mut a[0]))
}
static ZipFile___enter___359__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "ZipFile.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipFile___exit___360(mut self_: Val, mut r#type: Val, mut value: Val, mut traceback: Val) -> R {
    p::call_method(&self_, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile___exit___360__v(a: &mut [Val]) -> R {
    ZipFile___exit___360(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ZipFile___exit___360__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "ZipFile.__exit__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::r#type, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::traceback, p::Kind::Normal),
    ],
};
pub fn ZipFile___repr___361(mut self_: Val) -> R {
    let mut result = Val::Unbound;
    result = Val::list(vec![p::modulo(
        &__k(102),
        &Val::tuple([
            p::attr(&p::attr(&self_, S::__class__)?, S::__module__)?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
        ]),
    )?]);
    if !p::attr(&self_, S::fp)?.is_none() {
        if p::truthy(&p::attr(&self_, S::_filePassed)?)? {
            p::call_method(&result, S::append, Args::from([p::modulo(&__k(135), &p::attr(&self_, S::fp)?)?]))?;
        } else {
            if !p::attr(&self_, S::filename)?.is_none() {
                p::call_method(
                    &result,
                    S::append,
                    Args::from([p::modulo(&__k(136), &p::attr(&self_, S::filename)?)?]),
                )?;
            }
        }
        p::call_method(&result, S::append, Args::from([p::modulo(&__k(137), &p::attr(&self_, S::mode)?)?]))?;
    } else {
        p::call_method(&result, S::append, Args::from([__k(104)]))?;
    }
    p::call_method(&result, S::append, Args::from([__k(53)]))?;
    return Ok(p::strs::join("", &result)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile___repr___361__v(a: &mut [Val]) -> R {
    ZipFile___repr___361(std::mem::take(&mut a[0]))
}
static ZipFile___repr___361__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "ZipFile.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile__RealGetContents_lambda_395(mut zinfo: Val) -> R {
    Ok(p::attr(&zinfo, S::header_offset)?)
}
fn ZipFile__RealGetContents_lambda_395__v(a: &mut [Val]) -> R {
    ZipFile__RealGetContents_lambda_395(std::mem::take(&mut a[0]))
}
static ZipFile__RealGetContents_lambda_395__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "ZipFile._RealGetContents.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::zinfo, p::Kind::Normal)],
};
pub fn ZipFile__RealGetContents_362(mut self_: Val) -> R {
    let mut fp = Val::Unbound;
    let mut endrec = Val::Unbound;
    let mut size_cd = Val::Unbound;
    let mut offset_cd = Val::Unbound;
    let mut concat = Val::Unbound;
    let mut inferred = Val::Unbound;
    let mut data = Val::Unbound;
    let mut total = Val::Unbound;
    let mut centdir = Val::Unbound;
    let mut filename = Val::Unbound;
    let mut orig_filename_crc = Val::Unbound;
    let mut flags = Val::Unbound;
    let mut x = Val::Unbound;
    let mut t = Val::Unbound;
    let mut d = Val::Unbound;
    let mut end_offset = Val::Unbound;
    let mut zinfo = Val::Unbound;
    fp = p::attr(&self_, S::fp)?;
    let r364_: R<()> = 'try363_: {
        endrec = p::t!('try363_, _EndRecData(fp.clone()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r364_ {
        Ok(()) => {}
        Err(e365_) => {
            if e365_.is(T::OSError) {
                {
                    let e = p::raised(p::call(&__g(5)?, Args::from([__k(138)]))?).during(&e365_);
                    return Err(e);
                }
            } else {
                return Err(e365_);
            }
        }
    }
    if !p::truthy(&endrec)? {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(138)]))?);
            return Err(e);
        }
    }
    if p::gt(&p::attr(&self_, S::debug)?, 1i64)? {
        p::builtins::print(Args::from([endrec.clone()]))?;
    }
    size_cd = p::getitem(&endrec, &__g(29)?)?;
    offset_cd = p::getitem(&endrec, &__g(30)?)?;
    let t366_ = p::getitem(&endrec, &__g(32)?)?;
    p::set_attr(&self_, S::_comment, t366_)?;
    concat = p::sub(&p::sub(&p::getitem(&endrec, &__g(33)?)?, &size_cd)?, &offset_cd)?;
    if p::gt(&p::attr(&self_, S::debug)?, 2i64)? {
        inferred = p::add(&concat, &offset_cd)?;
        p::builtins::print(Args::from([__k(139), offset_cd.clone(), inferred.clone(), concat.clone()]))?;
    }
    let t367_ = p::add(&offset_cd, &concat)?;
    p::set_attr(&self_, S::start_dir, t367_)?;
    if p::lt(&p::attr(&self_, S::start_dir)?, 0i64)? {
        {
            let e = p::raised(p::call(&__g(5)?, Args::from([__k(140)]))?);
            return Err(e);
        }
    }
    p::call_method(&fp, S::seek, Args::from([p::attr(&self_, S::start_dir)?, Val::Int(0i64)]))?;
    data = p::call_method(&fp, S::read, Args::from([size_cd.clone()]))?;
    fp = p::io::BytesIO(Args::from([data.clone()]))?;
    total = Val::Int(0i64);
    'l368_: while p::lt(&total, &size_cd)? {
        centdir = p::call_method(&fp, S::read, Args::from([__g(36)?]))?;
        if p::ne(p::len(&centdir)?, &__g(36)?)? {
            {
                let e = p::raised(p::call(&__g(5)?, Args::from([__k(141)]))?);
                return Err(e);
            }
        }
        centdir = p::structs::unpack(Args::from([__g(34)?, centdir.clone()]))?;
        if p::ne(&p::getitem(&centdir, &__g(37)?)?, &__g(35)?)? {
            {
                let e = p::raised(p::call(&__g(5)?, Args::from([__k(142)]))?);
                return Err(e);
            }
        }
        if p::gt(&p::attr(&self_, S::debug)?, 2i64)? {
            p::builtins::print(Args::from([centdir.clone()]))?;
        }
        filename = p::call_method(&fp, S::read, Args::from([p::getitem(&centdir, &__g(49)?)?]))?;
        orig_filename_crc = p::call(&__g(1)?, Args::from([filename.clone()]))?;
        flags = p::getitem(&centdir, &__g(42)?)?;
        if p::truthy(&p::bitand(&flags, &__g(61)?)?)? {
            filename = p::call_method(&filename, S::decode, Args::from([__k(56)]))?;
        } else {
            filename = p::call_method(
                &filename,
                S::decode,
                Args::from([{
                    let t369_ = p::attr(&self_, S::metadata_encoding)?;
                    if !p::truthy(&t369_)? { __k(143) } else { t369_ }
                }]),
            )?;
        }
        x = p::call(&__g(95)?, Args::from([filename.clone()]))?;
        let t370_ = p::call_method(&fp, S::read, Args::from([p::getitem(&centdir, &__g(50)?)?]))?;
        p::set_attr(&x, S::extra, t370_)?;
        let t371_ = p::call_method(&fp, S::read, Args::from([p::getitem(&centdir, &__g(51)?)?]))?;
        p::set_attr(&x, S::comment, t371_)?;
        let t372_ = p::getitem(&centdir, &__g(55)?)?;
        p::set_attr(&x, S::header_offset, t372_)?;
        let t373_ = p::slice(&centdir, &Val::Int(1i64), &Val::Int(12i64), &Val::None)?;
        let [t374_, t375_, t376_, t377_, t378_, t379_, t380_, t381_, t382_, t383_, t384_] = p::unpack::<11>(&t373_)?;
        p::set_attr(&x, S::create_version, t374_)?;
        p::set_attr(&x, S::create_system, t375_)?;
        p::set_attr(&x, S::extract_version, t376_)?;
        p::set_attr(&x, S::reserved, t377_)?;
        p::set_attr(&x, S::flag_bits, t378_)?;
        p::set_attr(&x, S::compress_type, t379_)?;
        t = t380_;
        d = t381_;
        p::set_attr(&x, S::CRC, t382_)?;
        p::set_attr(&x, S::compress_size, t383_)?;
        p::set_attr(&x, S::file_size, t384_)?;
        if p::gt(&p::attr(&x, S::extract_version)?, &__g(20)?)? {
            {
                let e = p::raised(p::construct(
                    T::NotImplementedError,
                    Args::from([p::modulo(&__k(144), &p::div(&p::attr(&x, S::extract_version)?, 10i64)?)?]),
                )?);
                return Err(e);
            }
        }
        let t385_ = p::slice(&centdir, &Val::Int(15i64), &Val::Int(18i64), &Val::None)?;
        let [t386_, t387_, t388_] = p::unpack::<3>(&t385_)?;
        p::set_attr(&x, S::volume, t386_)?;
        p::set_attr(&x, S::internal_attr, t387_)?;
        p::set_attr(&x, S::external_attr, t388_)?;
        let t389_ = t.clone();
        p::set_attr(&x, S::_raw_time, t389_)?;
        let t390_ = Val::tuple([
            p::add(&p::shr(&d, 9i64)?, 1980i64)?,
            p::bitand(&p::shr(&d, 5i64)?, 15i64)?,
            p::bitand(&d, 31i64)?,
            p::shr(&t, 11i64)?,
            p::bitand(&p::shr(&t, 5i64)?, 63i64)?,
            p::mul(&p::bitand(&t, 31i64)?, 2i64)?,
        ]);
        p::set_attr(&x, S::date_time, t390_)?;
        p::call_method(&x, S::_decodeExtra, Args::from([orig_filename_crc.clone()]))?;
        let t391_ = p::add(&p::attr(&x, S::header_offset)?, &concat)?;
        p::set_attr(&x, S::header_offset, t391_)?;
        p::call_method(&p::attr(&self_, S::filelist)?, S::append, Args::from([x.clone()]))?;
        let t392_ = x.clone();
        p::setitem(&p::attr(&self_, S::NameToInfo)?, &p::attr(&x, S::filename)?, t392_)?;
        total = p::add(
            &p::add(
                &p::add(&p::add(&total, &__g(36)?)?, &p::getitem(&centdir, &__g(49)?)?)?,
                &p::getitem(&centdir, &__g(50)?)?,
            )?,
            &p::getitem(&centdir, &__g(51)?)?,
        )?;
        if p::gt(&p::attr(&self_, S::debug)?, 2i64)? {
            p::builtins::print(Args::from([__k(145), total.clone()]))?;
        }
    }
    end_offset = p::attr(&self_, S::start_dir)?;
    let mut it393_ = p::builtins::reversed(&p::builtins::sorted(Args::from([p::attr(&self_, S::filelist)?]).with(
        S::key,
        p::Func::plain(&ZipFile__RealGetContents_lambda_395__D, ZipFile__RealGetContents_lambda_395__v, vec![]),
    ))?)?;
    'l396_: while let Some(t394_) = it393_.next()? {
        zinfo = t394_;
        let t397_ = end_offset.clone();
        p::set_attr(&zinfo, S::_end_offset, t397_)?;
        end_offset = p::attr(&zinfo, S::header_offset)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__RealGetContents_362__v(a: &mut [Val]) -> R {
    ZipFile__RealGetContents_362(std::mem::take(&mut a[0]))
}
static ZipFile__RealGetContents_362__D: p::FnDef = p::FnDef {
    name: "_RealGetContents",
    qualname: "ZipFile._RealGetContents",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipFile_namelist_398(mut self_: Val) -> R {
    return Ok({
        let mut v399_: Vec<Val> = vec![];
        let mut it400_ = p::iter(&p::attr(&self_, S::filelist)?)?;
        while let Some(t401_) = it400_.next()? {
            let mut data = Val::Unbound;
            data = t401_;
            v399_.push(p::attr(&data, S::filename)?);
        }
        Val::list(v399_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_namelist_398__v(a: &mut [Val]) -> R {
    ZipFile_namelist_398(std::mem::take(&mut a[0]))
}
static ZipFile_namelist_398__D: p::FnDef =
    p::FnDef { name: "namelist", qualname: "ZipFile.namelist", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile_infolist_402(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::filelist)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_infolist_402__v(a: &mut [Val]) -> R {
    ZipFile_infolist_402(std::mem::take(&mut a[0]))
}
static ZipFile_infolist_402__D: p::FnDef =
    p::FnDef { name: "infolist", qualname: "ZipFile.infolist", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile_printdir_403(mut self_: Val, mut file: Val) -> R {
    let mut zinfo = Val::Unbound;
    let mut date = Val::Unbound;
    p::builtins::print(Args::from([p::modulo(&__k(147), &__k(146))?]).with(S::file, file.clone()))?;
    let mut it404_ = p::iter(&p::attr(&self_, S::filelist)?)?;
    'l406_: while let Some(t405_) = it404_.next()? {
        zinfo = t405_;
        date =
            p::modulo(&__k(148), &p::slice(&p::attr(&zinfo, S::date_time)?, &Val::None, &Val::Int(6i64), &Val::None)?)?;
        p::builtins::print(
            Args::from([p::modulo(
                &__k(149),
                &Val::tuple([p::attr(&zinfo, S::filename)?, date.clone(), p::attr(&zinfo, S::file_size)?]),
            )?])
            .with(S::file, file.clone()),
        )?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_printdir_403__v(a: &mut [Val]) -> R {
    ZipFile_printdir_403(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile_printdir_403__D: p::FnDef = p::FnDef {
    name: "printdir",
    qualname: "ZipFile.printdir",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::file, p::Kind::Normal)],
};
pub fn ZipFile_testzip_407(mut self_: Val) -> R {
    let mut chunk_size = Val::Unbound;
    let mut zinfo = Val::Unbound;
    let mut f = Val::Unbound;
    chunk_size = Val::Int(1048576i64);
    let mut it408_ = p::iter(&p::attr(&self_, S::filelist)?)?;
    'l410_: while let Some(t409_) = it408_.next()? {
        zinfo = t409_;
        let r412_: R<()> = 'try411_: {
            let cm414_ = p::t!('try411_, p::call_method(&self_, S::open, Args::from([p::t!('try411_, p::attr(&zinfo, S::filename)), __k(124)])));
            let t417_ = p::t!('try411_, p::enter(&cm414_));
            let f416_ = 'fin415_: {
                f = t417_;
                'l418_: while p::f!('fin415_, p::truthy(&p::f!('fin415_, p::call_method(&f, S::read, Args::from([chunk_size.clone()])))))
                {
                }
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::t!('try411_, p::leave(&cm414_, f416_)) {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'try411_ Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r412_ {
            Ok(()) => {}
            Err(e413_) => {
                if e413_.matches(&__g(5)?)? {
                    return Ok(p::attr(&zinfo, S::filename)?);
                } else {
                    return Err(e413_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_testzip_407__v(a: &mut [Val]) -> R {
    ZipFile_testzip_407(std::mem::take(&mut a[0]))
}
static ZipFile_testzip_407__D: p::FnDef =
    p::FnDef { name: "testzip", qualname: "ZipFile.testzip", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile_getinfo_419(mut self_: Val, mut name: Val) -> R {
    let mut info = Val::Unbound;
    info = p::call_method(&p::attr(&self_, S::NameToInfo)?, S::get, Args::from([name.clone()]))?;
    if info.is_none() {
        {
            let e = p::raised(p::construct(T::KeyError, Args::from([p::modulo(&__k(150), &name)?]))?);
            return Err(e);
        }
    }
    return Ok(info.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_getinfo_419__v(a: &mut [Val]) -> R {
    ZipFile_getinfo_419(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile_getinfo_419__D: p::FnDef = p::FnDef {
    name: "getinfo",
    qualname: "ZipFile.getinfo",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn ZipFile_setpassword_420(mut self_: Val, mut pwd: Val) -> R {
    if (p::truthy(&pwd)? && !p::is_a(&pwd, T::Bytes)) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(151), &p::attr(&Val::Class(p::class_of(&pwd)), S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    if p::truthy(&pwd)? {
        let t421_ = pwd.clone();
        p::set_attr(&self_, S::pwd, t421_)?;
    } else {
        let t422_ = Val::None;
        p::set_attr(&self_, S::pwd, t422_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_setpassword_420__v(a: &mut [Val]) -> R {
    ZipFile_setpassword_420(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile_setpassword_420__D: p::FnDef = p::FnDef {
    name: "setpassword",
    qualname: "ZipFile.setpassword",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pwd, p::Kind::Normal)],
};
pub fn ZipFile_comment_423(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_comment)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_comment_423__v(a: &mut [Val]) -> R {
    ZipFile_comment_423(std::mem::take(&mut a[0]))
}
static ZipFile_comment_423__D: p::FnDef =
    p::FnDef { name: "comment", qualname: "ZipFile.comment", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile_comment_424(mut self_: Val, mut comment: Val) -> R {
    if !p::is_a(&comment, T::Bytes) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(152), &p::attr(&Val::Class(p::class_of(&comment)), S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    if p::gt(p::len(&comment)?, &__g(11)?)? {
        p::weak::warnings::warn(Args::from([p::modulo(&__k(153), &__g(11)?)?]).with(S::stacklevel, Val::Int(2i64)))?;
        comment = p::slice(&comment, &Val::None, &__g(11)?, &Val::None)?;
    }
    let t425_ = comment.clone();
    p::set_attr(&self_, S::_comment, t425_)?;
    let t426_ = Val::Bool(true);
    p::set_attr(&self_, S::_didModify, t426_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_comment_424__v(a: &mut [Val]) -> R {
    ZipFile_comment_424(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile_comment_424__D: p::FnDef = p::FnDef {
    name: "comment",
    qualname: "ZipFile.comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::comment, p::Kind::Normal)],
};
pub fn ZipFile_read_427(mut self_: Val, mut name: Val, mut pwd: Val) -> R {
    let mut fp = Val::Unbound;
    let cm428_ = p::call_method(&self_, S::open, Args::from([name.clone(), __k(124), pwd.clone()]))?;
    let t431_ = p::enter(&cm428_)?;
    let f430_ = 'fin429_: {
        fp = t431_;
        break 'fin429_ p::Flow::Return(p::f!('fin429_, p::call_method(&fp, S::read, Args::default())));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm428_, f430_)? {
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
fn ZipFile_read_427__v(a: &mut [Val]) -> R {
    ZipFile_read_427(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipFile_read_427__D: p::FnDef = p::FnDef {
    name: "read",
    qualname: "ZipFile.read",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::pwd, p::Kind::Normal)],
};
static ZipFile_open_lambda_437__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "ZipFile.open.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn ZipFile_open_432(mut self_: Val, mut name: Val, mut mode: Val, mut pwd: Val, mut force_zip64: Val) -> R {
    let mut zinfo = Val::Unbound;
    let mut zef_file = Val::Unbound;
    let mut fheader = Val::Unbound;
    let mut fname = Val::Unbound;
    let mut fname_str = Val::Unbound;
    let mut is_encrypted = Val::Unbound;
    if !p::contains(&__k(154), &mode)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(155)]))?);
            return Err(e);
        }
    }
    if (p::truthy(&pwd)? && p::eq_str(&mode, "w")?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(156)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&p::attr(&self_, S::fp)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(157)]))?);
            return Err(e);
        }
    }
    if p::isinstance(&name, &__g(95)?)? {
        zinfo = name.clone();
    } else {
        if p::eq_str(&mode, "w")? {
            zinfo = p::call(&__g(95)?, Args::from([name.clone()]))?;
            let t433_ = p::attr(&self_, S::compression)?;
            p::set_attr(&zinfo, S::compress_type, t433_)?;
            let t434_ = p::attr(&self_, S::compresslevel)?;
            p::set_attr(&zinfo, S::_compresslevel, t434_)?;
        } else {
            zinfo = p::call_method(&self_, S::getinfo, Args::from([name.clone()]))?;
        }
    }
    if p::eq_str(&mode, "w")? {
        return Ok(p::call_method(
            &self_,
            S::_open_to_write,
            Args::from([zinfo.clone()]).with(S::force_zip64, force_zip64.clone()),
        )?);
    }
    if p::truthy(&p::attr(&self_, S::_writing)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(99)]))?);
            return Err(e);
        }
    }
    let t435_ = self_.clone();
    let t436_ = p::attr(&t435_, S::_fileRefCnt)?;
    let t436_ = p::inplace(p::Op::Add, &t436_, 1i64)?;
    p::set_attr(&t435_, S::_fileRefCnt, t436_)?;
    zef_file = p::call(
        &__g(100)?,
        Args::from([
            p::attr(&self_, S::fp)?,
            p::attr(&zinfo, S::header_offset)?,
            p::attr(&self_, S::_fpclose)?,
            p::attr(&self_, S::_lock)?,
            {
                let self_ = self_.clone();
                p::Func::closure(
                    &ZipFile_open_lambda_437__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut self_ = self_.clone();
                        Ok(p::attr(&self_, S::_writing)?)
                    },
                    vec![],
                )
            },
        ]),
    )?;
    let r439_: R<()> = 'try438_: {
        fheader = p::t!('try438_, p::call_method(&zef_file, S::read, Args::from([p::t!('try438_, __g(64))])));
        if p::t!('try438_, p::ne(p::t!('try438_, p::len(&fheader)), &p::t!('try438_, __g(64)))) {
            {
                let e = p::raised(p::t!('try438_, p::call(&p::t!('try438_, __g(5)), Args::from([__k(158)]))));
                break 'try438_ Err(e);
            }
        }
        fheader = p::t!('try438_, p::structs::unpack(Args::from([p::t!('try438_, __g(62)), fheader.clone()])));
        if p::t!('try438_, p::ne(&p::t!('try438_, p::getitem(&fheader, &p::t!('try438_, __g(65)))), &p::t!('try438_, __g(63))))
        {
            {
                let e = p::raised(p::t!('try438_, p::call(&p::t!('try438_, __g(5)), Args::from([__k(159)]))));
                break 'try438_ Err(e);
            }
        }
        fname = p::t!('try438_, p::call_method(&zef_file, S::read, Args::from([p::t!('try438_, p::getitem(&fheader, &p::t!('try438_, __g(75))))])));
        if p::t!('try438_, p::truthy(&p::t!('try438_, p::getitem(&fheader, &p::t!('try438_, __g(76)))))) {
            p::t!('try438_, p::call_method(&zef_file, S::seek, Args::from([p::t!('try438_, p::getitem(&fheader, &p::t!('try438_, __g(76))))]).with(S::whence, Val::Int(1i64))));
        }
        if p::t!('try438_, p::truthy(&p::t!('try438_, p::bitand(&p::t!('try438_, p::attr(&zinfo, S::flag_bits)), &p::t!('try438_, __g(59))))))
        {
            {
                let e = p::raised(p::t!('try438_, p::construct(T::NotImplementedError, Args::from([__k(160)]))));
                break 'try438_ Err(e);
            }
        }
        if p::t!('try438_, p::truthy(&p::t!('try438_, p::bitand(&p::t!('try438_, p::attr(&zinfo, S::flag_bits)), &p::t!('try438_, __g(60))))))
        {
            {
                let e = p::raised(p::t!('try438_, p::construct(T::NotImplementedError, Args::from([__k(161)]))));
                break 'try438_ Err(e);
            }
        }
        if p::t!('try438_, p::truthy(&p::t!('try438_, p::bitand(&p::t!('try438_, p::getitem(&fheader, &p::t!('try438_, __g(68)))), &p::t!('try438_, __g(61))))))
        {
            fname_str = p::t!('try438_, p::call_method(&fname, S::decode, Args::from([__k(56)])));
        } else {
            fname_str = p::t!('try438_, p::call_method(&fname, S::decode, Args::from([{ let t441_ = p::t!('try438_, p::attr(&self_, S::metadata_encoding)); if !p::t!('try438_, p::truthy(&t441_)) { __k(143) } else { t441_ } }])));
        }
        if p::t!('try438_, p::ne(&fname_str, &p::t!('try438_, p::attr(&zinfo, S::orig_filename)))) {
            {
                let e = p::raised(
                    p::t!('try438_, p::call(&p::t!('try438_, __g(5)), Args::from([p::t!('try438_, p::modulo(&__k(162), &Val::tuple([p::t!('try438_, p::attr(&zinfo, S::orig_filename)), fname.clone()])))]))),
                );
                break 'try438_ Err(e);
            }
        }
        if (!p::t!('try438_, p::attr(&zinfo, S::_end_offset)).is_none()
            && p::t!('try438_, p::gt(&p::t!('try438_, p::add(&p::t!('try438_, p::call_method(&zef_file, S::tell, Args::default())), &p::t!('try438_, p::attr(&zinfo, S::compress_size)))), &p::t!('try438_, p::attr(&zinfo, S::_end_offset)))))
        {
            if p::t!('try438_, p::eq(&p::t!('try438_, p::attr(&zinfo, S::_end_offset)), &p::t!('try438_, p::attr(&zinfo, S::header_offset))))
            {
                p::t!('try438_, p::weak::warnings::warn(Args::from([{ let mut s442_ = String::new(); s442_.push_str("Overlapped entries: "); p::t!('try438_, p::piece(&mut s442_, &p::t!('try438_, p::attr(&zinfo, S::orig_filename)), 'r', "")); s442_.push_str(" (possible zip bomb)"); Val::str(s442_) }]).with(S::skip_file_prefixes, Val::tuple([p::t!('try438_, p::call_method(&__k(71), S::dirname, Args::from([__k(163)])))]))));
            } else {
                {
                    let e = p::raised(
                        p::t!('try438_, p::call(&p::t!('try438_, __g(5)), Args::from([{ let mut s443_ = String::new(); s443_.push_str("Overlapped entries: "); p::t!('try438_, p::piece(&mut s443_, &p::t!('try438_, p::attr(&zinfo, S::orig_filename)), 'r', "")); s443_.push_str(" (possible zip bomb)"); Val::str(s443_) }]))),
                    );
                    break 'try438_ Err(e);
                }
            }
        }
        is_encrypted =
            p::t!('try438_, p::bitand(&p::t!('try438_, p::attr(&zinfo, S::flag_bits)), &p::t!('try438_, __g(56))));
        if p::t!('try438_, p::truthy(&is_encrypted)) {
            if !p::t!('try438_, p::truthy(&pwd)) {
                pwd = p::t!('try438_, p::attr(&self_, S::pwd));
            }
            if (p::t!('try438_, p::truthy(&pwd)) && !p::is_a(&pwd, T::Bytes)) {
                {
                    let e = p::raised(
                        p::t!('try438_, p::construct(T::TypeError, Args::from([p::t!('try438_, p::modulo(&__k(151), &p::t!('try438_, p::attr(&Val::Class(p::class_of(&pwd)), S::__name__))))]))),
                    );
                    break 'try438_ Err(e);
                }
            }
            if !p::t!('try438_, p::truthy(&pwd)) {
                {
                    let e = p::raised(
                        p::t!('try438_, p::construct(T::RuntimeError, Args::from([p::t!('try438_, p::modulo(&__k(164), &name))]))),
                    );
                    break 'try438_ Err(e);
                }
            }
        } else {
            pwd = Val::None;
        }
        return Ok(
            p::t!('try438_, p::call(&p::t!('try438_, __g(102)), Args::from([zef_file.clone(), mode.clone(), zinfo.clone(), pwd.clone(), Val::Bool(true)]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r439_ {
        Ok(()) => {}
        Err(e440_) => {
            p::call_method(&zef_file, S::close, Args::default())?;
            return Err(e440_.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_open_432__v(a: &mut [Val]) -> R {
    ZipFile_open_432(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static ZipFile_open_432__D: p::FnDef = p::FnDef {
    name: "open",
    qualname: "ZipFile.open",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::pwd, p::Kind::Normal),
        (S::force_zip64, p::Kind::KeywordOnly),
    ],
};
pub fn ZipFile__open_to_write_444(mut self_: Val, mut zinfo: Val, mut force_zip64: Val) -> R {
    let mut zip64 = Val::Unbound;
    if (p::truthy(&force_zip64)? && !p::truthy(&p::attr(&self_, S::_allowZip64)?)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(165)]))?);
            return Err(e);
        }
    }
    if p::truthy(&p::attr(&self_, S::_writing)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(166)]))?);
            return Err(e);
        }
    }
    let t445_ = Val::Int(0i64);
    p::set_attr(&zinfo, S::compress_size, t445_)?;
    let t446_ = Val::Int(0i64);
    p::set_attr(&zinfo, S::CRC, t446_)?;
    let t447_ = Val::Int(0i64);
    p::set_attr(&zinfo, S::flag_bits, t447_)?;
    if p::eq(&p::attr(&zinfo, S::compress_type)?, &__g(15)?)? {
        let t448_ = zinfo.clone();
        let t449_ = p::attr(&t448_, S::flag_bits)?;
        let t449_ = p::inplace(p::Op::Or, &t449_, &__g(57)?)?;
        p::set_attr(&t448_, S::flag_bits, t449_)?;
    }
    if !p::truthy(&p::attr(&self_, S::_seekable)?)? {
        let t450_ = zinfo.clone();
        let t451_ = p::attr(&t450_, S::flag_bits)?;
        let t451_ = p::inplace(p::Op::Or, &t451_, &__g(58)?)?;
        p::set_attr(&t450_, S::flag_bits, t451_)?;
    }
    if !p::truthy(&p::attr(&zinfo, S::external_attr)?)? {
        let t452_ = Val::Int(25165824i64);
        p::set_attr(&zinfo, S::external_attr, t452_)?;
    }
    zip64 = {
        let t453_ = force_zip64.clone();
        if !p::truthy(&t453_)? { p::gt_v(&p::mul(&p::attr(&zinfo, S::file_size)?, 1.05f64)?, &__g(9)?)? } else { t453_ }
    };
    if (!p::truthy(&p::attr(&self_, S::_allowZip64)?)? && p::truthy(&zip64)?) {
        {
            let e = p::raised(p::call(&__g(6)?, Args::from([__k(167)]))?);
            return Err(e);
        }
    }
    if p::truthy(&p::attr(&self_, S::_seekable)?)? {
        p::call_method(&p::attr(&self_, S::fp)?, S::seek, Args::from([p::attr(&self_, S::start_dir)?]))?;
    }
    let t454_ = p::call_method(&p::attr(&self_, S::fp)?, S::tell, Args::default())?;
    p::set_attr(&zinfo, S::header_offset, t454_)?;
    p::call_method(&self_, S::_writecheck, Args::from([zinfo.clone()]))?;
    let t455_ = Val::Bool(true);
    p::set_attr(&self_, S::_didModify, t455_)?;
    p::call_method(
        &p::attr(&self_, S::fp)?,
        S::write,
        Args::from([p::call_method(&zinfo, S::FileHeader, Args::from([zip64.clone()]))?]),
    )?;
    let t456_ = Val::Bool(true);
    p::set_attr(&self_, S::_writing, t456_)?;
    return Ok(p::call(&__g(103)?, Args::from([self_.clone(), zinfo.clone(), zip64.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__open_to_write_444__v(a: &mut [Val]) -> R {
    ZipFile__open_to_write_444(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipFile__open_to_write_444__D: p::FnDef = p::FnDef {
    name: "_open_to_write",
    qualname: "ZipFile._open_to_write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::zinfo, p::Kind::Normal), (S::force_zip64, p::Kind::Normal)],
};
pub fn ZipFile_extract_457(mut self_: Val, mut member: Val, mut path: Val, mut pwd: Val) -> R {
    if path.is_none() {
        path = p::os::getcwd(Args::default())?;
    } else {
        path = p::os::fspath(Args::from([path.clone()]))?;
    }
    return Ok(p::call_method(&self_, S::_extract_member, Args::from([member.clone(), path.clone(), pwd.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_extract_457__v(a: &mut [Val]) -> R {
    ZipFile_extract_457(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ZipFile_extract_457__D: p::FnDef = p::FnDef {
    name: "extract",
    qualname: "ZipFile.extract",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::member, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::pwd, p::Kind::Normal),
    ],
};
pub fn ZipFile_extractall_458(mut self_: Val, mut path: Val, mut members: Val, mut pwd: Val) -> R {
    let mut zipinfo = Val::Unbound;
    if members.is_none() {
        members = p::call_method(&self_, S::namelist, Args::default())?;
    }
    if path.is_none() {
        path = p::os::getcwd(Args::default())?;
    } else {
        path = p::os::fspath(Args::from([path.clone()]))?;
    }
    let mut it459_ = p::iter(&members)?;
    'l461_: while let Some(t460_) = it459_.next()? {
        zipinfo = t460_;
        p::call_method(&self_, S::_extract_member, Args::from([zipinfo.clone(), path.clone(), pwd.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_extractall_458__v(a: &mut [Val]) -> R {
    ZipFile_extractall_458(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ZipFile_extractall_458__D: p::FnDef = p::FnDef {
    name: "extractall",
    qualname: "ZipFile.extractall",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::members, p::Kind::Normal),
        (S::pwd, p::Kind::Normal),
    ],
};
static ZipFile__sanitize_windows_name_genexpr_464__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "ZipFile._sanitize_windows_name.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn ZipFile__sanitize_windows_name_462(mut cls: Val, mut arcname: Val, mut pathsep: Val) -> R {
    let mut table = Val::Unbound;
    let mut illegal = Val::Unbound;
    table = p::attr(&cls, S::_windows_illegal_name_trans_table)?;
    if !p::truthy(&table)? {
        illegal = __k(168);
        table = p::call_method(
            &__k(169),
            S::maketrans,
            Args::from([illegal.clone(), p::mul(&__k(170), p::len(&illegal)?)?]),
        )?;
        let t463_ = table.clone();
        p::set_attr(&cls, S::_windows_illegal_name_trans_table, t463_)?;
    }
    arcname = p::call_method(&arcname, S::translate, Args::from([table.clone()]))?;
    arcname = p::call1(
        &{
            p::Func::closure(
                &ZipFile__sanitize_windows_name_genexpr_464__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut arg0__ = std::mem::take(&mut a__[0]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut x = Val::Unbound;
                        let mut it465_ = p::iter(&arg0__)?;
                        'l467_: while let Some(t466_) = it465_.next()? {
                            x = t466_;
                            y__.give(p::call_method(&x, S::rstrip, Args::from([__k(171)]))?).await?;
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        },
        p::builtins::iter_value(&p::call_method(&arcname, S::split, Args::from([pathsep.clone()]))?)?,
    )?;
    arcname = p::call_method(
        &pathsep,
        S::join,
        Args::from([Val::list({
            let mut v468_: Vec<Val> = vec![];
            let mut it469_ = p::iter(&arcname)?;
            while let Some(t470_) = it469_.next()? {
                let mut x = Val::Unbound;
                x = t470_;
                if !p::truthy(&x)? {
                    continue;
                }
                v468_.push(x.clone());
            }
            v468_
        })]),
    )?;
    return Ok(arcname.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__sanitize_windows_name_462__v(a: &mut [Val]) -> R {
    ZipFile__sanitize_windows_name_462(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipFile__sanitize_windows_name_462__D: p::FnDef = p::FnDef {
    name: "_sanitize_windows_name",
    qualname: "ZipFile._sanitize_windows_name",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::arcname, p::Kind::Normal), (S::pathsep, p::Kind::Normal)],
};
pub fn ZipFile__extract_member_471(mut self_: Val, mut member: Val, mut targetpath: Val, mut pwd: Val) -> R {
    let mut arcname = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let mut invalid_path_parts = Val::Unbound;
    let mut arcname2 = Val::Unbound;
    let mut upperdirs = Val::Unbound;
    let mut source = Val::Unbound;
    let mut target = Val::Unbound;
    if !p::isinstance(&member, &__g(95)?)? {
        member = p::call_method(&self_, S::getinfo, Args::from([member.clone()]))?;
    }
    arcname = p::attr(&member, S::filename)?;
    if !p::eq_str(&p::attr(&__k(71), S::sep)?, "/")? {
        arcname = p::call_method(&arcname, S::replace, Args::from([__k(38), p::attr(&__k(71), S::sep)?]))?;
    }
    if (p::truthy(&p::attr(&__k(71), S::altsep)?)? && !p::eq_str(&p::attr(&__k(71), S::altsep)?, "/")?) {
        arcname = p::call_method(
            &arcname,
            S::replace,
            Args::from([p::attr(&__k(71), S::altsep)?, p::attr(&__k(71), S::sep)?]),
        )?;
    }
    let t472_ = p::call_method(&__k(71), S::splitroot, Args::from([arcname.clone()]))?;
    let [t473_, t474_, t475_] = p::unpack::<3>(&t472_)?;
    drive = t473_;
    root = t474_;
    arcname = t475_;
    if (p::truthy(&p::attr(&self_, S::_ignore_invalid_names)?)? && (p::truthy(&drive)? || p::truthy(&root)?)) {
        return Ok(Val::None);
    }
    if (p::truthy(&p::attr(&self_, S::_ignore_invalid_names)?)?
        && p::contains(
            &p::call_method(&arcname, S::split, Args::from([p::attr(&__k(71), S::sep)?]))?,
            &p::attr(&__k(71), S::pardir)?,
        )?)
    {
        return Ok(Val::None);
    }
    invalid_path_parts = Val::tuple([__k(172), p::attr(&__k(71), S::curdir)?, p::attr(&__k(71), S::pardir)?]);
    arcname = p::call_method(
        &p::attr(&__k(71), S::sep)?,
        S::join,
        Args::from([Val::list({
            let mut v476_: Vec<Val> = vec![];
            let mut it477_ = p::iter(&p::call_method(&arcname, S::split, Args::from([p::attr(&__k(71), S::sep)?]))?)?;
            while let Some(t478_) = it477_.next()? {
                let mut x = Val::Unbound;
                x = t478_;
                if !!p::contains(&invalid_path_parts, &x)? {
                    continue;
                }
                v476_.push(x.clone());
            }
            v476_
        })]),
    )?;
    if p::eq_str(&p::attr(&__k(71), S::sep)?, "\\")? {
        arcname2 = p::call_method(
            &self_,
            S::_sanitize_windows_name,
            Args::from([arcname.clone(), p::attr(&__k(71), S::sep)?]),
        )?;
        if (p::truthy(&p::attr(&self_, S::_ignore_invalid_names)?)? && p::ne(&arcname2, &arcname)?) {
            return Ok(Val::None);
        }
        arcname = arcname2.clone();
    }
    if (!p::truthy(&arcname)? && !p::truthy(&p::call_method(&member, S::is_dir, Args::default())?)?) {
        if p::truthy(&p::attr(&self_, S::_ignore_invalid_names)?)? {
            return Ok(Val::None);
        }
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(173)]))?);
            return Err(e);
        }
    }
    targetpath = p::call_method(&__k(71), S::join, Args::from([targetpath.clone(), arcname.clone()]))?;
    targetpath = p::call_method(&__k(71), S::normpath, Args::from([targetpath.clone()]))?;
    upperdirs = p::call_method(&__k(71), S::dirname, Args::from([targetpath.clone()]))?;
    if (p::truthy(&upperdirs)? && !p::truthy(&p::call_method(&__k(71), S::exists, Args::from([upperdirs.clone()]))?)?) {
        p::os::makedirs(Args::from([upperdirs.clone()]))?;
    }
    if p::truthy(&p::call_method(&member, S::is_dir, Args::default())?)? {
        if !p::truthy(&p::call_method(&__k(71), S::isdir, Args::from([targetpath.clone()]))?)? {
            p::os::mkdir(Args::from([targetpath.clone()]))?;
        }
        return Ok(targetpath.clone());
    }
    let cm479_ = p::call_method(&self_, S::open, Args::from([member.clone()]).with(S::pwd, pwd.clone()))?;
    let t482_ = p::enter(&cm479_)?;
    let f481_ = 'fin480_: {
        source = t482_;
        let cm483_ = p::f!('fin480_, p::call(&__k(29), Args::from([targetpath.clone(), __k(131)])));
        let t486_ = p::f!('fin480_, p::enter(&cm483_));
        let f485_ = 'fin484_: {
            target = t486_;
            p::f!('fin484_, crate::shutil::copyfileobj(source.clone(), target.clone(), Val::Int(0i64)));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::f!('fin480_, p::leave(&cm483_, f485_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'fin480_ p::Flow::Raise(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm479_, f481_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    return Ok(targetpath.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__extract_member_471__v(a: &mut [Val]) -> R {
    ZipFile__extract_member_471(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ZipFile__extract_member_471__D: p::FnDef = p::FnDef {
    name: "_extract_member",
    qualname: "ZipFile._extract_member",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::member, p::Kind::Normal),
        (S::targetpath, p::Kind::Normal),
        (S::pwd, p::Kind::Normal),
    ],
};
pub fn ZipFile__writecheck_487(mut self_: Val, mut zinfo: Val) -> R {
    let mut requires_zip64 = Val::Unbound;
    if p::contains(&p::attr(&self_, S::NameToInfo)?, &p::attr(&zinfo, S::filename)?)? {
        p::weak::warnings::warn(
            Args::from([p::modulo(&__k(174), &p::attr(&zinfo, S::filename)?)?]).with(S::stacklevel, Val::Int(3i64)),
        )?;
    }
    if !p::contains(&__k(175), &p::attr(&self_, S::mode)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(176)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&p::attr(&self_, S::fp)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(177)]))?);
            return Err(e);
        }
    }
    _check_compression(p::attr(&zinfo, S::compress_type)?)?;
    if !p::truthy(&p::attr(&self_, S::_allowZip64)?)? {
        requires_zip64 = Val::None;
        if p::ge(p::len(&p::attr(&self_, S::filelist)?)?, &__g(10)?)? {
            requires_zip64 = __k(178);
        } else {
            if p::gt(&p::attr(&zinfo, S::file_size)?, &__g(9)?)? {
                requires_zip64 = __k(179);
            } else {
                if p::gt(&p::attr(&zinfo, S::header_offset)?, &__g(9)?)? {
                    requires_zip64 = __k(180);
                }
            }
        }
        if p::truthy(&requires_zip64)? {
            {
                let e = p::raised(p::call(&__g(6)?, Args::from([p::add(&requires_zip64, &__k(181))?]))?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__writecheck_487__v(a: &mut [Val]) -> R {
    ZipFile__writecheck_487(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile__writecheck_487__D: p::FnDef = p::FnDef {
    name: "_writecheck",
    qualname: "ZipFile._writecheck",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::zinfo, p::Kind::Normal)],
};
pub fn ZipFile_write_488(
    mut self_: Val,
    mut filename: Val,
    mut arcname: Val,
    mut compress_type: Val,
    mut compresslevel: Val,
) -> R {
    let mut zinfo = Val::Unbound;
    let mut src = Val::Unbound;
    let mut dest = Val::Unbound;
    if !p::truthy(&p::attr(&self_, S::fp)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(182)]))?);
            return Err(e);
        }
    }
    if p::truthy(&p::attr(&self_, S::_writing)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(183)]))?);
            return Err(e);
        }
    }
    zinfo = p::call_method(
        &__g(95)?,
        S::from_file,
        Args::from([filename.clone(), arcname.clone()])
            .with(S::strict_timestamps, p::attr(&self_, S::_strict_timestamps)?),
    )?;
    if p::truthy(&p::call_method(&zinfo, S::is_dir, Args::default())?)? {
        let t489_ = Val::Int(0i64);
        p::set_attr(&zinfo, S::compress_size, t489_)?;
        let t490_ = Val::Int(0i64);
        p::set_attr(&zinfo, S::CRC, t490_)?;
        p::call_method(&self_, S::mkdir, Args::from([zinfo.clone()]))?;
    } else {
        if !compress_type.is_none() {
            let t491_ = compress_type.clone();
            p::set_attr(&zinfo, S::compress_type, t491_)?;
        } else {
            let t492_ = p::attr(&self_, S::compression)?;
            p::set_attr(&zinfo, S::compress_type, t492_)?;
        }
        if !compresslevel.is_none() {
            let t493_ = compresslevel.clone();
            p::set_attr(&zinfo, S::_compresslevel, t493_)?;
        } else {
            let t494_ = p::attr(&self_, S::compresslevel)?;
            p::set_attr(&zinfo, S::_compresslevel, t494_)?;
        }
        let cm495_ = p::call(&__k(29), Args::from([filename.clone(), __k(30)]))?;
        let t498_ = p::enter(&cm495_)?;
        let f497_ = 'fin496_: {
            src = t498_;
            let cm499_ = p::f!('fin496_, p::call_method(&self_, S::open, Args::from([zinfo.clone(), __k(125)])));
            let t502_ = p::f!('fin496_, p::enter(&cm499_));
            let f501_ = 'fin500_: {
                dest = t502_;
                p::f!('fin500_, crate::shutil::copyfileobj(src.clone(), dest.clone(), Val::Int(8192i64)));
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::f!('fin496_, p::leave(&cm499_, f501_)) {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'fin496_ p::Flow::Raise(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::leave(&cm495_, f497_)? {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile_write_488__v(a: &mut [Val]) -> R {
    ZipFile_write_488(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static ZipFile_write_488__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "ZipFile.write",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::arcname, p::Kind::Normal),
        (S::compress_type, p::Kind::Normal),
        (S::compresslevel, p::Kind::Normal),
    ],
};
pub fn ZipFile_writestr_503(
    mut self_: Val,
    mut zinfo_or_arcname: Val,
    mut data: Val,
    mut compress_type: Val,
    mut compresslevel: Val,
) -> R {
    let mut zinfo = Val::Unbound;
    let mut dest = Val::Unbound;
    if p::is_a(&data, T::Str) {
        data = p::call_method(&data, S::encode, Args::from([__k(56)]))?;
    }
    if !p::isinstance(&zinfo_or_arcname, &__g(95)?)? {
        zinfo = p::call(
            &__g(95)?,
            Args::default().with(S::filename, zinfo_or_arcname.clone()).with(
                S::date_time,
                p::slice(
                    &p::time::localtime(Args::from([p::time::time(Args::default())?]))?,
                    &Val::None,
                    &Val::Int(6i64),
                    &Val::None,
                )?,
            ),
        )?;
        let t504_ = p::attr(&self_, S::compression)?;
        p::set_attr(&zinfo, S::compress_type, t504_)?;
        let t505_ = p::attr(&self_, S::compresslevel)?;
        p::set_attr(&zinfo, S::_compresslevel, t505_)?;
        if p::truthy(&p::call_method(&p::attr(&zinfo, S::filename)?, S::endswith, Args::from([__k(38)]))?)? {
            let t506_ = Val::Int(1107099648i64);
            p::set_attr(&zinfo, S::external_attr, t506_)?;
            let t507_ = zinfo.clone();
            let t508_ = p::attr(&t507_, S::external_attr)?;
            let t508_ = p::inplace(p::Op::Or, &t508_, 16i64)?;
            p::set_attr(&t507_, S::external_attr, t508_)?;
        } else {
            let t509_ = Val::Int(25165824i64);
            p::set_attr(&zinfo, S::external_attr, t509_)?;
        }
    } else {
        zinfo = zinfo_or_arcname.clone();
    }
    if !p::truthy(&p::attr(&self_, S::fp)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(182)]))?);
            return Err(e);
        }
    }
    if p::truthy(&p::attr(&self_, S::_writing)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(184)]))?);
            return Err(e);
        }
    }
    if !compress_type.is_none() {
        let t510_ = compress_type.clone();
        p::set_attr(&zinfo, S::compress_type, t510_)?;
    }
    if !compresslevel.is_none() {
        let t511_ = compresslevel.clone();
        p::set_attr(&zinfo, S::_compresslevel, t511_)?;
    }
    let t512_ = Val::Int(p::len(&data)?);
    p::set_attr(&zinfo, S::file_size, t512_)?;
    let cm513_ = p::attr(&self_, S::_lock)?;
    p::enter(&cm513_)?;
    let f515_ = 'fin514_: {
        let cm516_ =
            p::f!('fin514_, p::call_method(&self_, S::open, Args::from([zinfo.clone()]).with(S::mode, __k(125))));
        let t519_ = p::f!('fin514_, p::enter(&cm516_));
        let f518_ = 'fin517_: {
            dest = t519_;
            p::f!('fin517_, p::call_method(&dest, S::write, Args::from([data.clone()])));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::f!('fin514_, p::leave(&cm516_, f518_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'fin514_ p::Flow::Raise(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm513_, f515_)? {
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
fn ZipFile_writestr_503__v(a: &mut [Val]) -> R {
    ZipFile_writestr_503(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static ZipFile_writestr_503__D: p::FnDef = p::FnDef {
    name: "writestr",
    qualname: "ZipFile.writestr",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::zinfo_or_arcname, p::Kind::Normal),
        (S::data, p::Kind::Normal),
        (S::compress_type, p::Kind::Normal),
        (S::compresslevel, p::Kind::Normal),
    ],
};
pub fn ZipFile_mkdir_520(mut self_: Val, mut zinfo_or_directory_name: Val, mut mode: Val) -> R {
    let mut zinfo = Val::Unbound;
    let mut directory_name = Val::Unbound;
    if p::isinstance(&zinfo_or_directory_name, &__g(95)?)? {
        zinfo = zinfo_or_directory_name.clone();
        if !p::truthy(&p::call_method(&zinfo, S::is_dir, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(185)]))?);
                return Err(e);
            }
        }
    } else {
        if p::is_a(&zinfo_or_directory_name, T::Str) {
            directory_name = zinfo_or_directory_name.clone();
            if !p::truthy(&p::call_method(&directory_name, S::endswith, Args::from([__k(38)]))?)? {
                p::augment(p::Op::Add, __k(38), &mut directory_name)?;
            }
            zinfo = p::call(&__g(95)?, Args::from([directory_name.clone()]))?;
            let t521_ = Val::Int(0i64);
            p::set_attr(&zinfo, S::compress_size, t521_)?;
            let t522_ = Val::Int(0i64);
            p::set_attr(&zinfo, S::CRC, t522_)?;
            let t523_ = p::shl(&p::bitand(&p::bitor(16384i64, &mode)?, 65535i64)?, 16i64)?;
            p::set_attr(&zinfo, S::external_attr, t523_)?;
            let t524_ = Val::Int(0i64);
            p::set_attr(&zinfo, S::file_size, t524_)?;
            let t525_ = zinfo.clone();
            let t526_ = p::attr(&t525_, S::external_attr)?;
            let t526_ = p::inplace(p::Op::Or, &t526_, 16i64)?;
            p::set_attr(&t525_, S::external_attr, t526_)?;
        } else {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(186)]))?);
                return Err(e);
            }
        }
    }
    let cm527_ = p::attr(&self_, S::_lock)?;
    p::enter(&cm527_)?;
    let f529_ = 'fin528_: {
        if p::f!('fin528_, p::truthy(&p::f!('fin528_, p::attr(&self_, S::_seekable)))) {
            p::f!('fin528_, p::call_method(&p::f!('fin528_, p::attr(&self_, S::fp)), S::seek, Args::from([p::f!('fin528_, p::attr(&self_, S::start_dir))])));
        }
        let t530_ = p::f!('fin528_, p::call_method(&p::f!('fin528_, p::attr(&self_, S::fp)), S::tell, Args::default()));
        p::f!('fin528_, p::set_attr(&zinfo, S::header_offset, t530_));
        if p::f!('fin528_, p::eq(&p::f!('fin528_, p::attr(&zinfo, S::compress_type)), &p::f!('fin528_, __g(15)))) {
            let t531_ = zinfo.clone();
            let t532_ = p::f!('fin528_, p::attr(&t531_, S::flag_bits));
            let t532_ = p::f!('fin528_, p::inplace(p::Op::Or, &t532_, &p::f!('fin528_, __g(57))));
            p::f!('fin528_, p::set_attr(&t531_, S::flag_bits, t532_));
        }
        p::f!('fin528_, p::call_method(&self_, S::_writecheck, Args::from([zinfo.clone()])));
        let t533_ = Val::Bool(true);
        p::f!('fin528_, p::set_attr(&self_, S::_didModify, t533_));
        p::f!('fin528_, p::call_method(&p::f!('fin528_, p::attr(&self_, S::filelist)), S::append, Args::from([zinfo.clone()])));
        let t534_ = zinfo.clone();
        p::f!('fin528_, p::setitem(&p::f!('fin528_, p::attr(&self_, S::NameToInfo)), &p::f!('fin528_, p::attr(&zinfo, S::filename)), t534_));
        p::f!('fin528_, p::call_method(&p::f!('fin528_, p::attr(&self_, S::fp)), S::write, Args::from([p::f!('fin528_, p::call_method(&zinfo, S::FileHeader, Args::from([Val::Bool(false)])))])));
        let t535_ = p::f!('fin528_, p::call_method(&p::f!('fin528_, p::attr(&self_, S::fp)), S::tell, Args::default()));
        p::f!('fin528_, p::set_attr(&self_, S::start_dir, t535_));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm527_, f529_)? {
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
fn ZipFile_mkdir_520__v(a: &mut [Val]) -> R {
    ZipFile_mkdir_520(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ZipFile_mkdir_520__D: p::FnDef = p::FnDef {
    name: "mkdir",
    qualname: "ZipFile.mkdir",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::zinfo_or_directory_name, p::Kind::Normal), (S::mode, p::Kind::Normal)],
};
pub fn ZipFile___del___536(mut self_: Val) -> R {
    p::call_method(&self_, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile___del___536__v(a: &mut [Val]) -> R {
    ZipFile___del___536(std::mem::take(&mut a[0]))
}
static ZipFile___del___536__D: p::FnDef =
    p::FnDef { name: "__del__", qualname: "ZipFile.__del__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile_close_537(mut self_: Val) -> R {
    let mut fp = Val::Unbound;
    if p::attr(&self_, S::fp)?.is_none() {
        return Ok(Val::None);
    }
    if p::truthy(&p::attr(&self_, S::_writing)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(187)]))?);
            return Err(e);
        }
    }
    let f539_ = 'fin538_: {
        if (p::f!('fin538_, p::contains(&__k(175), &p::f!('fin538_, p::attr(&self_, S::mode))))
            && p::f!('fin538_, p::truthy(&p::f!('fin538_, p::attr(&self_, S::_didModify)))))
        {
            let cm540_ = p::f!('fin538_, p::attr(&self_, S::_lock));
            p::f!('fin538_, p::enter(&cm540_));
            let f542_ = 'fin541_: {
                if p::f!('fin541_, p::truthy(&p::f!('fin541_, p::attr(&self_, S::_seekable)))) {
                    p::f!('fin541_, p::call_method(&p::f!('fin541_, p::attr(&self_, S::fp)), S::seek, Args::from([p::f!('fin541_, p::attr(&self_, S::start_dir))])));
                }
                p::f!('fin541_, p::call_method(&self_, S::_write_end_record, Args::default()));
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::f!('fin538_, p::leave(&cm540_, f542_)) {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'fin538_ p::Flow::Raise(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    fp = p::attr(&self_, S::fp)?;
    let t543_ = Val::None;
    p::set_attr(&self_, S::fp, t543_)?;
    p::call_method(&self_, S::_fpclose, Args::from([fp.clone()]))?;
    match f539_ {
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
fn ZipFile_close_537__v(a: &mut [Val]) -> R {
    ZipFile_close_537(std::mem::take(&mut a[0]))
}
static ZipFile_close_537__D: p::FnDef =
    p::FnDef { name: "close", qualname: "ZipFile.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ZipFile__write_end_record_544(mut self_: Val) -> R {
    let mut zinfo = Val::Unbound;
    let mut dt = Val::Unbound;
    let mut dosdate = Val::Unbound;
    let mut dostime = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut file_size = Val::Unbound;
    let mut compress_size = Val::Unbound;
    let mut header_offset = Val::Unbound;
    let mut extra_data = Val::Unbound;
    let mut min_version = Val::Unbound;
    let mut extract_version = Val::Unbound;
    let mut create_version = Val::Unbound;
    let mut filename = Val::Unbound;
    let mut flag_bits = Val::Unbound;
    let mut centdir = Val::Unbound;
    let mut pos2 = Val::Unbound;
    let mut centDirCount = Val::Unbound;
    let mut centDirSize = Val::Unbound;
    let mut centDirOffset = Val::Unbound;
    let mut requires_zip64 = Val::Unbound;
    let mut zip64endrec = Val::Unbound;
    let mut zip64locrec = Val::Unbound;
    let mut endrec = Val::Unbound;
    let mut it545_ = p::iter(&p::attr(&self_, S::filelist)?)?;
    'l547_: while let Some(t546_) = it545_.next()? {
        zinfo = t546_;
        dt = p::attr(&zinfo, S::date_time)?;
        dosdate = p::bitor(
            &p::bitor(&p::shl(&p::sub(&p::at(&dt, 0i64)?, 1980i64)?, 9i64)?, &p::shl(&p::at(&dt, 1i64)?, 5i64)?)?,
            &p::at(&dt, 2i64)?,
        )?;
        dostime = p::bitor(
            &p::bitor(&p::shl(&p::at(&dt, 3i64)?, 11i64)?, &p::shl(&p::at(&dt, 4i64)?, 5i64)?)?,
            &p::floordiv(&p::at(&dt, 5i64)?, 2i64)?,
        )?;
        extra = Val::list(vec![]);
        if (p::gt(&p::attr(&zinfo, S::file_size)?, &__g(9)?)? || p::gt(&p::attr(&zinfo, S::compress_size)?, &__g(9)?)?)
        {
            p::call_method(&extra, S::append, Args::from([p::attr(&zinfo, S::file_size)?]))?;
            p::call_method(&extra, S::append, Args::from([p::attr(&zinfo, S::compress_size)?]))?;
            file_size = Val::Int(4294967295i64);
            compress_size = Val::Int(4294967295i64);
        } else {
            file_size = p::attr(&zinfo, S::file_size)?;
            compress_size = p::attr(&zinfo, S::compress_size)?;
        }
        if p::gt(&p::attr(&zinfo, S::header_offset)?, &__g(9)?)? {
            p::call_method(&extra, S::append, Args::from([p::attr(&zinfo, S::header_offset)?]))?;
            header_offset = Val::Int(4294967295i64);
        } else {
            header_offset = p::attr(&zinfo, S::header_offset)?;
        }
        extra_data = p::attr(&zinfo, S::extra)?;
        min_version = Val::Int(0i64);
        if p::truthy(&extra)? {
            extra_data = _strip_extra(extra_data.clone(), __k(188))?;
            extra_data = p::add(
                &p::structs::pack({
                    let mut a548_ = Args::default();
                    a548_.push(p::add(&__k(27), &p::mul(&__k(189), p::len(&extra)?)?)?);
                    a548_.push(Val::Int(1i64));
                    a548_.push(p::mul(8i64, p::len(&extra)?)?);
                    a548_.extend(&extra)?;
                    a548_
                })?,
                &extra_data,
            )?;
            min_version = __g(17)?;
        }
        if p::eq(&p::attr(&zinfo, S::compress_type)?, &__g(14)?)? {
            min_version = p::builtins::max2(__g(18)?, min_version.clone())?;
        } else {
            if p::eq(&p::attr(&zinfo, S::compress_type)?, &__g(15)?)? {
                min_version = p::builtins::max2(__g(19)?, min_version.clone())?;
            }
        }
        extract_version = p::builtins::max2(min_version.clone(), p::attr(&zinfo, S::extract_version)?)?;
        create_version = p::builtins::max2(min_version.clone(), p::attr(&zinfo, S::create_version)?)?;
        let t549_ = p::call_method(&zinfo, S::_encodeFilenameFlags, Args::default())?;
        let [t550_, t551_] = p::unpack::<2>(&t549_)?;
        filename = t550_;
        flag_bits = t551_;
        centdir = p::structs::pack(Args::from([
            __g(34)?,
            __g(35)?,
            create_version.clone(),
            p::attr(&zinfo, S::create_system)?,
            extract_version.clone(),
            p::attr(&zinfo, S::reserved)?,
            flag_bits.clone(),
            p::attr(&zinfo, S::compress_type)?,
            dostime.clone(),
            dosdate.clone(),
            p::attr(&zinfo, S::CRC)?,
            compress_size.clone(),
            file_size.clone(),
            Val::Int(p::len(&filename)?),
            Val::Int(p::len(&extra_data)?),
            Val::Int(p::len(&p::attr(&zinfo, S::comment)?)?),
            Val::Int(0i64),
            p::attr(&zinfo, S::internal_attr)?,
            p::attr(&zinfo, S::external_attr)?,
            header_offset.clone(),
        ]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([centdir.clone()]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([filename.clone()]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([extra_data.clone()]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([p::attr(&zinfo, S::comment)?]))?;
    }
    pos2 = p::call_method(&p::attr(&self_, S::fp)?, S::tell, Args::default())?;
    centDirCount = Val::Int(p::len(&p::attr(&self_, S::filelist)?)?);
    centDirSize = p::sub(&pos2, &p::attr(&self_, S::start_dir)?)?;
    centDirOffset = p::attr(&self_, S::start_dir)?;
    requires_zip64 = Val::None;
    if p::gt(&centDirCount, &__g(10)?)? {
        requires_zip64 = __k(178);
    } else {
        if p::gt(&centDirOffset, &__g(9)?)? {
            requires_zip64 = __k(190);
        } else {
            if p::gt(&centDirSize, &__g(9)?)? {
                requires_zip64 = __k(191);
            }
        }
    }
    if p::truthy(&requires_zip64)? {
        if !p::truthy(&p::attr(&self_, S::_allowZip64)?)? {
            {
                let e = p::raised(p::call(&__g(6)?, Args::from([p::add(&requires_zip64, &__k(181))?]))?);
                return Err(e);
            }
        }
        zip64endrec = p::structs::pack(Args::from([
            __g(80)?,
            __g(81)?,
            p::sub(&__g(82)?, 12i64)?,
            Val::Int(45i64),
            Val::Int(45i64),
            Val::Int(0i64),
            Val::Int(0i64),
            centDirCount.clone(),
            centDirCount.clone(),
            centDirSize.clone(),
            centDirOffset.clone(),
        ]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([zip64endrec.clone()]))?;
        zip64locrec = p::structs::pack(Args::from([__g(77)?, __g(78)?, Val::Int(0i64), pos2.clone(), Val::Int(1i64)]))?;
        p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([zip64locrec.clone()]))?;
        centDirCount = p::builtins::min2(centDirCount.clone(), Val::Int(65535i64))?;
        centDirSize = p::builtins::min2(centDirSize.clone(), Val::Int(4294967295i64))?;
        centDirOffset = p::builtins::min2(centDirOffset.clone(), Val::Int(4294967295i64))?;
    }
    endrec = p::structs::pack(Args::from([
        __g(21)?,
        __g(22)?,
        Val::Int(0i64),
        Val::Int(0i64),
        centDirCount.clone(),
        centDirCount.clone(),
        centDirSize.clone(),
        centDirOffset.clone(),
        Val::Int(p::len(&p::attr(&self_, S::_comment)?)?),
    ]))?;
    p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([endrec.clone()]))?;
    p::call_method(&p::attr(&self_, S::fp)?, S::write, Args::from([p::attr(&self_, S::_comment)?]))?;
    if p::eq_str(&p::attr(&self_, S::mode)?, "a")? {
        p::call_method(&p::attr(&self_, S::fp)?, S::truncate, Args::default())?;
    }
    p::call_method(&p::attr(&self_, S::fp)?, S::flush, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__write_end_record_544__v(a: &mut [Val]) -> R {
    ZipFile__write_end_record_544(std::mem::take(&mut a[0]))
}
static ZipFile__write_end_record_544__D: p::FnDef = p::FnDef {
    name: "_write_end_record",
    qualname: "ZipFile._write_end_record",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ZipFile__fpclose_552(mut self_: Val, mut fp: Val) -> R {
    if !p::gt(&p::attr(&self_, S::_fileRefCnt)?, 0i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    let t553_ = self_.clone();
    let t554_ = p::attr(&t553_, S::_fileRefCnt)?;
    let t554_ = p::inplace(p::Op::Sub, &t554_, 1i64)?;
    p::set_attr(&t553_, S::_fileRefCnt, t554_)?;
    if (!p::truthy(&p::attr(&self_, S::_fileRefCnt)?)? && !p::truthy(&p::attr(&self_, S::_filePassed)?)?) {
        p::call_method(&fp, S::close, Args::default())?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ZipFile__fpclose_552__v(a: &mut [Val]) -> R {
    ZipFile__fpclose_552(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ZipFile__fpclose_552__D: p::FnDef = p::FnDef {
    name: "_fpclose",
    qualname: "ZipFile._fpclose",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal)],
};
pub fn PyZipFile___init___555(
    mut self_: Val,
    mut file: Val,
    mut mode: Val,
    mut compression: Val,
    mut allowZip64: Val,
    mut optimize: Val,
) -> R {
    p::call_method(
        &__g(104)?,
        S::__init__,
        Args::from([self_.clone(), file.clone()])
            .with(S::mode, mode.clone())
            .with(S::compression, compression.clone())
            .with(S::allowZip64, allowZip64.clone()),
    )?;
    let t556_ = optimize.clone();
    p::set_attr(&self_, S::_optimize, t556_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PyZipFile___init___555__v(a: &mut [Val]) -> R {
    PyZipFile___init___555(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static PyZipFile___init___555__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "PyZipFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::compression, p::Kind::Normal),
        (S::allowZip64, p::Kind::Normal),
        (S::optimize, p::Kind::Normal),
    ],
};
pub fn PyZipFile_writepy_557(mut self_: Val, mut pathname: Val, mut basename: Val, mut filterfunc: Val) -> R {
    let mut label = Val::Unbound;
    let mut dir = Val::Unbound;
    let mut name = Val::Unbound;
    let mut initname = Val::Unbound;
    let mut fname = Val::Unbound;
    let mut arcname = Val::Unbound;
    let mut dirlist = Val::Unbound;
    let mut filename = Val::Unbound;
    let mut path = Val::Unbound;
    let mut root = Val::Unbound;
    let mut ext = Val::Unbound;
    pathname = p::os::fspath(Args::from([pathname.clone()]))?;
    if (p::truthy(&filterfunc)? && !p::truthy(&p::call(&filterfunc, Args::from([pathname.clone()]))?)?) {
        if p::truthy(&p::attr(&self_, S::debug)?)? {
            label = (if p::truthy(&p::call_method(&__k(71), S::isdir, Args::from([pathname.clone()]))?)? {
                __k(192)
            } else {
                __k(193)
            });
            p::builtins::print(Args::from([p::modulo(&__k(194), &Val::tuple([label.clone(), pathname.clone()]))?]))?;
        }
        return Ok(Val::None);
    }
    let t558_ = p::call_method(&__k(71), S::split, Args::from([pathname.clone()]))?;
    let [t559_, t560_] = p::unpack::<2>(&t558_)?;
    dir = t559_;
    name = t560_;
    if p::truthy(&p::call_method(&__k(71), S::isdir, Args::from([pathname.clone()]))?)? {
        initname = p::call_method(&__k(71), S::join, Args::from([pathname.clone(), __k(195)]))?;
        if p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([initname.clone()]))?)? {
            if p::truthy(&basename)? {
                basename = p::modulo(&__k(196), &Val::tuple([basename.clone(), name.clone()]))?;
            } else {
                basename = name.clone();
            }
            if p::truthy(&p::attr(&self_, S::debug)?)? {
                p::builtins::print(Args::from([__k(197), pathname.clone(), __k(198), basename.clone()]))?;
            }
            let t561_ = p::call_method(
                &self_,
                S::_get_codename,
                Args::from([p::slice(&initname, &Val::Int(0i64), &Val::Int((-3i64)), &Val::None)?, basename.clone()]),
            )?;
            let [t562_, t563_] = p::unpack::<2>(&t561_)?;
            fname = t562_;
            arcname = t563_;
            if p::truthy(&p::attr(&self_, S::debug)?)? {
                p::builtins::print(Args::from([__k(199), arcname.clone()]))?;
            }
            p::call_method(&self_, S::write, Args::from([fname.clone(), arcname.clone()]))?;
            dirlist = p::builtins::sorted(Args::from([p::os::listdir(Args::from([pathname.clone()]))?]))?;
            p::call_method(&dirlist, S::remove, Args::from([__k(195)]))?;
            let mut it564_ = p::iter(&dirlist)?;
            'l566_: while let Some(t565_) = it564_.next()? {
                filename = t565_;
                path = p::call_method(&__k(71), S::join, Args::from([pathname.clone(), filename.clone()]))?;
                let t567_ = p::call_method(&__k(71), S::splitext, Args::from([filename.clone()]))?;
                let [t568_, t569_] = p::unpack::<2>(&t567_)?;
                root = t568_;
                ext = t569_;
                if p::truthy(&p::call_method(&__k(71), S::isdir, Args::from([path.clone()]))?)? {
                    if p::truthy(&p::call_method(
                        &__k(71),
                        S::isfile,
                        Args::from([p::call_method(&__k(71), S::join, Args::from([path.clone(), __k(195)]))?]),
                    )?)? {
                        p::call_method(
                            &self_,
                            S::writepy,
                            Args::from([path.clone(), basename.clone()]).with(S::filterfunc, filterfunc.clone()),
                        )?;
                    }
                } else {
                    if p::eq_str(&ext, ".py")? {
                        if (p::truthy(&filterfunc)? && !p::truthy(&p::call(&filterfunc, Args::from([path.clone()]))?)?)
                        {
                            if p::truthy(&p::attr(&self_, S::debug)?)? {
                                p::builtins::print(Args::from([p::modulo(&__k(200), &path)?]))?;
                            }
                            continue 'l566_;
                        }
                        let t570_ = p::call_method(
                            &self_,
                            S::_get_codename,
                            Args::from([
                                p::slice(&path, &Val::Int(0i64), &Val::Int((-3i64)), &Val::None)?,
                                basename.clone(),
                            ]),
                        )?;
                        let [t571_, t572_] = p::unpack::<2>(&t570_)?;
                        fname = t571_;
                        arcname = t572_;
                        if p::truthy(&p::attr(&self_, S::debug)?)? {
                            p::builtins::print(Args::from([__k(199), arcname.clone()]))?;
                        }
                        p::call_method(&self_, S::write, Args::from([fname.clone(), arcname.clone()]))?;
                    }
                }
            }
        } else {
            if p::truthy(&p::attr(&self_, S::debug)?)? {
                p::builtins::print(Args::from([__k(201), pathname.clone()]))?;
            }
            let mut it573_ =
                p::iter(&p::builtins::sorted(Args::from([p::os::listdir(Args::from([pathname.clone()]))?]))?)?;
            'l575_: while let Some(t574_) = it573_.next()? {
                filename = t574_;
                path = p::call_method(&__k(71), S::join, Args::from([pathname.clone(), filename.clone()]))?;
                let t576_ = p::call_method(&__k(71), S::splitext, Args::from([filename.clone()]))?;
                let [t577_, t578_] = p::unpack::<2>(&t576_)?;
                root = t577_;
                ext = t578_;
                if p::eq_str(&ext, ".py")? {
                    if (p::truthy(&filterfunc)? && !p::truthy(&p::call(&filterfunc, Args::from([path.clone()]))?)?) {
                        if p::truthy(&p::attr(&self_, S::debug)?)? {
                            p::builtins::print(Args::from([p::modulo(&__k(200), &path)?]))?;
                        }
                        continue 'l575_;
                    }
                    let t579_ = p::call_method(
                        &self_,
                        S::_get_codename,
                        Args::from([
                            p::slice(&path, &Val::Int(0i64), &Val::Int((-3i64)), &Val::None)?,
                            basename.clone(),
                        ]),
                    )?;
                    let [t580_, t581_] = p::unpack::<2>(&t579_)?;
                    fname = t580_;
                    arcname = t581_;
                    if p::truthy(&p::attr(&self_, S::debug)?)? {
                        p::builtins::print(Args::from([__k(199), arcname.clone()]))?;
                    }
                    p::call_method(&self_, S::write, Args::from([fname.clone(), arcname.clone()]))?;
                }
            }
        }
    } else {
        if !p::eq_str(&p::slice(&pathname, &Val::Int((-3i64)), &Val::None, &Val::None)?, ".py")? {
            {
                let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(202)]))?);
                return Err(e);
            }
        }
        let t582_ = p::call_method(
            &self_,
            S::_get_codename,
            Args::from([p::slice(&pathname, &Val::Int(0i64), &Val::Int((-3i64)), &Val::None)?, basename.clone()]),
        )?;
        let [t583_, t584_] = p::unpack::<2>(&t582_)?;
        fname = t583_;
        arcname = t584_;
        if p::truthy(&p::attr(&self_, S::debug)?)? {
            p::builtins::print(Args::from([__k(203), arcname.clone()]))?;
        }
        p::call_method(&self_, S::write, Args::from([fname.clone(), arcname.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PyZipFile_writepy_557__v(a: &mut [Val]) -> R {
    PyZipFile_writepy_557(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static PyZipFile_writepy_557__D: p::FnDef = p::FnDef {
    name: "writepy",
    qualname: "PyZipFile.writepy",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::pathname, p::Kind::Normal),
        (S::basename, p::Kind::Normal),
        (S::filterfunc, p::Kind::Normal),
    ],
};
static PyZipFile__get_codename__compile_586__D: p::FnDef = p::FnDef {
    name: "_compile",
    qualname: "PyZipFile._get_codename.<locals>._compile",
    module: __NAME,
    params: &[(S::file, p::Kind::Normal), (S::optimize, p::Kind::Normal)],
};
pub fn PyZipFile__get_codename_585(mut self_: Val, mut pathname: Val, mut basename: Val) -> R {
    let mut _compile = Val::Unbound;
    let mut file_py = Val::Unbound;
    let mut file_pyc = Val::Unbound;
    let mut pycache_opt0 = Val::Unbound;
    let mut pycache_opt1 = Val::Unbound;
    let mut pycache_opt2 = Val::Unbound;
    let mut arcname = Val::Unbound;
    let mut fname = Val::Unbound;
    let mut msg = Val::Unbound;
    let mut archivename = Val::Unbound;
    _compile = {
        let self_ = self_.clone();
        p::Func::closure(
            &PyZipFile__get_codename__compile_586__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut self_ = self_.clone();
                let mut file = std::mem::take(&mut a__[0]);
                let mut optimize = std::mem::take(&mut a__[1]);
                let mut err = Val::Unbound;
                if p::truthy(&p::attr(&self_, S::debug)?)? {
                    p::builtins::print(Args::from([__k(204), file.clone()]))?;
                }
                let r588_: R<()> = 'try587_: {
                    p::t!('try587_, p::call(&__k(205), Args::from([file.clone()]).with(S::doraise, Val::Bool(true)).with(S::optimize, optimize.clone())));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r588_ {
                    Ok(()) => {}
                    Err(e589_) => {
                        if e589_.matches(&__k(206))? {
                            err = e589_.val();
                            p::builtins::print(Args::from([p::attr(&err, S::msg)?]))?;
                            return Ok(Val::Bool(false));
                        } else {
                            return Err(e589_);
                        }
                    }
                }
                return Ok(Val::Bool(true));
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![Val::Unbound, Val::Int((-1i64))],
        )
    };
    file_py = p::add(&pathname, &__k(207))?;
    file_pyc = p::add(&pathname, &__k(208))?;
    pycache_opt0 =
        p::call_method(&__k(209), S::cache_from_source, Args::from([file_py.clone()]).with(S::optimization, __k(172)))?;
    pycache_opt1 = p::call_method(
        &__k(209),
        S::cache_from_source,
        Args::from([file_py.clone()]).with(S::optimization, Val::Int(1i64)),
    )?;
    pycache_opt2 = p::call_method(
        &__k(209),
        S::cache_from_source,
        Args::from([file_py.clone()]).with(S::optimization, Val::Int(2i64)),
    )?;
    if p::eq(&p::attr(&self_, S::_optimize)?, (-1i64))? {
        if (p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([file_pyc.clone()]))?)?
            && p::ge(
                &p::attr(&p::os::stat(Args::from([file_pyc.clone()]))?, S::st_mtime)?,
                &p::attr(&p::os::stat(Args::from([file_py.clone()]))?, S::st_mtime)?,
            )?)
        {
            let t590_ = file_pyc.clone();
            arcname = t590_.clone();
            fname = t590_;
        } else {
            if (p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([pycache_opt0.clone()]))?)?
                && p::ge(
                    &p::attr(&p::os::stat(Args::from([pycache_opt0.clone()]))?, S::st_mtime)?,
                    &p::attr(&p::os::stat(Args::from([file_py.clone()]))?, S::st_mtime)?,
                )?)
            {
                fname = pycache_opt0.clone();
                arcname = file_pyc.clone();
            } else {
                if (p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([pycache_opt1.clone()]))?)?
                    && p::ge(
                        &p::attr(&p::os::stat(Args::from([pycache_opt1.clone()]))?, S::st_mtime)?,
                        &p::attr(&p::os::stat(Args::from([file_py.clone()]))?, S::st_mtime)?,
                    )?)
                {
                    fname = pycache_opt1.clone();
                    arcname = file_pyc.clone();
                } else {
                    if (p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([pycache_opt2.clone()]))?)?
                        && p::ge(
                            &p::attr(&p::os::stat(Args::from([pycache_opt2.clone()]))?, S::st_mtime)?,
                            &p::attr(&p::os::stat(Args::from([file_py.clone()]))?, S::st_mtime)?,
                        )?)
                    {
                        fname = pycache_opt2.clone();
                        arcname = file_pyc.clone();
                    } else {
                        if p::truthy(&p::call(&_compile, Args::from([file_py.clone()]))?)? {
                            if p::eq(&p::attr(&__k(210), S::optimize)?, 0i64)? {
                                fname = pycache_opt0.clone();
                            } else {
                                if p::eq(&p::attr(&__k(210), S::optimize)?, 1i64)? {
                                    fname = pycache_opt1.clone();
                                } else {
                                    fname = pycache_opt2.clone();
                                }
                            }
                            arcname = file_pyc.clone();
                        } else {
                            let t591_ = file_py.clone();
                            fname = t591_.clone();
                            arcname = t591_;
                        }
                    }
                }
            }
        }
    } else {
        if p::eq(&p::attr(&self_, S::_optimize)?, 0i64)? {
            fname = pycache_opt0.clone();
            arcname = file_pyc.clone();
        } else {
            arcname = file_pyc.clone();
            if p::eq(&p::attr(&self_, S::_optimize)?, 1i64)? {
                fname = pycache_opt1.clone();
            } else {
                if p::eq(&p::attr(&self_, S::_optimize)?, 2i64)? {
                    fname = pycache_opt2.clone();
                } else {
                    msg = p::call_method(&__k(211), S::format, Args::from([p::attr(&self_, S::_optimize)?]))?;
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([msg.clone()]))?);
                        return Err(e);
                    }
                }
            }
        }
        if !(p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([fname.clone()]))?)?
            && p::ge(
                &p::attr(&p::os::stat(Args::from([fname.clone()]))?, S::st_mtime)?,
                &p::attr(&p::os::stat(Args::from([file_py.clone()]))?, S::st_mtime)?,
            )?)
        {
            if !p::truthy(&p::call(
                &_compile,
                Args::from([file_py.clone()]).with(S::optimize, p::attr(&self_, S::_optimize)?),
            )?)? {
                let t592_ = file_py.clone();
                fname = t592_.clone();
                arcname = t592_;
            }
        }
    }
    archivename = p::at(&p::call_method(&__k(71), S::split, Args::from([arcname.clone()]))?, 1i64)?;
    if p::truthy(&basename)? {
        archivename = p::modulo(&__k(196), &Val::tuple([basename.clone(), archivename.clone()]))?;
    }
    return Ok(Val::tuple([fname.clone(), archivename.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PyZipFile__get_codename_585__v(a: &mut [Val]) -> R {
    PyZipFile__get_codename_585(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static PyZipFile__get_codename_585__D: p::FnDef = p::FnDef {
    name: "_get_codename",
    qualname: "PyZipFile._get_codename",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pathname, p::Kind::Normal), (S::basename, p::Kind::Normal)],
};
static main_addToZip_608__D: p::FnDef = p::FnDef {
    name: "addToZip",
    qualname: "main.<locals>.addToZip",
    module: __NAME,
    params: &[(S::zf, p::Kind::Normal), (S::path, p::Kind::Normal), (S::zippath, p::Kind::Normal)],
};
pub fn main(mut args: Val) -> R {
    let mut description = Val::Unbound;
    let mut parser = Val::Unbound;
    let mut group = Val::Unbound;
    let mut encoding = Val::Unbound;
    let mut src = Val::Unbound;
    let mut zf = Val::Unbound;
    let mut badfile = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut zip_name = Val::Unbound;
    let mut files = Val::Unbound;
    let mut addToZip = Val::Unbound;
    let mut path = Val::Unbound;
    let mut zippath = Val::Unbound;
    description = __k(212);
    parser = p::call(&__k(213), Args::default().with(S::description, description.clone()))?;
    group =
        p::call_method(&parser, S::add_mutually_exclusive_group, Args::default().with(S::required, Val::Bool(true)))?;
    p::call_method(
        &group,
        S::add_argument,
        Args::from([__k(214), __k(215)]).with(S::metavar, __k(216)).with(S::help, __k(217)),
    )?;
    p::call_method(
        &group,
        S::add_argument,
        Args::from([__k(218), __k(219)])
            .with(S::nargs, Val::Int(2i64))
            .with(S::metavar, __k(220))
            .with(S::help, __k(221)),
    )?;
    p::call_method(
        &group,
        S::add_argument,
        Args::from([__k(222), __k(223)]).with(S::nargs, __k(224)).with(S::metavar, __k(225)).with(S::help, __k(226)),
    )?;
    p::call_method(
        &group,
        S::add_argument,
        Args::from([__k(227), __k(228)]).with(S::metavar, __k(216)).with(S::help, __k(229)),
    )?;
    p::call_method(
        &parser,
        S::add_argument,
        Args::from([__k(230)]).with(S::metavar, __k(231)).with(S::help, __k(232)),
    )?;
    args = p::call_method(&parser, S::parse_args, Args::from([args.clone()]))?;
    encoding = p::attr(&args, S::metadata_encoding)?;
    if !p::attr(&args, S::test)?.is_none() {
        src = p::attr(&args, S::test)?;
        let cm593_ =
            p::call(&__g(104)?, Args::from([src.clone(), __k(124)]).with(S::metadata_encoding, encoding.clone()))?;
        let t596_ = p::enter(&cm593_)?;
        let f595_ = 'fin594_: {
            zf = t596_;
            badfile = p::f!('fin594_, p::call_method(&zf, S::testzip, Args::default()));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::leave(&cm593_, f595_)? {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        if p::truthy(&badfile)? {
            p::builtins::print(Args::from([p::call_method(&__k(233), S::format, Args::from([badfile.clone()]))?]))?;
        }
        p::builtins::print(Args::from([__k(234)]))?;
    } else {
        if !p::attr(&args, S::list)?.is_none() {
            src = p::attr(&args, S::list)?;
            let cm597_ =
                p::call(&__g(104)?, Args::from([src.clone(), __k(124)]).with(S::metadata_encoding, encoding.clone()))?;
            let t600_ = p::enter(&cm597_)?;
            let f599_ = 'fin598_: {
                zf = t600_;
                p::f!('fin598_, p::call_method(&zf, S::printdir, Args::default()));
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::leave(&cm597_, f599_)? {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    return Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
        } else {
            if !p::attr(&args, S::extract)?.is_none() {
                let t601_ = p::attr(&args, S::extract)?;
                let [t602_, t603_] = p::unpack::<2>(&t601_)?;
                src = t602_;
                curdir = t603_;
                let cm604_ = p::call(
                    &__g(104)?,
                    Args::from([src.clone(), __k(124)]).with(S::metadata_encoding, encoding.clone()),
                )?;
                let t607_ = p::enter(&cm604_)?;
                let f606_ = 'fin605_: {
                    zf = t607_;
                    p::f!('fin605_, p::call_method(&zf, S::extractall, Args::from([curdir.clone()])));
                    #[allow(unreachable_code)]
                    p::Flow::Done
                };
                match p::leave(&cm604_, f606_)? {
                    p::Flow::Done => {}
                    p::Flow::Raise(e) => {
                        return Err(e);
                    }
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
            } else {
                if !p::attr(&args, S::create)?.is_none() {
                    if p::truthy(&encoding)? {
                        p::builtins::print(Args::from([__k(235)]).with(S::file, __k(236)))?;
                        p::os::sys::exit(Args::from([Val::Int(1i64)]))?;
                    }
                    zip_name = p::call_method(&p::attr(&args, S::create)?, S::pop, Args::from([Val::Int(0i64)]))?;
                    files = p::attr(&args, S::create)?;
                    addToZip = {
                        p::Func::closure(
                            &main_addToZip_608__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let this__ = this__.clone();
                                let mut zf = std::mem::take(&mut a__[0]);
                                let mut path = std::mem::take(&mut a__[1]);
                                let mut zippath = std::mem::take(&mut a__[2]);
                                let mut nm = Val::Unbound;
                                if p::truthy(&p::call_method(&__k(71), S::isfile, Args::from([path.clone()]))?)? {
                                    p::call_method(
                                        &zf,
                                        S::write,
                                        Args::from([path.clone(), zippath.clone(), __g(13)?]),
                                    )?;
                                } else {
                                    if p::truthy(&p::call_method(&__k(71), S::isdir, Args::from([path.clone()]))?)? {
                                        if p::truthy(&zippath)? {
                                            p::call_method(&zf, S::write, Args::from([path.clone(), zippath.clone()]))?;
                                        }
                                        let mut it609_ = p::iter(&p::builtins::sorted(Args::from([p::os::listdir(
                                            Args::from([path.clone()]),
                                        )?]))?)?;
                                        'l611_: while let Some(t610_) = it609_.next()? {
                                            nm = t610_;
                                            p::call(
                                                &this__,
                                                Args::from([
                                                    zf.clone(),
                                                    p::call_method(
                                                        &__k(71),
                                                        S::join,
                                                        Args::from([path.clone(), nm.clone()]),
                                                    )?,
                                                    p::call_method(
                                                        &__k(71),
                                                        S::join,
                                                        Args::from([zippath.clone(), nm.clone()]),
                                                    )?,
                                                ]),
                                            )?;
                                        }
                                    }
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            },
                            vec![],
                        )
                    };
                    let cm612_ = p::call(&__g(104)?, Args::from([zip_name.clone(), __k(125)]))?;
                    let t615_ = p::enter(&cm612_)?;
                    let f614_ = 'fin613_: {
                        zf = t615_;
                        let mut it616_ = p::f!('fin613_, p::iter(&files));
                        'l618_: while let Some(t617_) = p::f!('fin613_, it616_.next()) {
                            path = t617_;
                            zippath =
                                p::f!('fin613_, p::call_method(&__k(71), S::basename, Args::from([path.clone()])));
                            if !p::f!('fin613_, p::truthy(&zippath)) {
                                zippath = p::f!('fin613_, p::call_method(&__k(71), S::basename, Args::from([p::f!('fin613_, p::call_method(&__k(71), S::dirname, Args::from([path.clone()])))])));
                            }
                            if p::f!('fin613_, p::contains(&Val::tuple([__k(172), __k(237), __k(238)]), &zippath)) {
                                zippath = __k(172);
                            }
                            p::f!('fin613_, p::call(&addToZip, Args::from([zf.clone(), path.clone(), zippath.clone()])));
                        }
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    match p::leave(&cm612_, f614_)? {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            return Err(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn main__v(a: &mut [Val]) -> R {
    main(std::mem::take(&mut a[0]))
}
static main__D: p::FnDef =
    p::FnDef { name: "main", qualname: "main", module: __NAME, params: &[(S::args, p::Kind::Normal)] };
pub fn main__f() -> Val {
    p::cached(&__G, 117, || p::Func::plain(&main__D, main__v, vec![Val::None]))
}
