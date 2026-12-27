//! `pathlib`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "pathlib";
fn __part0() -> R<()> {
    crate::fnmatch::__init()?;
    crate::ntpath::__init()?;
    crate::posixpath::__init()?;
    crate::urllib::__init()?;
    crate::urllib::parse::__init()?;
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5)]));
    __set(
        1,
        p::construct(
            T::FrozenSet,
            Args::from([p::bitor(
                &p::bitor(&p::literal_set(&__k(6))?, &{
                    let mut v1_ = p::Set::new();
                    let mut it2_ = p::iter(&__k(7))?;
                    while let Some(t3_) = it2_.next()? {
                        let mut c = Val::Unbound;
                        c = t3_;
                        v1_.add({
                            let mut s4_ = String::new();
                            s4_.push_str("COM");
                            p::piece(&mut s4_, &c, ' ', "")?;
                            Val::str(s4_)
                        })?;
                    }
                    Val::set(v1_)
                })?,
                &{
                    let mut v5_ = p::Set::new();
                    let mut it6_ = p::iter(&__k(7))?;
                    while let Some(t7_) = it6_.next()? {
                        let mut c = Val::Unbound;
                        c = t7_;
                        v5_.add({
                            let mut s8_ = String::new();
                            s8_.push_str("LPT");
                            p::piece(&mut s8_, &c, ' ', "")?;
                            Val::str(s8_)
                        })?;
                    }
                    Val::set(v5_)
                },
            )?]),
        )?,
    );
    __set(2, Val::Int(21i64));
    __set(3, Val::Int(123i64));
    __set(4, Val::Int(1921i64));
    __set(5, Val::tuple([__k(8), __k(9), __k(10), __k(11)]));
    __set(6, Val::tuple([__g(2)?, __g(3)?, __g(4)?]));
    __set(
        7,
        p::functools::cache(Args::from([p::Func::plain(&_is_case_sensitive_9__D, _is_case_sensitive_9__v, vec![])]))?,
    );
    let t10_ = p::call_method(&crate::fnmatch::translate(__k(14))?, S::split, Args::from([__k(14)]))?;
    let [t11_, t12_] = p::unpack::<2>(&t10_)?;
    __set(8, t11_);
    __set(9, t12_);
    __set(10, p::construct(T::Slice, Args::from([Val::Int(p::len(&__g(8)?)?), p::neg(p::len(&__g(9)?)?)?]))?);
    __set(11, {
        let mut d13_ = p::Dict::with_capacity(2);
        d13_.insert(
            __k(15),
            p::call_method(
                &__k(16),
                S::maketrans,
                Args::from([{
                    let mut d14_ = p::Dict::with_capacity(2);
                    d14_.insert(__k(15), __k(17))?;
                    d14_.insert(__k(17), __k(15))?;
                    Val::dict(d14_)
                }]),
            )?,
        )?;
        d13_.insert(
            __k(18),
            p::call_method(
                &__k(16),
                S::maketrans,
                Args::from([{
                    let mut d15_ = p::Dict::with_capacity(2);
                    d15_.insert(__k(18), __k(17))?;
                    d15_.insert(__k(17), __k(18))?;
                    Val::dict(d15_)
                }]),
            )?,
        )?;
        Val::dict(d13_)
    });
    __set(
        12,
        p::call1(
            &p::functools::lru_cache(Args::default())?,
            p::Func::plain(&_make_selector_16__D, _make_selector_16__v, vec![]),
        )?,
    );
    __set(
        13,
        p::call1(
            &p::functools::lru_cache(Args::default().with(S::maxsize, Val::Int(256i64)))?,
            p::Func::plain(&_compile_pattern_18__D, _compile_pattern_18__v, vec![]),
        )?,
    );
    __set(
        14,
        p::call1(
            &p::functools::lru_cache(Args::default())?,
            p::Func::plain(&_compile_pattern_lines_19__D, _compile_pattern_lines_19__v, vec![]),
        )?,
    );
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_Selector___init___23__D, _Selector___init___23__v, vec![]));
        ns.set(S::select_from, p::Func::plain(&_Selector_select_from_29__D, _Selector_select_from_29__v, vec![]));
        let made = p::build_class("_Selector", "_Selector", __NAME, vec![], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::_select_from,
            p::Func::plain(&_TerminatingSelector__select_from_30__D, _TerminatingSelector__select_from_30__v, vec![]),
        );
        let made = p::build_class("_TerminatingSelector", "_TerminatingSelector", __NAME, vec![], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_ParentSelector___init___31__D, _ParentSelector___init___31__v, vec![]));
        ns.set(
            S::_select_from,
            p::Func::plain(&_ParentSelector__select_from_32__D, _ParentSelector__select_from_32__v, vec![]),
        );
        let made = p::build_class("_ParentSelector", "_ParentSelector", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&_WildcardSelector___init___36__D, _WildcardSelector___init___36__v, vec![]),
        );
        ns.set(
            S::_select_from,
            p::Func::plain(&_WildcardSelector__select_from_38__D, _WildcardSelector__select_from_38__v, vec![]),
        );
        let made = p::build_class("_WildcardSelector", "_WildcardSelector", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &_RecursiveWildcardSelector___init___55__D,
                _RecursiveWildcardSelector___init___55__v,
                vec![],
            ),
        );
        ns.set(
            S::_iterate_directories,
            p::Func::plain(
                &_RecursiveWildcardSelector__iterate_directories_56__D,
                _RecursiveWildcardSelector__iterate_directories_56__v,
                vec![],
            ),
        );
        ns.set(
            S::_select_from,
            p::Func::plain(
                &_RecursiveWildcardSelector__select_from_66__D,
                _RecursiveWildcardSelector__select_from_66__v,
                vec![],
            ),
        );
        let made =
            p::build_class("_RecursiveWildcardSelector", "_RecursiveWildcardSelector", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(20, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::_select_from,
            p::Func::plain(
                &_DoubleRecursiveWildcardSelector__select_from_73__D,
                _DoubleRecursiveWildcardSelector__select_from_73__v,
                vec![],
            ),
        );
        let made = p::build_class(
            "_DoubleRecursiveWildcardSelector",
            "_DoubleRecursiveWildcardSelector",
            __NAME,
            vec![__g(19)?],
            ns,
        )?;
        made
    });
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(31));
        ns.set(S::__init__, p::Func::plain(&_PathParents___init___79__D, _PathParents___init___79__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&_PathParents___len___84__D, _PathParents___len___84__v, vec![]));
        ns.set(S::__getitem__, p::Func::plain(&_PathParents___getitem___85__D, _PathParents___getitem___85__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&_PathParents___repr___90__D, _PathParents___repr___90__v, vec![]));
        let made = p::build_class("_PathParents", "_PathParents", __NAME, vec![__k(30)], ns)?;
        made
    });
    __set(22, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(34));
        ns.set(S::_flavour, __k(35));
        ns.set(S::__new__, p::Func::plain(&PurePath___new___91__D, PurePath___new___91__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&PurePath___reduce___92__D, PurePath___reduce___92__v, vec![]));
        ns.set(S::__init__, p::Func::plain(&PurePath___init___93__D, PurePath___init___93__v, vec![]));
        ns.set(S::with_segments, p::Func::plain(&PurePath_with_segments_102__D, PurePath_with_segments_102__v, vec![]));
        ns.set(
            S::_parse_path,
            p::functools::classmethod(Args::from([p::Func::plain(
                &PurePath__parse_path_104__D,
                PurePath__parse_path_104__v,
                vec![],
            )]))?,
        );
        ns.set(S::_load_parts, p::Func::plain(&PurePath__load_parts_112__D, PurePath__load_parts_112__v, vec![]));
        ns.set(
            S::_from_parsed_parts,
            p::Func::plain(&PurePath__from_parsed_parts_121__D, PurePath__from_parsed_parts_121__v, vec![]),
        );
        ns.set(
            S::_format_parsed_parts,
            p::functools::classmethod(Args::from([p::Func::plain(
                &PurePath__format_parsed_parts_127__D,
                PurePath__format_parsed_parts_127__v,
                vec![],
            )]))?,
        );
        ns.set(S::__str__, p::Func::plain(&PurePath___str___128__D, PurePath___str___128__v, vec![]));
        ns.set(S::__fspath__, p::Func::plain(&PurePath___fspath___134__D, PurePath___fspath___134__v, vec![]));
        ns.set(S::as_posix, p::Func::plain(&PurePath_as_posix_135__D, PurePath_as_posix_135__v, vec![]));
        ns.set(S::__bytes__, p::Func::plain(&PurePath___bytes___136__D, PurePath___bytes___136__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&PurePath___repr___137__D, PurePath___repr___137__v, vec![]));
        ns.set(S::as_uri, p::Func::plain(&PurePath_as_uri_138__D, PurePath_as_uri_138__v, vec![]));
        ns.set(
            S::_str_normcase,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath__str_normcase_139__D,
                PurePath__str_normcase_139__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_parts_normcase,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath__parts_normcase_145__D,
                PurePath__parts_normcase_145__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_lines,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath__lines_150__D,
                PurePath__lines_150__v,
                vec![],
            )]))?,
        );
        ns.set(S::__eq__, p::Func::plain(&PurePath___eq___156__D, PurePath___eq___156__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&PurePath___hash___158__D, PurePath___hash___158__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&PurePath___lt___163__D, PurePath___lt___163__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&PurePath___le___164__D, PurePath___le___164__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&PurePath___gt___165__D, PurePath___gt___165__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&PurePath___ge___166__D, PurePath___ge___166__v, vec![]));
        ns.set(
            S::drive,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_drive_167__D,
                PurePath_drive_167__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::root,
            p::functools::property(Args::from([p::Func::plain(&PurePath_root_171__D, PurePath_root_171__v, vec![])]))?,
        );
        ns.set(
            S::_tail,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath__tail_175__D,
                PurePath__tail_175__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::anchor,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_anchor_179__D,
                PurePath_anchor_179__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::name,
            p::functools::property(Args::from([p::Func::plain(&PurePath_name_180__D, PurePath_name_180__v, vec![])]))?,
        );
        ns.set(
            S::suffix,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_suffix_181__D,
                PurePath_suffix_181__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::suffixes,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_suffixes_184__D,
                PurePath_suffixes_184__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::stem,
            p::functools::property(Args::from([p::Func::plain(&PurePath_stem_188__D, PurePath_stem_188__v, vec![])]))?,
        );
        ns.set(S::with_name, p::Func::plain(&PurePath_with_name_191__D, PurePath_with_name_191__v, vec![]));
        ns.set(S::with_stem, p::Func::plain(&PurePath_with_stem_192__D, PurePath_with_stem_192__v, vec![]));
        ns.set(S::with_suffix, p::Func::plain(&PurePath_with_suffix_193__D, PurePath_with_suffix_193__v, vec![]));
        ns.set(
            S::relative_to,
            p::Func::plain(
                &PurePath_relative_to_194__D,
                PurePath_relative_to_194__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(
            S::is_relative_to,
            p::Func::plain(&PurePath_is_relative_to_206__D, PurePath_is_relative_to_206__v, vec![]),
        );
        ns.set(
            S::parts,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_parts_209__D,
                PurePath_parts_209__v,
                vec![],
            )]))?,
        );
        ns.set(S::joinpath, p::Func::plain(&PurePath_joinpath_210__D, PurePath_joinpath_210__v, vec![]));
        ns.set(S::__truediv__, p::Func::plain(&PurePath___truediv___212__D, PurePath___truediv___212__v, vec![]));
        ns.set(S::__rtruediv__, p::Func::plain(&PurePath___rtruediv___216__D, PurePath___rtruediv___216__v, vec![]));
        ns.set(
            S::parent,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_parent_220__D,
                PurePath_parent_220__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::parents,
            p::functools::property(Args::from([p::Func::plain(
                &PurePath_parents_221__D,
                PurePath_parents_221__v,
                vec![],
            )]))?,
        );
        ns.set(S::is_absolute, p::Func::plain(&PurePath_is_absolute_222__D, PurePath_is_absolute_222__v, vec![]));
        ns.set(S::is_reserved, p::Func::plain(&PurePath_is_reserved_227__D, PurePath_is_reserved_227__v, vec![]));
        ns.set(
            S::r#match,
            p::Func::plain(&PurePath_match_228__D, PurePath_match_228__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        let made = p::build_class("PurePath", "PurePath", __NAME, vec![__k(33)], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    p::call_method(&__k(59), S::register, Args::from([__g(22)?]))?;
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.set(S::_flavour, crate::posixpath::module());
        ns.set(S::__slots__, __k(60));
        let made = p::build_class("PurePosixPath", "PurePosixPath", __NAME, vec![__g(22)?], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(S::_flavour, crate::ntpath::module());
        ns.set(S::__slots__, __k(60));
        let made = p::build_class("PureWindowsPath", "PureWindowsPath", __NAME, vec![__g(22)?], ns)?;
        made
    });
    __set(25, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(60));
        ns.set(S::stat, p::Func::plain(&Path_stat_229__D, Path_stat_229__v, vec![Val::Unbound, Val::Bool(true)]));
        ns.set(S::lstat, p::Func::plain(&Path_lstat_230__D, Path_lstat_230__v, vec![]));
        ns.set(S::exists, p::Func::plain(&Path_exists_231__D, Path_exists_231__v, vec![Val::Unbound, Val::Bool(true)]));
        ns.set(S::is_dir, p::Func::plain(&Path_is_dir_235__D, Path_is_dir_235__v, vec![]));
        ns.set(S::is_file, p::Func::plain(&Path_is_file_239__D, Path_is_file_239__v, vec![]));
        ns.set(S::is_mount, p::Func::plain(&Path_is_mount_243__D, Path_is_mount_243__v, vec![]));
        ns.set(S::is_symlink, p::Func::plain(&Path_is_symlink_244__D, Path_is_symlink_244__v, vec![]));
        ns.set(S::is_junction, p::Func::plain(&Path_is_junction_248__D, Path_is_junction_248__v, vec![]));
        ns.set(S::is_block_device, p::Func::plain(&Path_is_block_device_249__D, Path_is_block_device_249__v, vec![]));
        ns.set(S::is_char_device, p::Func::plain(&Path_is_char_device_253__D, Path_is_char_device_253__v, vec![]));
        ns.set(S::is_fifo, p::Func::plain(&Path_is_fifo_257__D, Path_is_fifo_257__v, vec![]));
        ns.set(S::is_socket, p::Func::plain(&Path_is_socket_261__D, Path_is_socket_261__v, vec![]));
        ns.set(S::samefile, p::Func::plain(&Path_samefile_265__D, Path_samefile_265__v, vec![]));
        ns.set(
            S::open,
            p::Func::plain(
                &Path_open_269__D,
                Path_open_269__v,
                vec![Val::Unbound, __k(62), Val::Int((-1i64)), Val::None, Val::None, Val::None],
            ),
        );
        ns.set(S::read_bytes, p::Func::plain(&Path_read_bytes_270__D, Path_read_bytes_270__v, vec![]));
        ns.set(
            S::read_text,
            p::Func::plain(&Path_read_text_275__D, Path_read_text_275__v, vec![Val::Unbound, Val::None, Val::None]),
        );
        ns.set(S::write_bytes, p::Func::plain(&Path_write_bytes_280__D, Path_write_bytes_280__v, vec![]));
        ns.set(
            S::write_text,
            p::Func::plain(
                &Path_write_text_285__D,
                Path_write_text_285__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(S::iterdir, p::Func::plain(&Path_iterdir_290__D, Path_iterdir_290__v, vec![]));
        ns.set(S::_scandir, p::Func::plain(&Path__scandir_294__D, Path__scandir_294__v, vec![]));
        ns.set(
            S::_make_child_relpath,
            p::Func::plain(&Path__make_child_relpath_295__D, Path__make_child_relpath_295__v, vec![]),
        );
        ns.set(
            S::glob,
            p::Func::plain(&Path_glob_302__D, Path_glob_302__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::rglob,
            p::Func::plain(&Path_rglob_310__D, Path_rglob_310__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::walk,
            p::Func::plain(
                &Path_walk_318__D,
                Path_walk_318__v,
                vec![Val::Unbound, Val::Bool(true), Val::None, Val::Bool(false)],
            ),
        );
        ns.set(S::__init__, p::Func::plain(&Path___init___335__D, Path___init___335__v, vec![]));
        ns.set(S::__new__, p::Func::plain(&Path___new___337__D, Path___new___337__v, vec![]));
        ns.set(S::__enter__, p::Func::plain(&Path___enter___338__D, Path___enter___338__v, vec![]));
        ns.set(S::__exit__, p::Func::plain(&Path___exit___339__D, Path___exit___339__v, vec![]));
        ns.set(
            S::cwd,
            p::functools::classmethod(Args::from([p::Func::plain(&Path_cwd_340__D, Path_cwd_340__v, vec![])]))?,
        );
        ns.set(
            S::home,
            p::functools::classmethod(Args::from([p::Func::plain(&Path_home_341__D, Path_home_341__v, vec![])]))?,
        );
        ns.set(S::absolute, p::Func::plain(&Path_absolute_342__D, Path_absolute_342__v, vec![]));
        ns.set(
            S::resolve,
            p::Func::plain(&Path_resolve_344__D, Path_resolve_344__v, vec![Val::Unbound, Val::Bool(false)]),
        );
        ns.set(S::owner, p::Func::plain(&Path_owner_352__D, Path_owner_352__v, vec![]));
        ns.set(S::group, p::Func::plain(&Path_group_356__D, Path_group_356__v, vec![]));
        ns.set(S::readlink, p::Func::plain(&Path_readlink_360__D, Path_readlink_360__v, vec![]));
        ns.set(
            S::touch,
            p::Func::plain(
                &Path_touch_361__D,
                Path_touch_361__v,
                vec![Val::Unbound, Val::Int(438i64), Val::Bool(true)],
            ),
        );
        ns.set(
            S::mkdir,
            p::Func::plain(
                &Path_mkdir_365__D,
                Path_mkdir_365__v,
                vec![Val::Unbound, Val::Int(511i64), Val::Bool(false), Val::Bool(false)],
            ),
        );
        ns.set(
            S::chmod,
            p::Func::plain(&Path_chmod_369__D, Path_chmod_369__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]),
        );
        ns.set(S::lchmod, p::Func::plain(&Path_lchmod_370__D, Path_lchmod_370__v, vec![]));
        ns.set(
            S::unlink,
            p::Func::plain(&Path_unlink_371__D, Path_unlink_371__v, vec![Val::Unbound, Val::Bool(false)]),
        );
        ns.set(S::rmdir, p::Func::plain(&Path_rmdir_375__D, Path_rmdir_375__v, vec![]));
        ns.set(S::rename, p::Func::plain(&Path_rename_376__D, Path_rename_376__v, vec![]));
        ns.set(S::replace, p::Func::plain(&Path_replace_377__D, Path_replace_377__v, vec![]));
        ns.set(
            S::symlink_to,
            p::Func::plain(
                &Path_symlink_to_378__D,
                Path_symlink_to_378__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(S::hardlink_to, p::Func::plain(&Path_hardlink_to_379__D, Path_hardlink_to_379__v, vec![]));
        ns.set(S::expanduser, p::Func::plain(&Path_expanduser_380__D, Path_expanduser_380__v, vec![]));
        let made = p::build_class("Path", "Path", __NAME, vec![__g(22)?], ns)?;
        made
    });
    __set(26, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(60));
        if p::eq_str(&__k(36), "nt")? {
            ns.set(S::__new__, p::Func::plain(&PosixPath___new___385__D, PosixPath___new___385__v, vec![]));
        }
        let made = p::build_class("PosixPath", "PosixPath", __NAME, vec![__g(25)?, __g(23)?], ns)?;
        made
    });
    __set(27, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(60));
        if !p::eq_str(&__k(36), "nt")? {
            ns.set(S::__new__, p::Func::plain(&WindowsPath___new___387__D, WindowsPath___new___387__v, vec![]));
        }
        let made = p::build_class("WindowsPath", "WindowsPath", __NAME, vec![__g(25)?, __g(24)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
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
pub fn g___WIN_RESERVED_NAMES() -> R {
    __g(1)
}
pub fn g___WINERROR_NOT_READY() -> R {
    __g(2)
}
pub fn g___WINERROR_INVALID_NAME() -> R {
    __g(3)
}
pub fn g___WINERROR_CANT_RESOLVE_FILENAME() -> R {
    __g(4)
}
pub fn g___IGNORED_ERRNOS() -> R {
    __g(5)
}
pub fn g___IGNORED_WINERRORS() -> R {
    __g(6)
}
pub fn g___is_case_sensitive() -> R {
    __g(7)
}
pub fn g___FNMATCH_PREFIX() -> R {
    __g(8)
}
pub fn g___FNMATCH_SUFFIX() -> R {
    __g(9)
}
pub fn g___FNMATCH_SLICE() -> R {
    __g(10)
}
pub fn g___SWAP_SEP_AND_NEWLINE() -> R {
    __g(11)
}
pub fn g___make_selector() -> R {
    __g(12)
}
pub fn g___compile_pattern() -> R {
    __g(13)
}
pub fn g___compile_pattern_lines() -> R {
    __g(14)
}
pub fn g___Selector() -> R {
    __g(15)
}
pub fn g___TerminatingSelector() -> R {
    __g(16)
}
pub fn g___ParentSelector() -> R {
    __g(17)
}
pub fn g___WildcardSelector() -> R {
    __g(18)
}
pub fn g___RecursiveWildcardSelector() -> R {
    __g(19)
}
pub fn g___DoubleRecursiveWildcardSelector() -> R {
    __g(20)
}
pub fn g___PathParents() -> R {
    __g(21)
}
pub fn g__PurePath() -> R {
    __g(22)
}
pub fn g__PurePosixPath() -> R {
    __g(23)
}
pub fn g__PureWindowsPath() -> R {
    __g(24)
}
pub fn g__Path() -> R {
    __g(25)
}
pub fn g__PosixPath() -> R {
    __g(26)
}
pub fn g__WindowsPath() -> R {
    __g(27)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "fnmatch" => crate::fnmatch::module(),
        "functools" => p::functools::module(),
        "io" => p::io::module(),
        "ntpath" => crate::ntpath::module(),
        "os" => p::os::module(),
        "posixpath" => crate::posixpath::module(),
        "re" => p::re::module(),
        "sys" => p::os::sys::module(),
        "warnings" => p::weak::warnings::module(),
        "Sequence" => __k(30),
        "ENOENT" => __k(8),
        "ENOTDIR" => __k(9),
        "EBADF" => __k(10),
        "ELOOP" => __k(11),
        "S_ISDIR" => __k(90),
        "S_ISLNK" => __k(91),
        "S_ISREG" => __k(92),
        "S_ISSOCK" => __k(93),
        "S_ISBLK" => __k(94),
        "S_ISCHR" => __k(95),
        "S_ISFIFO" => __k(96),
        "urlquote_from_bytes" => crate::urllib::parse::quote_from_bytes__f(),
        "_ignore_error" => _ignore_error__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(29); static __K: p::Globals = p::Globals::new(97); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("PurePath"),
    || Val::str("PurePosixPath"),
    || Val::str("PureWindowsPath"),
    || Val::str("Path"),
    || Val::str("PosixPath"),
    || Val::str("WindowsPath"),
    || {
        p::const_set([
            Val::str("AUX"),
            Val::str("CON"),
            Val::str("NUL"),
            Val::str("PRN"),
            Val::str("CONIN$"),
            Val::str("CONOUT$"),
        ])
    },
    || Val::str("123456789¹²³"),
    || p::native_attr(&p::os::errno::module(), S::ENOENT),
    || p::native_attr(&p::os::errno::module(), S::ENOTDIR),
    || p::native_attr(&p::os::errno::module(), S::EBADF),
    || p::native_attr(&p::os::errno::module(), S::ELOOP),
    || Val::str("Aa"),
    || p::native_attr(&p::functools::module(), S::cache),
    || Val::str("_"),
    || Val::str("/"),
    || p::tval(T::Str),
    || Val::str("\n"),
    || Val::str("\\"),
    || Val::str("**"),
    || Val::str("Invalid pattern: '**' can only be an entire path component"),
    || p::native_attr(&p::re::module(), S::NOFLAG),
    || p::native_attr(&p::re::module(), S::IGNORECASE),
    || Val::str("^"),
    || Val::str(".+\\n"),
    || Val::str(".+"),
    || Val::str("\\Z"),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || Val::str(".."),
    || p::native_attr(&p::typing::collections_abc::module(), S::Sequence),
    || Val::tuple([Val::str("_path"), Val::str("_drv"), Val::str("_root"), Val::str("_tail")]),
    || Val::str("<{}.parents>"),
    || p::tval(T::Object),
    || {
        Val::tuple([
            Val::str("_raw_paths"),
            Val::str("_drv"),
            Val::str("_root"),
            Val::str("_tail_cached"),
            Val::str("_str"),
            Val::str("_str_normcase_cached"),
            Val::str("_parts_normcase_cached"),
            Val::str("_lines_cached"),
            Val::str("_hash"),
        ])
    },
    || p::native_attr(&p::os::module(), S::path),
    || p::native_attr(&p::os::module(), S::name),
    || Val::str(""),
    || Val::str("?."),
    || p::tval(T::ClassMethod),
    || Val::str("."),
    || Val::str("{}({!r})"),
    || Val::str("relative path can't be expressed as a file URI"),
    || Val::str("file:///"),
    || Val::str("file:"),
    || Val::str("file://"),
    || p::tval(T::Property),
    || Val::str("%r has an empty name"),
    || Val::str("Invalid name %r"),
    || Val::str("Invalid suffix %r"),
    || {
        Val::str(
            "support for supplying more than one positional argument to pathlib.PurePath.relative_to() is deprecated and scheduled for removal in Python {remove}",
        )
    },
    || Val::str("pathlib.PurePath.relative_to(*args)"),
    || Val::tuple([Val::Int(3i64), Val::Int(14i64)]),
    || {
        Val::str(
            "support for supplying more than one argument to pathlib.PurePath.is_relative_to() is deprecated and scheduled for removal in Python {remove}",
        )
    },
    || Val::str("pathlib.PurePath.is_relative_to(*args)"),
    || Val::str("\\\\"),
    || Val::str(":"),
    || Val::str(" "),
    || Val::str("empty pattern"),
    || p::native_attr(&p::os::module(), S::PathLike),
    || Val::tuple([]),
    || Val::str("b"),
    || Val::str("r"),
    || Val::str("rb"),
    || Val::str("wb"),
    || Val::str("data must be str, not %s"),
    || Val::str("w"),
    || Val::str("pathlib.Path.glob"),
    || Val::str("Unacceptable pattern: {!r}"),
    || Val::str("Non-relative patterns are unsupported"),
    || Val::str("pathlib.Path.rglob"),
    || Val::tuple([Val::str("**")]),
    || Val::str("pathlib.Path.walk"),
    || {
        Val::str(
            "support for supplying keyword arguments to pathlib.PurePath is deprecated and scheduled for removal in Python {remove}",
        )
    },
    || Val::str("pathlib.PurePath(**kwargs)"),
    || {
        Val::str(
            "pathlib.Path.__enter__() is deprecated and scheduled for removal in Python 3.13; Path objects as a context manager is a no-op",
        )
    },
    || p::tval(T::DeprecationWarning),
    || Val::str("~"),
    || Val::str("Symlink loop from %r"),
    || p::stub("pwd.getpwuid"),
    || Val::str("Path.owner() is unsupported on this system"),
    || p::stub("grp.getgrgid"),
    || Val::str("Path.group() is unsupported on this system"),
    || Val::str("os.readlink() not available on this system"),
    || p::native_attr(&p::os::module(), S::O_CREAT),
    || p::native_attr(&p::os::module(), S::O_WRONLY),
    || p::native_attr(&p::os::module(), S::O_EXCL),
    || Val::str("os.symlink() not available on this system"),
    || Val::str("os.link() not available on this system"),
    || Val::str("Could not determine home directory."),
    || p::native_attr(&p::os::stat_::module(), S::S_ISDIR),
    || p::native_attr(&p::os::stat_::module(), S::S_ISLNK),
    || p::native_attr(&p::os::stat_::module(), S::S_ISREG),
    || p::native_attr(&p::os::stat_::module(), S::S_ISSOCK),
    || p::native_attr(&p::os::stat_::module(), S::S_ISBLK),
    || p::native_attr(&p::os::stat_::module(), S::S_ISCHR),
    || p::native_attr(&p::os::stat_::module(), S::S_ISFIFO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "_WIN_RESERVED_NAMES",
    "_WINERROR_NOT_READY",
    "_WINERROR_INVALID_NAME",
    "_WINERROR_CANT_RESOLVE_FILENAME",
    "_IGNORED_ERRNOS",
    "_IGNORED_WINERRORS",
    "_is_case_sensitive",
    "_FNMATCH_PREFIX",
    "_FNMATCH_SUFFIX",
    "_FNMATCH_SLICE",
    "_SWAP_SEP_AND_NEWLINE",
    "_make_selector",
    "_compile_pattern",
    "_compile_pattern_lines",
    "_Selector",
    "_TerminatingSelector",
    "_ParentSelector",
    "_WildcardSelector",
    "_RecursiveWildcardSelector",
    "_DoubleRecursiveWildcardSelector",
    "_PathParents",
    "PurePath",
    "PurePosixPath",
    "PureWindowsPath",
    "Path",
    "PosixPath",
    "WindowsPath",
    "_ignore_error",
];
pub fn _ignore_error(mut exception: Val) -> R {
    return Ok(Val::Bool(
        (p::contains(&__g(5)?, &p::attr_or(&exception, S::errno, Val::None)?)?
            || p::contains(&__g(6)?, &p::attr_or(&exception, S::winerror, Val::None)?)?),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ignore_error__v(a: &mut [Val]) -> R {
    _ignore_error(std::mem::take(&mut a[0]))
}
static _ignore_error__D: p::FnDef = p::FnDef {
    name: "_ignore_error",
    qualname: "_ignore_error",
    module: __NAME,
    params: &[(S::exception, p::Kind::Normal)],
};
pub fn _ignore_error__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&_ignore_error__D, _ignore_error__v, vec![]))
}
pub fn _is_case_sensitive_9(mut flavour: Val) -> R {
    return Ok(p::eq_v(&p::call_method(&flavour, S::normcase, Args::from([__k(12)]))?, &__k(12))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_case_sensitive_9__v(a: &mut [Val]) -> R {
    _is_case_sensitive_9(std::mem::take(&mut a[0]))
}
static _is_case_sensitive_9__D: p::FnDef = p::FnDef {
    name: "_is_case_sensitive",
    qualname: "_is_case_sensitive",
    module: __NAME,
    params: &[(S::flavour, p::Kind::Normal)],
};
pub fn _make_selector_16(mut pattern_parts: Val, mut flavour: Val, mut case_sensitive: Val) -> R {
    let mut pat = Val::Unbound;
    let mut child_parts_idx = Val::Unbound;
    let mut child_parts = Val::Unbound;
    let mut cls = Val::Unbound;
    pat = p::at(&pattern_parts, 0i64)?;
    if !p::truthy(&pat)? {
        return Ok(p::call(&__g(16)?, Args::default())?);
    }
    if p::eq_str(&pat, "**")? {
        child_parts_idx = Val::Int(1i64);
        'l17_: while (p::lt(&child_parts_idx, p::len(&pattern_parts)?)?
            && p::eq_str(&p::getitem(&pattern_parts, &child_parts_idx)?, "**")?)
        {
            p::augment(p::Op::Add, Val::Int(1i64), &mut child_parts_idx)?;
        }
        child_parts = p::slice(&pattern_parts, &child_parts_idx, &Val::None, &Val::None)?;
        if p::contains(&child_parts, &__k(19))? {
            cls = __g(20)?;
        } else {
            cls = __g(19)?;
        }
    } else {
        child_parts = p::slice(&pattern_parts, &Val::Int(1i64), &Val::None, &Val::None)?;
        if p::eq_str(&pat, "..")? {
            cls = __g(17)?;
        } else {
            if p::contains(&pat, &__k(19))? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(20)]))?);
                    return Err(e);
                }
            } else {
                cls = __g(18)?;
            }
        }
    }
    return Ok(p::call(&cls, Args::from([pat.clone(), child_parts.clone(), flavour.clone(), case_sensitive.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _make_selector_16__v(a: &mut [Val]) -> R {
    _make_selector_16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _make_selector_16__D: p::FnDef = p::FnDef {
    name: "_make_selector",
    qualname: "_make_selector",
    module: __NAME,
    params: &[(S::pattern_parts, p::Kind::Normal), (S::flavour, p::Kind::Normal), (S::case_sensitive, p::Kind::Normal)],
};
pub fn _compile_pattern_18(mut pat: Val, mut case_sensitive: Val) -> R {
    let mut flags = Val::Unbound;
    flags = (if p::truthy(&case_sensitive)? { __k(21) } else { __k(22) });
    return Ok(p::attr(
        &p::re::compile(Args::from([crate::fnmatch::translate(pat.clone())?, flags.clone()]))?,
        S::r#match,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _compile_pattern_18__v(a: &mut [Val]) -> R {
    _compile_pattern_18(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _compile_pattern_18__D: p::FnDef = p::FnDef {
    name: "_compile_pattern",
    qualname: "_compile_pattern",
    module: __NAME,
    params: &[(S::pat, p::Kind::Normal), (S::case_sensitive, p::Kind::Normal)],
};
pub fn _compile_pattern_lines_19(mut pattern_lines: Val, mut case_sensitive: Val) -> R {
    let mut parts = Val::Unbound;
    let mut part = Val::Unbound;
    let mut flags = Val::Unbound;
    parts = Val::list(vec![__k(23)]);
    let mut it20_ =
        p::iter(&p::call_method(&pattern_lines, S::splitlines, Args::default().with(S::keepends, Val::Bool(true)))?)?;
    'l22_: while let Some(t21_) = it20_.next()? {
        part = t21_;
        if p::eq_str(&part, "*\n")? {
            part = __k(24);
        } else {
            if p::eq_str(&part, "*")? {
                part = __k(25);
            } else {
                part = p::getitem(&crate::fnmatch::translate(part.clone())?, &__g(10)?)?;
            }
        }
        p::call_method(&parts, S::append, Args::from([part.clone()]))?;
    }
    p::call_method(&parts, S::append, Args::from([__k(26)]))?;
    flags = __k(27);
    if !p::truthy(&case_sensitive)? {
        p::augment(p::Op::Or, __k(22), &mut flags)?;
    }
    return Ok(p::re::compile(Args::from([p::strs::join("", &parts)?]).with(S::flags, flags.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _compile_pattern_lines_19__v(a: &mut [Val]) -> R {
    _compile_pattern_lines_19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _compile_pattern_lines_19__D: p::FnDef = p::FnDef {
    name: "_compile_pattern_lines",
    qualname: "_compile_pattern_lines",
    module: __NAME,
    params: &[(S::pattern_lines, p::Kind::Normal), (S::case_sensitive, p::Kind::Normal)],
};
pub fn _Selector___init___23(mut self_: Val, mut child_parts: Val, mut flavour: Val, mut case_sensitive: Val) -> R {
    let t24_ = child_parts.clone();
    p::set_attr(&self_, S::child_parts, t24_)?;
    if p::truthy(&child_parts)? {
        let t25_ = p::call(&__g(12)?, Args::from([child_parts.clone(), flavour.clone(), case_sensitive.clone()]))?;
        p::set_attr(&self_, S::successor, t25_)?;
        let t26_ = Val::Bool(true);
        p::set_attr(&self_, S::dironly, t26_)?;
    } else {
        let t27_ = p::call(&__g(16)?, Args::default())?;
        p::set_attr(&self_, S::successor, t27_)?;
        let t28_ = Val::Bool(false);
        p::set_attr(&self_, S::dironly, t28_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Selector___init___23__v(a: &mut [Val]) -> R {
    _Selector___init___23(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _Selector___init___23__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_Selector.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::child_parts, p::Kind::Normal),
        (S::flavour, p::Kind::Normal),
        (S::case_sensitive, p::Kind::Normal),
    ],
};
pub fn _Selector_select_from_29(mut self_: Val, mut parent_path: Val) -> R {
    let mut path_cls = Val::Unbound;
    let mut scandir = Val::Unbound;
    path_cls = Val::Class(p::class_of(&parent_path));
    scandir = p::attr(&path_cls, S::_scandir)?;
    if !p::truthy(&p::call_method(&parent_path, S::is_dir, Args::default())?)? {
        return Ok(p::call(&__k(28), Args::from([Val::list(vec![])]))?);
    }
    return Ok(p::call_method(&self_, S::_select_from, Args::from([parent_path.clone(), scandir.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Selector_select_from_29__v(a: &mut [Val]) -> R {
    _Selector_select_from_29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Selector_select_from_29__D: p::FnDef = p::FnDef {
    name: "select_from",
    qualname: "_Selector.select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal)],
};
pub fn _TerminatingSelector__select_from_30(mut self_: Val, mut parent_path: Val, mut scandir: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        y__.give(parent_path.clone()).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _TerminatingSelector__select_from_30__v(a: &mut [Val]) -> R {
    _TerminatingSelector__select_from_30(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static _TerminatingSelector__select_from_30__D: p::FnDef = p::FnDef {
    name: "_select_from",
    qualname: "_TerminatingSelector._select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal), (S::scandir, p::Kind::Normal)],
};
pub fn _ParentSelector___init___31(
    mut self_: Val,
    mut name: Val,
    mut child_parts: Val,
    mut flavour: Val,
    mut case_sensitive: Val,
) -> R {
    p::call_method(
        &__g(15)?,
        S::__init__,
        Args::from([self_.clone(), child_parts.clone(), flavour.clone(), case_sensitive.clone()]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ParentSelector___init___31__v(a: &mut [Val]) -> R {
    _ParentSelector___init___31(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _ParentSelector___init___31__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_ParentSelector.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::child_parts, p::Kind::Normal),
        (S::flavour, p::Kind::Normal),
        (S::case_sensitive, p::Kind::Normal),
    ],
};
pub fn _ParentSelector__select_from_32(mut self_: Val, mut parent_path: Val, mut scandir: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut path = Val::Unbound;
        let mut p_ = Val::Unbound;
        path = p::call_method(&parent_path, S::_make_child_relpath, Args::from([__k(29)]))?;
        let mut it33_ = p::iter(&p::call_method(
            &p::attr(&self_, S::successor)?,
            S::_select_from,
            Args::from([path.clone(), scandir.clone()]),
        )?)?;
        'l35_: while let Some(t34_) = it33_.next()? {
            p_ = t34_;
            y__.give(p_.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _ParentSelector__select_from_32__v(a: &mut [Val]) -> R {
    _ParentSelector__select_from_32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ParentSelector__select_from_32__D: p::FnDef = p::FnDef {
    name: "_select_from",
    qualname: "_ParentSelector._select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal), (S::scandir, p::Kind::Normal)],
};
pub fn _WildcardSelector___init___36(
    mut self_: Val,
    mut pat: Val,
    mut child_parts: Val,
    mut flavour: Val,
    mut case_sensitive: Val,
) -> R {
    p::call_method(
        &__g(15)?,
        S::__init__,
        Args::from([self_.clone(), child_parts.clone(), flavour.clone(), case_sensitive.clone()]),
    )?;
    if case_sensitive.is_none() {
        case_sensitive = p::call(&__g(7)?, Args::from([flavour.clone()]))?;
    }
    let t37_ = p::call(&__g(13)?, Args::from([pat.clone(), case_sensitive.clone()]))?;
    p::set_attr(&self_, S::r#match, t37_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _WildcardSelector___init___36__v(a: &mut [Val]) -> R {
    _WildcardSelector___init___36(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _WildcardSelector___init___36__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_WildcardSelector.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::pat, p::Kind::Normal),
        (S::child_parts, p::Kind::Normal),
        (S::flavour, p::Kind::Normal),
        (S::case_sensitive, p::Kind::Normal),
    ],
};
pub fn _WildcardSelector__select_from_38(mut self_: Val, mut parent_path: Val, mut scandir: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut scandir_it = Val::Unbound;
        let mut entries = Val::Unbound;
        let mut entry = Val::Unbound;
        let mut name = Val::Unbound;
        let mut path = Val::Unbound;
        let mut p_ = Val::Unbound;
        let r40_: R<()> = 'try39_: {
            let cm42_ = p::t!('try39_, p::call(&scandir, Args::from([parent_path.clone()])));
            let t45_ = p::t!('try39_, p::enter(&cm42_));
            let f44_ = 'fin43_: {
                scandir_it = t45_;
                entries = Val::list(p::f!('fin43_, p::to_vec(&scandir_it)));
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::t!('try39_, p::leave(&cm42_, f44_)) {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'try39_ Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r40_ {
            Ok(()) => {
                let mut it46_ = p::iter(&entries)?;
                'l48_: while let Some(t47_) = it46_.next()? {
                    entry = t47_;
                    if p::truthy(&p::attr(&self_, S::dironly)?)? {
                        let r50_: R<()> = 'try49_: {
                            if !p::t!('try49_, p::truthy(&p::t!('try49_, p::call_method(&entry, S::is_dir, Args::default()))))
                            {
                                continue 'l48_;
                            }
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r50_ {
                            Ok(()) => {}
                            Err(e51_) => {
                                if e51_.is(T::OSError) {
                                    continue 'l48_;
                                } else {
                                    return Err(e51_);
                                }
                            }
                        }
                    }
                    name = p::attr(&entry, S::name)?;
                    if p::truthy(&p::call_method(&self_, S::r#match, Args::from([name.clone()]))?)? {
                        path = p::call_method(&parent_path, S::_make_child_relpath, Args::from([name.clone()]))?;
                        let mut it52_ = p::iter(&p::call_method(
                            &p::attr(&self_, S::successor)?,
                            S::_select_from,
                            Args::from([path.clone(), scandir.clone()]),
                        )?)?;
                        'l54_: while let Some(t53_) = it52_.next()? {
                            p_ = t53_;
                            y__.give(p_.clone()).await?;
                        }
                    }
                }
            }
            Err(e41_) => {
                if e41_.is(T::OSError) {
                } else {
                    return Err(e41_);
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _WildcardSelector__select_from_38__v(a: &mut [Val]) -> R {
    _WildcardSelector__select_from_38(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _WildcardSelector__select_from_38__D: p::FnDef = p::FnDef {
    name: "_select_from",
    qualname: "_WildcardSelector._select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal), (S::scandir, p::Kind::Normal)],
};
pub fn _RecursiveWildcardSelector___init___55(
    mut self_: Val,
    mut pat: Val,
    mut child_parts: Val,
    mut flavour: Val,
    mut case_sensitive: Val,
) -> R {
    p::call_method(
        &__g(15)?,
        S::__init__,
        Args::from([self_.clone(), child_parts.clone(), flavour.clone(), case_sensitive.clone()]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _RecursiveWildcardSelector___init___55__v(a: &mut [Val]) -> R {
    _RecursiveWildcardSelector___init___55(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _RecursiveWildcardSelector___init___55__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_RecursiveWildcardSelector.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::pat, p::Kind::Normal),
        (S::child_parts, p::Kind::Normal),
        (S::flavour, p::Kind::Normal),
        (S::case_sensitive, p::Kind::Normal),
    ],
};
pub fn _RecursiveWildcardSelector__iterate_directories_56(mut self_: Val, mut parent_path: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut dirpath = Val::Unbound;
        let mut dirnames = Val::Unbound;
        let mut __ = Val::Unbound;
        let mut dirname = Val::Unbound;
        y__.give(parent_path.clone()).await?;
        let mut it57_ = p::iter(&p::call_method(&parent_path, S::walk, Args::default())?)?;
        'l59_: while let Some(t58_) = it57_.next()? {
            let [t60_, t61_, t62_] = p::unpack::<3>(&t58_)?;
            dirpath = t60_;
            dirnames = t61_;
            __ = t62_;
            let mut it63_ = p::iter(&dirnames)?;
            'l65_: while let Some(t64_) = it63_.next()? {
                dirname = t64_;
                y__.give(p::call_method(&dirpath, S::_make_child_relpath, Args::from([dirname.clone()]))?).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _RecursiveWildcardSelector__iterate_directories_56__v(a: &mut [Val]) -> R {
    _RecursiveWildcardSelector__iterate_directories_56(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _RecursiveWildcardSelector__iterate_directories_56__D: p::FnDef = p::FnDef {
    name: "_iterate_directories",
    qualname: "_RecursiveWildcardSelector._iterate_directories",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal)],
};
pub fn _RecursiveWildcardSelector__select_from_66(mut self_: Val, mut parent_path: Val, mut scandir: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut successor_select = Val::Unbound;
        let mut starting_point = Val::Unbound;
        let mut p_ = Val::Unbound;
        successor_select = p::attr(&p::attr(&self_, S::successor)?, S::_select_from)?;
        let mut it67_ = p::iter(&p::call_method(&self_, S::_iterate_directories, Args::from([parent_path.clone()]))?)?;
        'l69_: while let Some(t68_) = it67_.next()? {
            starting_point = t68_;
            let mut it70_ =
                p::iter(&p::call(&successor_select, Args::from([starting_point.clone(), scandir.clone()]))?)?;
            'l72_: while let Some(t71_) = it70_.next()? {
                p_ = t71_;
                y__.give(p_.clone()).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _RecursiveWildcardSelector__select_from_66__v(a: &mut [Val]) -> R {
    _RecursiveWildcardSelector__select_from_66(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static _RecursiveWildcardSelector__select_from_66__D: p::FnDef = p::FnDef {
    name: "_select_from",
    qualname: "_RecursiveWildcardSelector._select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal), (S::scandir, p::Kind::Normal)],
};
pub fn _DoubleRecursiveWildcardSelector__select_from_73(mut self_: Val, mut parent_path: Val, mut scandir: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut yielded = Val::Unbound;
        let mut p_ = Val::Unbound;
        yielded = Val::set(Default::default());
        let f75_ = 'fin74_: {
            let mut it76_ = p::f!('fin74_, p::iter(&p::f!('fin74_, p::super_call(&p::f!('fin74_, __g(20)), &self_, S::_select_from, Args::from([parent_path.clone(), scandir.clone()])))));
            'l78_: while let Some(t77_) = p::f!('fin74_, it76_.next()) {
                p_ = t77_;
                if !p::f!('fin74_, p::contains(&yielded, &p_)) {
                    p::f!('fin74_, y__.give(p_.clone()).await);
                    p::f!('fin74_, p::call_method(&yielded, S::add, Args::from([p_.clone()])));
                }
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&yielded, S::clear, Args::default())?;
        match f75_ {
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
}
fn _DoubleRecursiveWildcardSelector__select_from_73__v(a: &mut [Val]) -> R {
    _DoubleRecursiveWildcardSelector__select_from_73(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static _DoubleRecursiveWildcardSelector__select_from_73__D: p::FnDef = p::FnDef {
    name: "_select_from",
    qualname: "_DoubleRecursiveWildcardSelector._select_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::parent_path, p::Kind::Normal), (S::scandir, p::Kind::Normal)],
};
pub fn _PathParents___init___79(mut self_: Val, mut path: Val) -> R {
    let t80_ = path.clone();
    p::set_attr(&self_, S::_path, t80_)?;
    let t81_ = p::attr(&path, S::drive)?;
    p::set_attr(&self_, S::_drv, t81_)?;
    let t82_ = p::attr(&path, S::root)?;
    p::set_attr(&self_, S::_root, t82_)?;
    let t83_ = p::attr(&path, S::_tail)?;
    p::set_attr(&self_, S::_tail, t83_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PathParents___init___79__v(a: &mut [Val]) -> R {
    _PathParents___init___79(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PathParents___init___79__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_PathParents.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::path, p::Kind::Normal)],
};
pub fn _PathParents___len___84(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::_tail)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PathParents___len___84__v(a: &mut [Val]) -> R {
    _PathParents___len___84(std::mem::take(&mut a[0]))
}
static _PathParents___len___84__D: p::FnDef = p::FnDef {
    name: "__len__",
    qualname: "_PathParents.__len__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _PathParents___getitem___85(mut self_: Val, mut idx: Val) -> R {
    if p::is_a(&idx, T::Slice) {
        return Ok(Val::tuple({
            let mut v86_: Vec<Val> = vec![];
            let mut it88_ = p::iter(&p::construct(T::Range, {
                let mut a87_ = Args::default();
                a87_.extend(&p::call_method(&idx, S::indices, Args::from([Val::Int(p::len(&self_)?)]))?)?;
                a87_
            })?)?;
            while let Some(t89_) = it88_.next()? {
                let mut i = Val::Unbound;
                i = t89_;
                v86_.push(p::getitem(&self_, &i)?);
            }
            v86_
        }));
    }
    if (p::ge(&idx, p::len(&self_)?)? || p::lt(&idx, &p::neg(p::len(&self_)?)?)?) {
        {
            let e = p::raised(p::construct(T::IndexError, Args::from([idx.clone()]))?);
            return Err(e);
        }
    }
    if p::lt(&idx, 0i64)? {
        p::augment(p::Op::Add, Val::Int(p::len(&self_)?), &mut idx)?;
    }
    return Ok(p::call_method(
        &p::attr(&self_, S::_path)?,
        S::_from_parsed_parts,
        Args::from([
            p::attr(&self_, S::_drv)?,
            p::attr(&self_, S::_root)?,
            p::slice(&p::attr(&self_, S::_tail)?, &Val::None, &p::sub(&p::neg(&idx)?, 1i64)?, &Val::None)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PathParents___getitem___85__v(a: &mut [Val]) -> R {
    _PathParents___getitem___85(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PathParents___getitem___85__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "_PathParents.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::idx, p::Kind::Normal)],
};
pub fn _PathParents___repr___90(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(32),
        S::format,
        Args::from([p::attr(&Val::Class(p::class_of(&p::attr(&self_, S::_path)?)), S::__name__)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PathParents___repr___90__v(a: &mut [Val]) -> R {
    _PathParents___repr___90(std::mem::take(&mut a[0]))
}
static _PathParents___repr___90__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "_PathParents.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath___new___91(mut cls: Val, mut args: Val, mut kwargs: Val) -> R {
    if p::same(&cls, &__g(22)?) {
        cls = (if p::eq_str(&__k(36), "nt")? { __g(24)? } else { __g(23)? });
    }
    return Ok(p::call_method(&__k(33), S::__new__, Args::from([cls.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___new___91__v(a: &mut [Val]) -> R {
    PurePath___new___91(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static PurePath___new___91__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "PurePath.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn PurePath___reduce___92(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, p::attr(&self_, S::parts)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___reduce___92__v(a: &mut [Val]) -> R {
    PurePath___reduce___92(std::mem::take(&mut a[0]))
}
static PurePath___reduce___92__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "PurePath.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath___init___93(mut self_: Val, mut args: Val) -> R {
    let mut paths = Val::Unbound;
    let mut arg = Val::Unbound;
    let mut path = Val::Unbound;
    paths = Val::list(vec![]);
    let mut it94_ = p::iter(&args)?;
    'l96_: while let Some(t95_) = it94_.next()? {
        arg = t95_;
        if p::isinstance(&arg, &__g(22)?)? {
            if !p::same(&p::attr(&arg, S::_flavour)?, &p::attr(&self_, S::_flavour)?) {
                p::call_method(&paths, S::append, Args::from([p::call_method(&arg, S::as_posix, Args::default())?]))?;
            } else {
                p::call_method(&paths, S::extend, Args::from([p::attr(&arg, S::_raw_paths)?]))?;
            }
        } else {
            let r98_: R<()> = 'try97_: {
                path = p::t!('try97_, p::os::fspath(Args::from([arg.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r98_ {
                Ok(()) => {}
                Err(e99_) => {
                    if e99_.is(T::TypeError) {
                        path = arg.clone();
                    } else {
                        return Err(e99_);
                    }
                }
            }
            if !p::is_a(&path, T::Str) {
                {
                    let e = p::raised(p::construct(
                        T::TypeError,
                        Args::from([{
                            let mut s100_ = String::new();
                            s100_.push_str("argument should be a str or an os.PathLike object where __fspath__ returns a str, not ");
                            p::piece(&mut s100_, &p::attr(&Val::Class(p::class_of(&path)), S::__name__)?, 'r', "")?;
                            Val::str(s100_)
                        }]),
                    )?);
                    return Err(e);
                }
            }
            p::call_method(&paths, S::append, Args::from([path.clone()]))?;
        }
    }
    let t101_ = paths.clone();
    p::set_attr(&self_, S::_raw_paths, t101_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___init___93__v(a: &mut [Val]) -> R {
    PurePath___init___93(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___init___93__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "PurePath.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn PurePath_with_segments_102(mut self_: Val, mut pathsegments: Val) -> R {
    return Ok(p::call(&Val::Class(p::class_of(&self_)), {
        let mut a103_ = Args::default();
        a103_.extend(&pathsegments)?;
        a103_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_with_segments_102__v(a: &mut [Val]) -> R {
    PurePath_with_segments_102(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath_with_segments_102__D: p::FnDef = p::FnDef {
    name: "with_segments",
    qualname: "PurePath.with_segments",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pathsegments, p::Kind::Rest)],
};
pub fn PurePath__parse_path_104(mut cls: Val, mut path: Val) -> R {
    let mut sep = Val::Unbound;
    let mut altsep = Val::Unbound;
    let mut drv = Val::Unbound;
    let mut root = Val::Unbound;
    let mut rel = Val::Unbound;
    let mut drv_parts = Val::Unbound;
    let mut parsed = Val::Unbound;
    if !p::truthy(&path)? {
        return Ok(Val::tuple([__k(37), __k(37), Val::list(vec![])]));
    }
    sep = p::attr(&p::attr(&cls, S::_flavour)?, S::sep)?;
    altsep = p::attr(&p::attr(&cls, S::_flavour)?, S::altsep)?;
    if p::truthy(&altsep)? {
        path = p::call_method(&path, S::replace, Args::from([altsep.clone(), sep.clone()]))?;
    }
    let t105_ = p::call_method(&p::attr(&cls, S::_flavour)?, S::splitroot, Args::from([path.clone()]))?;
    let [t106_, t107_, t108_] = p::unpack::<3>(&t105_)?;
    drv = t106_;
    root = t107_;
    rel = t108_;
    if (!p::truthy(&root)?
        && p::truthy(&p::call_method(&drv, S::startswith, Args::from([sep.clone()]))?)?
        && !p::truthy(&p::call_method(&drv, S::endswith, Args::from([sep.clone()]))?)?)
    {
        drv_parts = p::call_method(&drv, S::split, Args::from([sep.clone()]))?;
        if (p::eq(p::len(&drv_parts)?, 4i64)? && !p::contains(&__k(38), &p::at(&drv_parts, 2i64)?)?) {
            root = sep.clone();
        } else {
            if p::eq(p::len(&drv_parts)?, 6i64)? {
                root = sep.clone();
            }
        }
    }
    parsed = {
        let mut v109_: Vec<Val> = vec![];
        let mut it110_ = p::iter(&p::call_method(&rel, S::split, Args::from([sep.clone()]))?)?;
        while let Some(t111_) = it110_.next()? {
            let mut x = Val::Unbound;
            x = t111_;
            if !(p::truthy(&x)? && !p::eq_str(&x, ".")?) {
                continue;
            }
            v109_.push(p::os::sys::intern(Args::from([Val::Str(p::str(&x)?)]))?);
        }
        Val::list(v109_)
    };
    return Ok(Val::tuple([drv.clone(), root.clone(), parsed.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__parse_path_104__v(a: &mut [Val]) -> R {
    PurePath__parse_path_104(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath__parse_path_104__D: p::FnDef = p::FnDef {
    name: "_parse_path",
    qualname: "PurePath._parse_path",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::path, p::Kind::Normal)],
};
pub fn PurePath__load_parts_112(mut self_: Val) -> R {
    let mut paths = Val::Unbound;
    let mut path = Val::Unbound;
    let mut drv = Val::Unbound;
    let mut root = Val::Unbound;
    let mut tail = Val::Unbound;
    paths = p::attr(&self_, S::_raw_paths)?;
    if p::eq(p::len(&paths)?, 0i64)? {
        path = __k(37);
    } else {
        if p::eq(p::len(&paths)?, 1i64)? {
            path = p::at(&paths, 0i64)?;
        } else {
            path = p::call_method(&p::attr(&self_, S::_flavour)?, S::join, {
                let mut a113_ = Args::default();
                a113_.extend(&paths)?;
                a113_
            })?;
        }
    }
    let t114_ = p::call_method(&self_, S::_parse_path, Args::from([path.clone()]))?;
    let [t115_, t116_, t117_] = p::unpack::<3>(&t114_)?;
    drv = t115_;
    root = t116_;
    tail = t117_;
    let t118_ = drv.clone();
    p::set_attr(&self_, S::_drv, t118_)?;
    let t119_ = root.clone();
    p::set_attr(&self_, S::_root, t119_)?;
    let t120_ = tail.clone();
    p::set_attr(&self_, S::_tail_cached, t120_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__load_parts_112__v(a: &mut [Val]) -> R {
    PurePath__load_parts_112(std::mem::take(&mut a[0]))
}
static PurePath__load_parts_112__D: p::FnDef = p::FnDef {
    name: "_load_parts",
    qualname: "PurePath._load_parts",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath__from_parsed_parts_121(mut self_: Val, mut drv: Val, mut root: Val, mut tail: Val) -> R {
    let mut path_str = Val::Unbound;
    let mut path = Val::Unbound;
    path_str = p::call_method(&self_, S::_format_parsed_parts, Args::from([drv.clone(), root.clone(), tail.clone()]))?;
    path = p::call_method(&self_, S::with_segments, Args::from([path_str.clone()]))?;
    let t122_ = {
        let t123_ = path_str.clone();
        if !p::truthy(&t123_)? { __k(40) } else { t123_ }
    };
    p::set_attr(&path, S::_str, t122_)?;
    let t124_ = drv.clone();
    p::set_attr(&path, S::_drv, t124_)?;
    let t125_ = root.clone();
    p::set_attr(&path, S::_root, t125_)?;
    let t126_ = tail.clone();
    p::set_attr(&path, S::_tail_cached, t126_)?;
    return Ok(path.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__from_parsed_parts_121__v(a: &mut [Val]) -> R {
    PurePath__from_parsed_parts_121(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static PurePath__from_parsed_parts_121__D: p::FnDef = p::FnDef {
    name: "_from_parsed_parts",
    qualname: "PurePath._from_parsed_parts",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::drv, p::Kind::Normal),
        (S::root, p::Kind::Normal),
        (S::tail, p::Kind::Normal),
    ],
};
pub fn PurePath__format_parsed_parts_127(mut cls: Val, mut drv: Val, mut root: Val, mut tail: Val) -> R {
    if (p::truthy(&drv)? || p::truthy(&root)?) {
        return Ok(p::add(
            &p::add(&drv, &root)?,
            &p::call_method(&p::attr(&p::attr(&cls, S::_flavour)?, S::sep)?, S::join, Args::from([tail.clone()]))?,
        )?);
    } else {
        if (p::truthy(&tail)?
            && p::truthy(&p::at(
                &p::call_method(&p::attr(&cls, S::_flavour)?, S::splitdrive, Args::from([p::at(&tail, 0i64)?]))?,
                0i64,
            )?)?)
        {
            tail = p::add(&Val::list(vec![__k(40)]), &tail)?;
        }
    }
    return Ok(p::call_method(&p::attr(&p::attr(&cls, S::_flavour)?, S::sep)?, S::join, Args::from([tail.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__format_parsed_parts_127__v(a: &mut [Val]) -> R {
    PurePath__format_parsed_parts_127(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static PurePath__format_parsed_parts_127__D: p::FnDef = p::FnDef {
    name: "_format_parsed_parts",
    qualname: "PurePath._format_parsed_parts",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::drv, p::Kind::Normal),
        (S::root, p::Kind::Normal),
        (S::tail, p::Kind::Normal),
    ],
};
pub fn PurePath___str___128(mut self_: Val) -> R {
    let r130_: R<()> = 'try129_: {
        return Ok(p::t!('try129_, p::attr(&self_, S::_str)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r130_ {
        Ok(()) => {}
        Err(e131_) => {
            if e131_.is(T::AttributeError) {
                let t132_ = {
                    let t133_ = p::call_method(
                        &self_,
                        S::_format_parsed_parts,
                        Args::from([p::attr(&self_, S::drive)?, p::attr(&self_, S::root)?, p::attr(&self_, S::_tail)?]),
                    )?;
                    if !p::truthy(&t133_)? { __k(40) } else { t133_ }
                };
                p::set_attr(&self_, S::_str, t132_)?;
                return Ok(p::attr(&self_, S::_str)?);
            } else {
                return Err(e131_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___str___128__v(a: &mut [Val]) -> R {
    PurePath___str___128(std::mem::take(&mut a[0]))
}
static PurePath___str___128__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "PurePath.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath___fspath___134(mut self_: Val) -> R {
    return Ok(Val::Str(p::str(&self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___fspath___134__v(a: &mut [Val]) -> R {
    PurePath___fspath___134(std::mem::take(&mut a[0]))
}
static PurePath___fspath___134__D: p::FnDef = p::FnDef {
    name: "__fspath__",
    qualname: "PurePath.__fspath__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath_as_posix_135(mut self_: Val) -> R {
    let mut f = Val::Unbound;
    f = p::attr(&self_, S::_flavour)?;
    return Ok(p::call_method(&Val::Str(p::str(&self_)?), S::replace, Args::from([p::attr(&f, S::sep)?, __k(15)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_as_posix_135__v(a: &mut [Val]) -> R {
    PurePath_as_posix_135(std::mem::take(&mut a[0]))
}
static PurePath_as_posix_135__D: p::FnDef = p::FnDef {
    name: "as_posix",
    qualname: "PurePath.as_posix",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath___bytes___136(mut self_: Val) -> R {
    return Ok(p::os::fsencode(Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___bytes___136__v(a: &mut [Val]) -> R {
    PurePath___bytes___136(std::mem::take(&mut a[0]))
}
static PurePath___bytes___136__D: p::FnDef = p::FnDef {
    name: "__bytes__",
    qualname: "PurePath.__bytes__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath___repr___137(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(41),
        S::format,
        Args::from([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::call_method(&self_, S::as_posix, Args::default())?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___repr___137__v(a: &mut [Val]) -> R {
    PurePath___repr___137(std::mem::take(&mut a[0]))
}
static PurePath___repr___137__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "PurePath.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath_as_uri_138(mut self_: Val) -> R {
    let mut drive = Val::Unbound;
    let mut prefix = Val::Unbound;
    let mut path = Val::Unbound;
    if !p::truthy(&p::call_method(&self_, S::is_absolute, Args::default())?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(42)]))?);
            return Err(e);
        }
    }
    drive = p::attr(&self_, S::drive)?;
    if (p::eq(p::len(&drive)?, 2i64)? && p::eq_str(&p::at(&drive, 1i64)?, ":")?) {
        prefix = p::add(&__k(43), &drive)?;
        path =
            p::slice(&p::call_method(&self_, S::as_posix, Args::default())?, &Val::Int(2i64), &Val::None, &Val::None)?;
    } else {
        if p::truthy(&drive)? {
            prefix = __k(44);
            path = p::call_method(&self_, S::as_posix, Args::default())?;
        } else {
            prefix = __k(45);
            path = Val::Str(p::str(&self_)?);
        }
    }
    return Ok(p::add(
        &prefix,
        &crate::urllib::parse::quote_from_bytes(p::os::fsencode(Args::from([path.clone()]))?, __k(15))?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_as_uri_138__v(a: &mut [Val]) -> R {
    PurePath_as_uri_138(std::mem::take(&mut a[0]))
}
static PurePath_as_uri_138__D: p::FnDef =
    p::FnDef { name: "as_uri", qualname: "PurePath.as_uri", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath__str_normcase_139(mut self_: Val) -> R {
    let r141_: R<()> = 'try140_: {
        return Ok(p::t!('try140_, p::attr(&self_, S::_str_normcase_cached)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r141_ {
        Ok(()) => {}
        Err(e142_) => {
            if e142_.is(T::AttributeError) {
                if p::truthy(&p::call(&__g(7)?, Args::from([p::attr(&self_, S::_flavour)?]))?)? {
                    let t143_ = Val::Str(p::str(&self_)?);
                    p::set_attr(&self_, S::_str_normcase_cached, t143_)?;
                } else {
                    let t144_ = p::call_method(&Val::Str(p::str(&self_)?), S::lower, Args::default())?;
                    p::set_attr(&self_, S::_str_normcase_cached, t144_)?;
                }
                return Ok(p::attr(&self_, S::_str_normcase_cached)?);
            } else {
                return Err(e142_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__str_normcase_139__v(a: &mut [Val]) -> R {
    PurePath__str_normcase_139(std::mem::take(&mut a[0]))
}
static PurePath__str_normcase_139__D: p::FnDef = p::FnDef {
    name: "_str_normcase",
    qualname: "PurePath._str_normcase",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath__parts_normcase_145(mut self_: Val) -> R {
    let r147_: R<()> = 'try146_: {
        return Ok(p::t!('try146_, p::attr(&self_, S::_parts_normcase_cached)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r147_ {
        Ok(()) => {}
        Err(e148_) => {
            if e148_.is(T::AttributeError) {
                let t149_ = p::call_method(
                    &p::attr(&self_, S::_str_normcase)?,
                    S::split,
                    Args::from([p::attr(&p::attr(&self_, S::_flavour)?, S::sep)?]),
                )?;
                p::set_attr(&self_, S::_parts_normcase_cached, t149_)?;
                return Ok(p::attr(&self_, S::_parts_normcase_cached)?);
            } else {
                return Err(e148_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__parts_normcase_145__v(a: &mut [Val]) -> R {
    PurePath__parts_normcase_145(std::mem::take(&mut a[0]))
}
static PurePath__parts_normcase_145__D: p::FnDef = p::FnDef {
    name: "_parts_normcase",
    qualname: "PurePath._parts_normcase",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath__lines_150(mut self_: Val) -> R {
    let mut path_str = Val::Unbound;
    let mut trans = Val::Unbound;
    let r152_: R<()> = 'try151_: {
        return Ok(p::t!('try151_, p::attr(&self_, S::_lines_cached)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r152_ {
        Ok(()) => {}
        Err(e153_) => {
            if e153_.is(T::AttributeError) {
                path_str = Val::Str(p::str(&self_)?);
                if p::eq_str(&path_str, ".")? {
                    let t154_ = __k(37);
                    p::set_attr(&self_, S::_lines_cached, t154_)?;
                } else {
                    trans = p::getitem(&__g(11)?, &p::attr(&p::attr(&self_, S::_flavour)?, S::sep)?)?;
                    let t155_ = p::call_method(&path_str, S::translate, Args::from([trans.clone()]))?;
                    p::set_attr(&self_, S::_lines_cached, t155_)?;
                }
                return Ok(p::attr(&self_, S::_lines_cached)?);
            } else {
                return Err(e153_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__lines_150__v(a: &mut [Val]) -> R {
    PurePath__lines_150(std::mem::take(&mut a[0]))
}
static PurePath__lines_150__D: p::FnDef =
    p::FnDef { name: "_lines", qualname: "PurePath._lines", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath___eq___156(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(22)?)? {
        return Ok(Val::NotImplemented);
    }
    return Ok({
        let t157_ = p::eq_v(&p::attr(&self_, S::_str_normcase)?, &p::attr(&other, S::_str_normcase)?)?;
        if p::truthy(&t157_)? {
            Val::Bool(p::same(&p::attr(&self_, S::_flavour)?, &p::attr(&other, S::_flavour)?))
        } else {
            t157_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___eq___156__v(a: &mut [Val]) -> R {
    PurePath___eq___156(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___eq___156__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "PurePath.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn PurePath___hash___158(mut self_: Val) -> R {
    let r160_: R<()> = 'try159_: {
        return Ok(p::t!('try159_, p::attr(&self_, S::_hash)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r160_ {
        Ok(()) => {}
        Err(e161_) => {
            if e161_.is(T::AttributeError) {
                let t162_ = Val::Int(p::hash_of(&p::attr(&self_, S::_str_normcase)?)?);
                p::set_attr(&self_, S::_hash, t162_)?;
                return Ok(p::attr(&self_, S::_hash)?);
            } else {
                return Err(e161_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___hash___158__v(a: &mut [Val]) -> R {
    PurePath___hash___158(std::mem::take(&mut a[0]))
}
static PurePath___hash___158__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "PurePath.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath___lt___163(mut self_: Val, mut other: Val) -> R {
    if (!p::isinstance(&other, &__g(22)?)? || !p::same(&p::attr(&self_, S::_flavour)?, &p::attr(&other, S::_flavour)?))
    {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::lt_v(&p::attr(&self_, S::_parts_normcase)?, &p::attr(&other, S::_parts_normcase)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___lt___163__v(a: &mut [Val]) -> R {
    PurePath___lt___163(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___lt___163__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "PurePath.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn PurePath___le___164(mut self_: Val, mut other: Val) -> R {
    if (!p::isinstance(&other, &__g(22)?)? || !p::same(&p::attr(&self_, S::_flavour)?, &p::attr(&other, S::_flavour)?))
    {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::le_v(&p::attr(&self_, S::_parts_normcase)?, &p::attr(&other, S::_parts_normcase)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___le___164__v(a: &mut [Val]) -> R {
    PurePath___le___164(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___le___164__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "PurePath.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn PurePath___gt___165(mut self_: Val, mut other: Val) -> R {
    if (!p::isinstance(&other, &__g(22)?)? || !p::same(&p::attr(&self_, S::_flavour)?, &p::attr(&other, S::_flavour)?))
    {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::gt_v(&p::attr(&self_, S::_parts_normcase)?, &p::attr(&other, S::_parts_normcase)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___gt___165__v(a: &mut [Val]) -> R {
    PurePath___gt___165(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___gt___165__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "PurePath.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn PurePath___ge___166(mut self_: Val, mut other: Val) -> R {
    if (!p::isinstance(&other, &__g(22)?)? || !p::same(&p::attr(&self_, S::_flavour)?, &p::attr(&other, S::_flavour)?))
    {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::ge_v(&p::attr(&self_, S::_parts_normcase)?, &p::attr(&other, S::_parts_normcase)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___ge___166__v(a: &mut [Val]) -> R {
    PurePath___ge___166(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___ge___166__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "PurePath.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn PurePath_drive_167(mut self_: Val) -> R {
    let r169_: R<()> = 'try168_: {
        return Ok(p::t!('try168_, p::attr(&self_, S::_drv)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r169_ {
        Ok(()) => {}
        Err(e170_) => {
            if e170_.is(T::AttributeError) {
                p::call_method(&self_, S::_load_parts, Args::default())?;
                return Ok(p::attr(&self_, S::_drv)?);
            } else {
                return Err(e170_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_drive_167__v(a: &mut [Val]) -> R {
    PurePath_drive_167(std::mem::take(&mut a[0]))
}
static PurePath_drive_167__D: p::FnDef =
    p::FnDef { name: "drive", qualname: "PurePath.drive", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_root_171(mut self_: Val) -> R {
    let r173_: R<()> = 'try172_: {
        return Ok(p::t!('try172_, p::attr(&self_, S::_root)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r173_ {
        Ok(()) => {}
        Err(e174_) => {
            if e174_.is(T::AttributeError) {
                p::call_method(&self_, S::_load_parts, Args::default())?;
                return Ok(p::attr(&self_, S::_root)?);
            } else {
                return Err(e174_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_root_171__v(a: &mut [Val]) -> R {
    PurePath_root_171(std::mem::take(&mut a[0]))
}
static PurePath_root_171__D: p::FnDef =
    p::FnDef { name: "root", qualname: "PurePath.root", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath__tail_175(mut self_: Val) -> R {
    let r177_: R<()> = 'try176_: {
        return Ok(p::t!('try176_, p::attr(&self_, S::_tail_cached)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r177_ {
        Ok(()) => {}
        Err(e178_) => {
            if e178_.is(T::AttributeError) {
                p::call_method(&self_, S::_load_parts, Args::default())?;
                return Ok(p::attr(&self_, S::_tail_cached)?);
            } else {
                return Err(e178_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath__tail_175__v(a: &mut [Val]) -> R {
    PurePath__tail_175(std::mem::take(&mut a[0]))
}
static PurePath__tail_175__D: p::FnDef =
    p::FnDef { name: "_tail", qualname: "PurePath._tail", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_anchor_179(mut self_: Val) -> R {
    let mut anchor = Val::Unbound;
    anchor = p::add(&p::attr(&self_, S::drive)?, &p::attr(&self_, S::root)?)?;
    return Ok(anchor.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_anchor_179__v(a: &mut [Val]) -> R {
    PurePath_anchor_179(std::mem::take(&mut a[0]))
}
static PurePath_anchor_179__D: p::FnDef =
    p::FnDef { name: "anchor", qualname: "PurePath.anchor", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_name_180(mut self_: Val) -> R {
    let mut tail = Val::Unbound;
    tail = p::attr(&self_, S::_tail)?;
    if !p::truthy(&tail)? {
        return Ok(__k(37));
    }
    return Ok(p::at(&tail, (-1i64))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_name_180__v(a: &mut [Val]) -> R {
    PurePath_name_180(std::mem::take(&mut a[0]))
}
static PurePath_name_180__D: p::FnDef =
    p::FnDef { name: "name", qualname: "PurePath.name", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_suffix_181(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    let mut i = Val::Unbound;
    name = p::attr(&self_, S::name)?;
    i = p::call_method(&name, S::rfind, Args::from([__k(40)]))?;
    if ({
        let t182_ = 0i64;
        let t183_ = i.clone();
        if !p::lt(t182_, &t183_)? { false } else { p::lt(&t183_, &p::sub(p::len(&name)?, 1i64)?)? }
    }) {
        return Ok(p::slice(&name, &i, &Val::None, &Val::None)?);
    } else {
        return Ok(__k(37));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_suffix_181__v(a: &mut [Val]) -> R {
    PurePath_suffix_181(std::mem::take(&mut a[0]))
}
static PurePath_suffix_181__D: p::FnDef =
    p::FnDef { name: "suffix", qualname: "PurePath.suffix", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_suffixes_184(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    name = p::attr(&self_, S::name)?;
    if p::truthy(&p::call_method(&name, S::endswith, Args::from([__k(40)]))?)? {
        return Ok(Val::list(vec![]));
    }
    name = p::call_method(&name, S::lstrip, Args::from([__k(40)]))?;
    return Ok({
        let mut v185_: Vec<Val> = vec![];
        let mut it186_ = p::iter(&p::slice(
            &p::call_method(&name, S::split, Args::from([__k(40)]))?,
            &Val::Int(1i64),
            &Val::None,
            &Val::None,
        )?)?;
        while let Some(t187_) = it186_.next()? {
            let mut suffix = Val::Unbound;
            suffix = t187_;
            v185_.push(p::add(&__k(40), &suffix)?);
        }
        Val::list(v185_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_suffixes_184__v(a: &mut [Val]) -> R {
    PurePath_suffixes_184(std::mem::take(&mut a[0]))
}
static PurePath_suffixes_184__D: p::FnDef = p::FnDef {
    name: "suffixes",
    qualname: "PurePath.suffixes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath_stem_188(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    let mut i = Val::Unbound;
    name = p::attr(&self_, S::name)?;
    i = p::call_method(&name, S::rfind, Args::from([__k(40)]))?;
    if ({
        let t189_ = 0i64;
        let t190_ = i.clone();
        if !p::lt(t189_, &t190_)? { false } else { p::lt(&t190_, &p::sub(p::len(&name)?, 1i64)?)? }
    }) {
        return Ok(p::slice(&name, &Val::None, &i, &Val::None)?);
    } else {
        return Ok(name.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_stem_188__v(a: &mut [Val]) -> R {
    PurePath_stem_188(std::mem::take(&mut a[0]))
}
static PurePath_stem_188__D: p::FnDef =
    p::FnDef { name: "stem", qualname: "PurePath.stem", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_with_name_191(mut self_: Val, mut name: Val) -> R {
    let mut f = Val::Unbound;
    if !p::truthy(&p::attr(&self_, S::name)?)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(47), &Val::tuple([self_.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    f = p::attr(&self_, S::_flavour)?;
    if (!p::truthy(&name)?
        || p::contains(&name, &p::attr(&f, S::sep)?)?
        || (p::truthy(&p::attr(&f, S::altsep)?)? && p::contains(&name, &p::attr(&f, S::altsep)?)?)
        || p::eq_str(&name, ".")?)
    {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(48), &name)?]))?);
            return Err(e);
        }
    }
    return Ok(p::call_method(
        &self_,
        S::_from_parsed_parts,
        Args::from([
            p::attr(&self_, S::drive)?,
            p::attr(&self_, S::root)?,
            p::add(
                &p::slice(&p::attr(&self_, S::_tail)?, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                &Val::list(vec![name.clone()]),
            )?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_with_name_191__v(a: &mut [Val]) -> R {
    PurePath_with_name_191(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath_with_name_191__D: p::FnDef = p::FnDef {
    name: "with_name",
    qualname: "PurePath.with_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn PurePath_with_stem_192(mut self_: Val, mut stem: Val) -> R {
    return Ok(p::call_method(&self_, S::with_name, Args::from([p::add(&stem, &p::attr(&self_, S::suffix)?)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_with_stem_192__v(a: &mut [Val]) -> R {
    PurePath_with_stem_192(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath_with_stem_192__D: p::FnDef = p::FnDef {
    name: "with_stem",
    qualname: "PurePath.with_stem",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::stem, p::Kind::Normal)],
};
pub fn PurePath_with_suffix_193(mut self_: Val, mut suffix: Val) -> R {
    let mut f = Val::Unbound;
    let mut name = Val::Unbound;
    let mut old_suffix = Val::Unbound;
    f = p::attr(&self_, S::_flavour)?;
    if (p::contains(&suffix, &p::attr(&f, S::sep)?)?
        || (p::truthy(&p::attr(&f, S::altsep)?)? && p::contains(&suffix, &p::attr(&f, S::altsep)?)?))
    {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(49), &Val::tuple([suffix.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if ((p::truthy(&suffix)? && !p::truthy(&p::call_method(&suffix, S::startswith, Args::from([__k(40)]))?)?)
        || p::eq_str(&suffix, ".")?)
    {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(49), &suffix)?]))?);
            return Err(e);
        }
    }
    name = p::attr(&self_, S::name)?;
    if !p::truthy(&name)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(47), &Val::tuple([self_.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    old_suffix = p::attr(&self_, S::suffix)?;
    if !p::truthy(&old_suffix)? {
        name = p::add(&name, &suffix)?;
    } else {
        name = p::add(&p::slice(&name, &Val::None, &p::neg(p::len(&old_suffix)?)?, &Val::None)?, &suffix)?;
    }
    return Ok(p::call_method(
        &self_,
        S::_from_parsed_parts,
        Args::from([
            p::attr(&self_, S::drive)?,
            p::attr(&self_, S::root)?,
            p::add(
                &p::slice(&p::attr(&self_, S::_tail)?, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                &Val::list(vec![name.clone()]),
            )?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_with_suffix_193__v(a: &mut [Val]) -> R {
    PurePath_with_suffix_193(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath_with_suffix_193__D: p::FnDef = p::FnDef {
    name: "with_suffix",
    qualname: "PurePath.with_suffix",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::suffix, p::Kind::Normal)],
};
pub fn PurePath_relative_to_194(mut self_: Val, mut other: Val, mut _deprecated: Val, mut walk_up: Val) -> R {
    let mut msg = Val::Unbound;
    let mut step = Val::Unbound;
    let mut path = Val::Unbound;
    let mut parts = Val::Unbound;
    if p::truthy(&_deprecated)? {
        msg = __k(50);
        p::weak::warnings::_deprecated(Args::from([__k(51), msg.clone()]).with(S::remove, __k(52)))?;
    }
    other = p::call_method(&self_, S::with_segments, {
        let mut a195_ = Args::default();
        a195_.push(other.clone());
        a195_.extend(&_deprecated)?;
        a195_
    })?;
    let mut it196_ = p::builtins::enumerate(
        &p::add(&Val::list(vec![other.clone()]), &Val::list(p::to_vec(&p::attr(&other, S::parents)?)?))?,
        &Val::Unbound,
    )?;
    'e199_: {
        'l198_: while let Some(t197_) = it196_.next()? {
            let [t200_, t201_] = p::unpack::<2>(&t197_)?;
            step = t200_;
            path = t201_;
            if p::truthy(&p::call_method(&self_, S::is_relative_to, Args::from([path.clone()]))?)? {
                break 'e199_;
            } else {
                if !p::truthy(&walk_up)? {
                    {
                        let e = p::raised(p::construct(
                            T::ValueError,
                            Args::from([{
                                let mut s202_ = String::new();
                                p::piece(&mut s202_, &Val::Str(p::str(&self_)?), 'r', "")?;
                                s202_.push_str(" is not in the subpath of ");
                                p::piece(&mut s202_, &Val::Str(p::str(&other)?), 'r', "")?;
                                Val::str(s202_)
                            }]),
                        )?);
                        return Err(e);
                    }
                } else {
                    if p::eq_str(&p::attr(&path, S::name)?, "..")? {
                        {
                            let e = p::raised(p::construct(
                                T::ValueError,
                                Args::from([{
                                    let mut s203_ = String::new();
                                    s203_.push_str("'..' segment in ");
                                    p::piece(&mut s203_, &Val::Str(p::str(&other)?), 'r', "")?;
                                    s203_.push_str(" cannot be walked");
                                    Val::str(s203_)
                                }]),
                            )?);
                            return Err(e);
                        }
                    }
                }
            }
        }
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s204_ = String::new();
                    p::piece(&mut s204_, &Val::Str(p::str(&self_)?), 'r', "")?;
                    s204_.push_str(" and ");
                    p::piece(&mut s204_, &Val::Str(p::str(&other)?), 'r', "")?;
                    s204_.push_str(" have different anchors");
                    Val::str(s204_)
                }]),
            )?);
            return Err(e);
        }
    }
    parts = p::add(
        &p::mul(&Val::list(vec![__k(29)]), &(*p::bound(&step, "step")?))?,
        &p::slice(
            &p::attr(&self_, S::_tail)?,
            &Val::Int(p::len(&p::attr(&(*p::bound(&path, "path")?), S::_tail)?)?),
            &Val::None,
            &Val::None,
        )?,
    )?;
    return Ok(p::call_method(&self_, S::with_segments, {
        let mut a205_ = Args::default();
        a205_.extend(&parts)?;
        a205_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_relative_to_194__v(a: &mut [Val]) -> R {
    PurePath_relative_to_194(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static PurePath_relative_to_194__D: p::FnDef = p::FnDef {
    name: "relative_to",
    qualname: "PurePath.relative_to",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::PositionalOnly),
        (S::other, p::Kind::PositionalOnly),
        (S::_deprecated, p::Kind::Rest),
        (S::walk_up, p::Kind::KeywordOnly),
    ],
};
pub fn PurePath_is_relative_to_206(mut self_: Val, mut other: Val, mut _deprecated: Val) -> R {
    let mut msg = Val::Unbound;
    if p::truthy(&_deprecated)? {
        msg = __k(53);
        p::weak::warnings::_deprecated(Args::from([__k(54), msg.clone()]).with(S::remove, __k(52)))?;
    }
    other = p::call_method(&self_, S::with_segments, {
        let mut a207_ = Args::default();
        a207_.push(other.clone());
        a207_.extend(&_deprecated)?;
        a207_
    })?;
    return Ok({
        let t208_ = p::eq_v(&other, &self_)?;
        if !p::truthy(&t208_)? { Val::Bool(p::contains(&p::attr(&self_, S::parents)?, &other)?) } else { t208_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_is_relative_to_206__v(a: &mut [Val]) -> R {
    PurePath_is_relative_to_206(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static PurePath_is_relative_to_206__D: p::FnDef = p::FnDef {
    name: "is_relative_to",
    qualname: "PurePath.is_relative_to",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::PositionalOnly),
        (S::other, p::Kind::PositionalOnly),
        (S::_deprecated, p::Kind::Rest),
    ],
};
pub fn PurePath_parts_209(mut self_: Val) -> R {
    if (p::truthy(&p::attr(&self_, S::drive)?)? || p::truthy(&p::attr(&self_, S::root)?)?) {
        return Ok(p::add(
            &Val::tuple([p::add(&p::attr(&self_, S::drive)?, &p::attr(&self_, S::root)?)?]),
            &p::construct(T::Tuple, Args::from([p::attr(&self_, S::_tail)?]))?,
        )?);
    } else {
        return Ok(p::construct(T::Tuple, Args::from([p::attr(&self_, S::_tail)?]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_parts_209__v(a: &mut [Val]) -> R {
    PurePath_parts_209(std::mem::take(&mut a[0]))
}
static PurePath_parts_209__D: p::FnDef =
    p::FnDef { name: "parts", qualname: "PurePath.parts", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_joinpath_210(mut self_: Val, mut pathsegments: Val) -> R {
    return Ok(p::call_method(&self_, S::with_segments, {
        let mut a211_ = Args::default();
        a211_.push(self_.clone());
        a211_.extend(&pathsegments)?;
        a211_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_joinpath_210__v(a: &mut [Val]) -> R {
    PurePath_joinpath_210(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath_joinpath_210__D: p::FnDef = p::FnDef {
    name: "joinpath",
    qualname: "PurePath.joinpath",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pathsegments, p::Kind::Rest)],
};
pub fn PurePath___truediv___212(mut self_: Val, mut key: Val) -> R {
    let r214_: R<()> = 'try213_: {
        return Ok(p::t!('try213_, p::call_method(&self_, S::joinpath, Args::from([key.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r214_ {
        Ok(()) => {}
        Err(e215_) => {
            if e215_.is(T::TypeError) {
                return Ok(Val::NotImplemented);
            } else {
                return Err(e215_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___truediv___212__v(a: &mut [Val]) -> R {
    PurePath___truediv___212(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___truediv___212__D: p::FnDef = p::FnDef {
    name: "__truediv__",
    qualname: "PurePath.__truediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal)],
};
pub fn PurePath___rtruediv___216(mut self_: Val, mut key: Val) -> R {
    let r218_: R<()> = 'try217_: {
        return Ok(p::t!('try217_, p::call_method(&self_, S::with_segments, Args::from([key.clone(), self_.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r218_ {
        Ok(()) => {}
        Err(e219_) => {
            if e219_.is(T::TypeError) {
                return Ok(Val::NotImplemented);
            } else {
                return Err(e219_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath___rtruediv___216__v(a: &mut [Val]) -> R {
    PurePath___rtruediv___216(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static PurePath___rtruediv___216__D: p::FnDef = p::FnDef {
    name: "__rtruediv__",
    qualname: "PurePath.__rtruediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal)],
};
pub fn PurePath_parent_220(mut self_: Val) -> R {
    let mut drv = Val::Unbound;
    let mut root = Val::Unbound;
    let mut tail = Val::Unbound;
    drv = p::attr(&self_, S::drive)?;
    root = p::attr(&self_, S::root)?;
    tail = p::attr(&self_, S::_tail)?;
    if !p::truthy(&tail)? {
        return Ok(self_.clone());
    }
    return Ok(p::call_method(
        &self_,
        S::_from_parsed_parts,
        Args::from([drv.clone(), root.clone(), p::slice(&tail, &Val::None, &Val::Int((-1i64)), &Val::None)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_parent_220__v(a: &mut [Val]) -> R {
    PurePath_parent_220(std::mem::take(&mut a[0]))
}
static PurePath_parent_220__D: p::FnDef =
    p::FnDef { name: "parent", qualname: "PurePath.parent", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_parents_221(mut self_: Val) -> R {
    return Ok(p::call(&__g(21)?, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_parents_221__v(a: &mut [Val]) -> R {
    PurePath_parents_221(std::mem::take(&mut a[0]))
}
static PurePath_parents_221__D: p::FnDef =
    p::FnDef { name: "parents", qualname: "PurePath.parents", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn PurePath_is_absolute_222(mut self_: Val) -> R {
    let mut path = Val::Unbound;
    if p::same(&p::attr(&self_, S::_flavour)?, &crate::ntpath::module()) {
        return Ok(Val::Bool(p::truthy(&{
            let t223_ = p::attr(&self_, S::drive)?;
            if p::truthy(&t223_)? { p::attr(&self_, S::root)? } else { t223_ }
        })?));
    } else {
        if p::same(&p::attr(&self_, S::_flavour)?, &crate::posixpath::module()) {
            let mut it224_ = p::iter(&p::attr(&self_, S::_raw_paths)?)?;
            'l226_: while let Some(t225_) = it224_.next()? {
                path = t225_;
                if p::truthy(&p::call_method(&path, S::startswith, Args::from([__k(15)]))?)? {
                    return Ok(Val::Bool(true));
                }
            }
            return Ok(Val::Bool(false));
        } else {
            return Ok(p::call_method(
                &p::attr(&self_, S::_flavour)?,
                S::isabs,
                Args::from([Val::Str(p::str(&self_)?)]),
            )?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_is_absolute_222__v(a: &mut [Val]) -> R {
    PurePath_is_absolute_222(std::mem::take(&mut a[0]))
}
static PurePath_is_absolute_222__D: p::FnDef = p::FnDef {
    name: "is_absolute",
    qualname: "PurePath.is_absolute",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath_is_reserved_227(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    if (p::same(&p::attr(&self_, S::_flavour)?, &crate::posixpath::module())
        || !p::truthy(&p::attr(&self_, S::_tail)?)?)
    {
        return Ok(Val::Bool(false));
    }
    if p::truthy(&p::call_method(&p::attr(&self_, S::drive)?, S::startswith, Args::from([__k(55)]))?)? {
        return Ok(Val::Bool(false));
    }
    name = p::call_method(
        &p::at(
            &p::call_method(
                &p::at(
                    &p::call_method(
                        &p::at(&p::attr(&self_, S::_tail)?, (-1i64))?,
                        S::partition,
                        Args::from([__k(40)]),
                    )?,
                    0i64,
                )?,
                S::partition,
                Args::from([__k(56)]),
            )?,
            0i64,
        )?,
        S::rstrip,
        Args::from([__k(57)]),
    )?;
    return Ok(Val::Bool(p::contains(&__g(1)?, &p::call_method(&name, S::upper, Args::default())?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_is_reserved_227__v(a: &mut [Val]) -> R {
    PurePath_is_reserved_227(std::mem::take(&mut a[0]))
}
static PurePath_is_reserved_227__D: p::FnDef = p::FnDef {
    name: "is_reserved",
    qualname: "PurePath.is_reserved",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PurePath_match_228(mut self_: Val, mut path_pattern: Val, mut case_sensitive: Val) -> R {
    let mut pattern = Val::Unbound;
    if !p::isinstance(&path_pattern, &__g(22)?)? {
        path_pattern = p::call_method(&self_, S::with_segments, Args::from([path_pattern.clone()]))?;
    }
    if case_sensitive.is_none() {
        case_sensitive = p::call(&__g(7)?, Args::from([p::attr(&self_, S::_flavour)?]))?;
    }
    pattern = p::call(&__g(14)?, Args::from([p::attr(&path_pattern, S::_lines)?, case_sensitive.clone()]))?;
    if (p::truthy(&p::attr(&path_pattern, S::drive)?)? || p::truthy(&p::attr(&path_pattern, S::root)?)?) {
        return Ok(Val::Bool(
            !p::call_method(&pattern, S::r#match, Args::from([p::attr(&self_, S::_lines)?]))?.is_none(),
        ));
    } else {
        if p::truthy(&p::attr(&path_pattern, S::_tail)?)? {
            return Ok(Val::Bool(
                !p::call_method(&pattern, S::search, Args::from([p::attr(&self_, S::_lines)?]))?.is_none(),
            ));
        } else {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(58)]))?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PurePath_match_228__v(a: &mut [Val]) -> R {
    PurePath_match_228(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static PurePath_match_228__D: p::FnDef = p::FnDef {
    name: "match",
    qualname: "PurePath.match",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::path_pattern, p::Kind::Normal),
        (S::case_sensitive, p::Kind::KeywordOnly),
    ],
};
pub fn Path_stat_229(mut self_: Val, mut follow_symlinks: Val) -> R {
    return Ok(p::os::stat(Args::from([self_.clone()]).with(S::follow_symlinks, follow_symlinks.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_stat_229__v(a: &mut [Val]) -> R {
    Path_stat_229(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_stat_229__D: p::FnDef = p::FnDef {
    name: "stat",
    qualname: "Path.stat",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn Path_lstat_230(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::stat, Args::default().with(S::follow_symlinks, Val::Bool(false)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_lstat_230__v(a: &mut [Val]) -> R {
    Path_lstat_230(std::mem::take(&mut a[0]))
}
static Path_lstat_230__D: p::FnDef =
    p::FnDef { name: "lstat", qualname: "Path.lstat", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_exists_231(mut self_: Val, mut follow_symlinks: Val) -> R {
    let mut e = Val::Unbound;
    let r233_: R<()> = 'try232_: {
        p::t!('try232_, p::call_method(&self_, S::stat, Args::default().with(S::follow_symlinks, follow_symlinks.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r233_ {
        Ok(()) => {}
        Err(e234_) => {
            if e234_.is(T::OSError) {
                e = e234_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e234_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e234_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e234_);
            }
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_exists_231__v(a: &mut [Val]) -> R {
    Path_exists_231(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_exists_231__D: p::FnDef = p::FnDef {
    name: "exists",
    qualname: "Path.exists",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn Path_is_dir_235(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r237_: R<()> = 'try236_: {
        return Ok(
            p::t!('try236_, p::os::stat_::S_ISDIR(Args::from([p::t!('try236_, p::attr(&p::t!('try236_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r237_ {
        Ok(()) => {}
        Err(e238_) => {
            if e238_.is(T::OSError) {
                e = e238_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e238_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e238_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e238_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_dir_235__v(a: &mut [Val]) -> R {
    Path_is_dir_235(std::mem::take(&mut a[0]))
}
static Path_is_dir_235__D: p::FnDef =
    p::FnDef { name: "is_dir", qualname: "Path.is_dir", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_is_file_239(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r241_: R<()> = 'try240_: {
        return Ok(
            p::t!('try240_, p::os::stat_::S_ISREG(Args::from([p::t!('try240_, p::attr(&p::t!('try240_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r241_ {
        Ok(()) => {}
        Err(e242_) => {
            if e242_.is(T::OSError) {
                e = e242_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e242_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e242_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e242_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_file_239__v(a: &mut [Val]) -> R {
    Path_is_file_239(std::mem::take(&mut a[0]))
}
static Path_is_file_239__D: p::FnDef =
    p::FnDef { name: "is_file", qualname: "Path.is_file", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_is_mount_243(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_flavour)?, S::ismount, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_mount_243__v(a: &mut [Val]) -> R {
    Path_is_mount_243(std::mem::take(&mut a[0]))
}
static Path_is_mount_243__D: p::FnDef =
    p::FnDef { name: "is_mount", qualname: "Path.is_mount", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_is_symlink_244(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r246_: R<()> = 'try245_: {
        return Ok(
            p::t!('try245_, p::os::stat_::S_ISLNK(Args::from([p::t!('try245_, p::attr(&p::t!('try245_, p::call_method(&self_, S::lstat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r246_ {
        Ok(()) => {}
        Err(e247_) => {
            if e247_.is(T::OSError) {
                e = e247_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e247_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e247_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e247_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_symlink_244__v(a: &mut [Val]) -> R {
    Path_is_symlink_244(std::mem::take(&mut a[0]))
}
static Path_is_symlink_244__D: p::FnDef = p::FnDef {
    name: "is_symlink",
    qualname: "Path.is_symlink",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Path_is_junction_248(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_flavour)?, S::isjunction, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_junction_248__v(a: &mut [Val]) -> R {
    Path_is_junction_248(std::mem::take(&mut a[0]))
}
static Path_is_junction_248__D: p::FnDef = p::FnDef {
    name: "is_junction",
    qualname: "Path.is_junction",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Path_is_block_device_249(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r251_: R<()> = 'try250_: {
        return Ok(
            p::t!('try250_, p::os::stat_::S_ISBLK(Args::from([p::t!('try250_, p::attr(&p::t!('try250_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r251_ {
        Ok(()) => {}
        Err(e252_) => {
            if e252_.is(T::OSError) {
                e = e252_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e252_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e252_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e252_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_block_device_249__v(a: &mut [Val]) -> R {
    Path_is_block_device_249(std::mem::take(&mut a[0]))
}
static Path_is_block_device_249__D: p::FnDef = p::FnDef {
    name: "is_block_device",
    qualname: "Path.is_block_device",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Path_is_char_device_253(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r255_: R<()> = 'try254_: {
        return Ok(
            p::t!('try254_, p::os::stat_::S_ISCHR(Args::from([p::t!('try254_, p::attr(&p::t!('try254_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r255_ {
        Ok(()) => {}
        Err(e256_) => {
            if e256_.is(T::OSError) {
                e = e256_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e256_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e256_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e256_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_char_device_253__v(a: &mut [Val]) -> R {
    Path_is_char_device_253(std::mem::take(&mut a[0]))
}
static Path_is_char_device_253__D: p::FnDef = p::FnDef {
    name: "is_char_device",
    qualname: "Path.is_char_device",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Path_is_fifo_257(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r259_: R<()> = 'try258_: {
        return Ok(
            p::t!('try258_, p::os::stat_::S_ISFIFO(Args::from([p::t!('try258_, p::attr(&p::t!('try258_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r259_ {
        Ok(()) => {}
        Err(e260_) => {
            if e260_.is(T::OSError) {
                e = e260_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e260_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e260_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e260_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_fifo_257__v(a: &mut [Val]) -> R {
    Path_is_fifo_257(std::mem::take(&mut a[0]))
}
static Path_is_fifo_257__D: p::FnDef =
    p::FnDef { name: "is_fifo", qualname: "Path.is_fifo", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_is_socket_261(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r263_: R<()> = 'try262_: {
        return Ok(
            p::t!('try262_, p::os::stat_::S_ISSOCK(Args::from([p::t!('try262_, p::attr(&p::t!('try262_, p::call_method(&self_, S::stat, Args::default())), S::st_mode))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r263_ {
        Ok(()) => {}
        Err(e264_) => {
            if e264_.is(T::OSError) {
                e = e264_.val();
                if !p::truthy(&_ignore_error(e.clone())?)? {
                    return Err(e264_.clone());
                }
                return Ok(Val::Bool(false));
            } else if e264_.is(T::ValueError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e264_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_is_socket_261__v(a: &mut [Val]) -> R {
    Path_is_socket_261(std::mem::take(&mut a[0]))
}
static Path_is_socket_261__D: p::FnDef =
    p::FnDef { name: "is_socket", qualname: "Path.is_socket", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_samefile_265(mut self_: Val, mut other_path: Val) -> R {
    let mut st = Val::Unbound;
    let mut other_st = Val::Unbound;
    st = p::call_method(&self_, S::stat, Args::default())?;
    let r267_: R<()> = 'try266_: {
        other_st = p::t!('try266_, p::call_method(&other_path, S::stat, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r267_ {
        Ok(()) => {}
        Err(e268_) => {
            if e268_.is(T::AttributeError) {
                other_st = p::call_method(
                    &p::call_method(&self_, S::with_segments, Args::from([other_path.clone()]))?,
                    S::stat,
                    Args::default(),
                )?;
            } else {
                return Err(e268_);
            }
        }
    }
    return Ok(p::call_method(
        &p::attr(&self_, S::_flavour)?,
        S::samestat,
        Args::from([st.clone(), other_st.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_samefile_265__v(a: &mut [Val]) -> R {
    Path_samefile_265(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_samefile_265__D: p::FnDef = p::FnDef {
    name: "samefile",
    qualname: "Path.samefile",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other_path, p::Kind::Normal)],
};
pub fn Path_open_269(
    mut self_: Val,
    mut mode: Val,
    mut buffering: Val,
    mut encoding: Val,
    mut errors: Val,
    mut newline: Val,
) -> R {
    if !p::contains(&mode, &__k(61))? {
        encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
    }
    return Ok(p::io::open(Args::from([
        self_.clone(),
        mode.clone(),
        buffering.clone(),
        encoding.clone(),
        errors.clone(),
        newline.clone(),
    ]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_open_269__v(a: &mut [Val]) -> R {
    Path_open_269(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static Path_open_269__D: p::FnDef = p::FnDef {
    name: "open",
    qualname: "Path.open",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::buffering, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
        (S::newline, p::Kind::Normal),
    ],
};
pub fn Path_read_bytes_270(mut self_: Val) -> R {
    let mut f = Val::Unbound;
    let cm271_ = p::call_method(&self_, S::open, Args::default().with(S::mode, __k(63)))?;
    let t274_ = p::enter(&cm271_)?;
    let f273_ = 'fin272_: {
        f = t274_;
        break 'fin272_ p::Flow::Return(p::f!('fin272_, p::call_method(&f, S::read, Args::default())));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm271_, f273_)? {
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
fn Path_read_bytes_270__v(a: &mut [Val]) -> R {
    Path_read_bytes_270(std::mem::take(&mut a[0]))
}
static Path_read_bytes_270__D: p::FnDef = p::FnDef {
    name: "read_bytes",
    qualname: "Path.read_bytes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Path_read_text_275(mut self_: Val, mut encoding: Val, mut errors: Val) -> R {
    let mut f = Val::Unbound;
    encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
    let cm276_ = p::call_method(
        &self_,
        S::open,
        Args::default().with(S::mode, __k(62)).with(S::encoding, encoding.clone()).with(S::errors, errors.clone()),
    )?;
    let t279_ = p::enter(&cm276_)?;
    let f278_ = 'fin277_: {
        f = t279_;
        break 'fin277_ p::Flow::Return(p::f!('fin277_, p::call_method(&f, S::read, Args::default())));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm276_, f278_)? {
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
fn Path_read_text_275__v(a: &mut [Val]) -> R {
    Path_read_text_275(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_read_text_275__D: p::FnDef = p::FnDef {
    name: "read_text",
    qualname: "Path.read_text",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn Path_write_bytes_280(mut self_: Val, mut data: Val) -> R {
    let mut view = Val::Unbound;
    let mut f = Val::Unbound;
    view = p::construct(T::MemoryView, Args::from([data.clone()]))?;
    let cm281_ = p::call_method(&self_, S::open, Args::default().with(S::mode, __k(64)))?;
    let t284_ = p::enter(&cm281_)?;
    let f283_ = 'fin282_: {
        f = t284_;
        break 'fin282_ p::Flow::Return(p::f!('fin282_, p::call_method(&f, S::write, Args::from([view.clone()]))));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm281_, f283_)? {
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
fn Path_write_bytes_280__v(a: &mut [Val]) -> R {
    Path_write_bytes_280(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_write_bytes_280__D: p::FnDef = p::FnDef {
    name: "write_bytes",
    qualname: "Path.write_bytes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn Path_write_text_285(mut self_: Val, mut data: Val, mut encoding: Val, mut errors: Val, mut newline: Val) -> R {
    let mut f = Val::Unbound;
    if !p::is_a(&data, T::Str) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(65), &p::attr(&p::attr(&data, S::__class__)?, S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
    let cm286_ = p::call_method(
        &self_,
        S::open,
        Args::default()
            .with(S::mode, __k(66))
            .with(S::encoding, encoding.clone())
            .with(S::errors, errors.clone())
            .with(S::newline, newline.clone()),
    )?;
    let t289_ = p::enter(&cm286_)?;
    let f288_ = 'fin287_: {
        f = t289_;
        break 'fin287_ p::Flow::Return(p::f!('fin287_, p::call_method(&f, S::write, Args::from([data.clone()]))));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm286_, f288_)? {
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
fn Path_write_text_285__v(a: &mut [Val]) -> R {
    Path_write_text_285(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Path_write_text_285__D: p::FnDef = p::FnDef {
    name: "write_text",
    qualname: "Path.write_text",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::data, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
        (S::newline, p::Kind::Normal),
    ],
};
pub fn Path_iterdir_290(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut name = Val::Unbound;
        let mut it291_ = p::iter(&p::os::listdir(Args::from([self_.clone()]))?)?;
        'l293_: while let Some(t292_) = it291_.next()? {
            name = t292_;
            y__.give(p::call_method(&self_, S::_make_child_relpath, Args::from([name.clone()]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Path_iterdir_290__v(a: &mut [Val]) -> R {
    Path_iterdir_290(std::mem::take(&mut a[0]))
}
static Path_iterdir_290__D: p::FnDef =
    p::FnDef { name: "iterdir", qualname: "Path.iterdir", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path__scandir_294(mut self_: Val) -> R {
    return Ok(p::os::scandir(Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path__scandir_294__v(a: &mut [Val]) -> R {
    Path__scandir_294(std::mem::take(&mut a[0]))
}
static Path__scandir_294__D: p::FnDef =
    p::FnDef { name: "_scandir", qualname: "Path._scandir", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path__make_child_relpath_295(mut self_: Val, mut name: Val) -> R {
    let mut path_str = Val::Unbound;
    let mut tail = Val::Unbound;
    let mut path = Val::Unbound;
    path_str = Val::Str(p::str(&self_)?);
    tail = p::attr(&self_, S::_tail)?;
    if p::truthy(&tail)? {
        path_str = {
            let mut s296_ = String::new();
            p::piece(&mut s296_, &path_str, ' ', "")?;
            p::piece(&mut s296_, &p::attr(&p::attr(&self_, S::_flavour)?, S::sep)?, ' ', "")?;
            p::piece(&mut s296_, &name, ' ', "")?;
            Val::str(s296_)
        };
    } else {
        if !p::eq_str(&path_str, ".")? {
            path_str = {
                let mut s297_ = String::new();
                p::piece(&mut s297_, &path_str, ' ', "")?;
                p::piece(&mut s297_, &name, ' ', "")?;
                Val::str(s297_)
            };
        } else {
            path_str = name.clone();
        }
    }
    path = p::call_method(&self_, S::with_segments, Args::from([path_str.clone()]))?;
    let t298_ = path_str.clone();
    p::set_attr(&path, S::_str, t298_)?;
    let t299_ = p::attr(&self_, S::drive)?;
    p::set_attr(&path, S::_drv, t299_)?;
    let t300_ = p::attr(&self_, S::root)?;
    p::set_attr(&path, S::_root, t300_)?;
    let t301_ = p::add(&tail, &Val::list(vec![name.clone()]))?;
    p::set_attr(&path, S::_tail_cached, t301_)?;
    return Ok(path.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path__make_child_relpath_295__v(a: &mut [Val]) -> R {
    Path__make_child_relpath_295(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path__make_child_relpath_295__D: p::FnDef = p::FnDef {
    name: "_make_child_relpath",
    qualname: "Path._make_child_relpath",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Path_glob_302(mut self_: Val, mut pattern: Val, mut case_sensitive: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut drv = Val::Unbound;
        let mut root = Val::Unbound;
        let mut pattern_parts = Val::Unbound;
        let mut selector = Val::Unbound;
        let mut p_ = Val::Unbound;
        p::os::sys::audit(Args::from([__k(67), self_.clone(), pattern.clone()]))?;
        if !p::truthy(&pattern)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::call_method(&__k(68), S::format, Args::from([pattern.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        let t303_ = p::call_method(&self_, S::_parse_path, Args::from([pattern.clone()]))?;
        let [t304_, t305_, t306_] = p::unpack::<3>(&t303_)?;
        drv = t304_;
        root = t305_;
        pattern_parts = t306_;
        if (p::truthy(&drv)? || p::truthy(&root)?) {
            {
                let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(69)]))?);
                return Err(e);
            }
        }
        if p::contains(
            &Val::tuple([
                p::attr(&p::attr(&self_, S::_flavour)?, S::sep)?,
                p::attr(&p::attr(&self_, S::_flavour)?, S::altsep)?,
            ]),
            &p::at(&pattern, (-1i64))?,
        )? {
            p::call_method(&pattern_parts, S::append, Args::from([__k(37)]))?;
        }
        selector = p::call(
            &__g(12)?,
            Args::from([
                p::construct(T::Tuple, Args::from([pattern_parts.clone()]))?,
                p::attr(&self_, S::_flavour)?,
                case_sensitive.clone(),
            ]),
        )?;
        let mut it307_ = p::iter(&p::call_method(&selector, S::select_from, Args::from([self_.clone()]))?)?;
        'l309_: while let Some(t308_) = it307_.next()? {
            p_ = t308_;
            y__.give(p_.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Path_glob_302__v(a: &mut [Val]) -> R {
    Path_glob_302(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_glob_302__D: p::FnDef = p::FnDef {
    name: "glob",
    qualname: "Path.glob",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pattern, p::Kind::Normal), (S::case_sensitive, p::Kind::KeywordOnly)],
};
pub fn Path_rglob_310(mut self_: Val, mut pattern: Val, mut case_sensitive: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut drv = Val::Unbound;
        let mut root = Val::Unbound;
        let mut pattern_parts = Val::Unbound;
        let mut selector = Val::Unbound;
        let mut p_ = Val::Unbound;
        p::os::sys::audit(Args::from([__k(70), self_.clone(), pattern.clone()]))?;
        let t311_ = p::call_method(&self_, S::_parse_path, Args::from([pattern.clone()]))?;
        let [t312_, t313_, t314_] = p::unpack::<3>(&t311_)?;
        drv = t312_;
        root = t313_;
        pattern_parts = t314_;
        if (p::truthy(&drv)? || p::truthy(&root)?) {
            {
                let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(69)]))?);
                return Err(e);
            }
        }
        if (p::truthy(&pattern)?
            && p::contains(
                &Val::tuple([
                    p::attr(&p::attr(&self_, S::_flavour)?, S::sep)?,
                    p::attr(&p::attr(&self_, S::_flavour)?, S::altsep)?,
                ]),
                &p::at(&pattern, (-1i64))?,
            )?)
        {
            p::call_method(&pattern_parts, S::append, Args::from([__k(37)]))?;
        }
        selector = p::call(
            &__g(12)?,
            Args::from([
                p::add(&__k(71), &p::construct(T::Tuple, Args::from([pattern_parts.clone()]))?)?,
                p::attr(&self_, S::_flavour)?,
                case_sensitive.clone(),
            ]),
        )?;
        let mut it315_ = p::iter(&p::call_method(&selector, S::select_from, Args::from([self_.clone()]))?)?;
        'l317_: while let Some(t316_) = it315_.next()? {
            p_ = t316_;
            y__.give(p_.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Path_rglob_310__v(a: &mut [Val]) -> R {
    Path_rglob_310(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_rglob_310__D: p::FnDef = p::FnDef {
    name: "rglob",
    qualname: "Path.rglob",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pattern, p::Kind::Normal), (S::case_sensitive, p::Kind::KeywordOnly)],
};
pub fn Path_walk_318(mut self_: Val, mut top_down: Val, mut on_error: Val, mut follow_symlinks: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut paths = Val::Unbound;
        let mut path = Val::Unbound;
        let mut scandir_it = Val::Unbound;
        let mut error = Val::Unbound;
        let mut dirnames = Val::Unbound;
        let mut filenames = Val::Unbound;
        let mut entry = Val::Unbound;
        let mut is_dir = Val::Unbound;
        p::os::sys::audit(Args::from([__k(72), self_.clone(), on_error.clone(), follow_symlinks.clone()]))?;
        paths = Val::list(vec![self_.clone()]);
        'l319_: while p::truthy(&paths)? {
            path = p::call_method(&paths, S::pop, Args::default())?;
            if p::is_a(&path, T::Tuple) {
                y__.give(path.clone()).await?;
                continue 'l319_;
            }
            let r321_: R<()> = 'try320_: {
                scandir_it = p::t!('try320_, p::call_method(&path, S::_scandir, Args::default()));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r321_ {
                Ok(()) => {}
                Err(e322_) => {
                    if e322_.is(T::OSError) {
                        error = e322_.val();
                        if !on_error.is_none() {
                            p::call(&on_error, Args::from([error.clone()]))?;
                        }
                        continue 'l319_;
                    } else {
                        return Err(e322_);
                    }
                }
            }
            let cm323_ = scandir_it.clone();
            p::enter(&cm323_)?;
            let f325_ = 'fin324_: {
                dirnames = Val::list(vec![]);
                filenames = Val::list(vec![]);
                let mut it326_ = p::f!('fin324_, p::iter(&scandir_it));
                'l328_: while let Some(t327_) = p::f!('fin324_, it326_.next()) {
                    entry = t327_;
                    let r330_: R<()> = 'try329_: {
                        is_dir = p::t!('try329_, p::call_method(&entry, S::is_dir, Args::default().with(S::follow_symlinks, follow_symlinks.clone())));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r330_ {
                        Ok(()) => {}
                        Err(e331_) => {
                            if e331_.is(T::OSError) {
                                is_dir = Val::Bool(false);
                            } else {
                                break 'fin324_ p::Flow::Raise(e331_);
                            }
                        }
                    }
                    if p::f!('fin324_, p::truthy(&is_dir)) {
                        p::f!('fin324_, p::call_method(&dirnames, S::append, Args::from([p::f!('fin324_, p::attr(&entry, S::name))])));
                    } else {
                        p::f!('fin324_, p::call_method(&filenames, S::append, Args::from([p::f!('fin324_, p::attr(&entry, S::name))])));
                    }
                }
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            match p::leave(&cm323_, f325_)? {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    return Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
            if p::truthy(&top_down)? {
                y__.give(Val::tuple([path.clone(), dirnames.clone(), filenames.clone()])).await?;
            } else {
                p::call_method(
                    &paths,
                    S::append,
                    Args::from([Val::tuple([path.clone(), dirnames.clone(), filenames.clone()])]),
                )?;
            }
            p::augment(
                p::Op::Add,
                {
                    let mut v332_: Vec<Val> = vec![];
                    let mut it333_ = p::builtins::reversed(&dirnames)?;
                    while let Some(t334_) = it333_.next()? {
                        let mut d = Val::Unbound;
                        d = t334_;
                        v332_.push(p::call_method(&path, S::_make_child_relpath, Args::from([d.clone()]))?);
                    }
                    Val::list(v332_)
                },
                &mut paths,
            )?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Path_walk_318__v(a: &mut [Val]) -> R {
    Path_walk_318(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Path_walk_318__D: p::FnDef = p::FnDef {
    name: "walk",
    qualname: "Path.walk",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::top_down, p::Kind::Normal),
        (S::on_error, p::Kind::Normal),
        (S::follow_symlinks, p::Kind::Normal),
    ],
};
pub fn Path___init___335(mut self_: Val, mut args: Val, mut kwargs: Val) -> R {
    let mut msg = Val::Unbound;
    if p::truthy(&kwargs)? {
        msg = __k(73);
        p::weak::warnings::_deprecated(Args::from([__k(74), msg.clone()]).with(S::remove, __k(52)))?;
    }
    p::super_call(&__g(25)?, &self_, S::__init__, {
        let mut a336_ = Args::default();
        a336_.extend(&args)?;
        a336_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path___init___335__v(a: &mut [Val]) -> R {
    Path___init___335(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path___init___335__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Path.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn Path___new___337(mut cls: Val, mut args: Val, mut kwargs: Val) -> R {
    if p::same(&cls, &__g(25)?) {
        cls = (if p::eq_str(&__k(36), "nt")? { __g(27)? } else { __g(26)? });
    }
    return Ok(p::call_method(&__k(33), S::__new__, Args::from([cls.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path___new___337__v(a: &mut [Val]) -> R {
    Path___new___337(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path___new___337__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "Path.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn Path___enter___338(mut self_: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(75), __k(76)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path___enter___338__v(a: &mut [Val]) -> R {
    Path___enter___338(std::mem::take(&mut a[0]))
}
static Path___enter___338__D: p::FnDef =
    p::FnDef { name: "__enter__", qualname: "Path.__enter__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path___exit___339(mut self_: Val, mut t: Val, mut v: Val, mut tb: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path___exit___339__v(a: &mut [Val]) -> R {
    Path___exit___339(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Path___exit___339__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "Path.__exit__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::t, p::Kind::Normal), (S::v, p::Kind::Normal), (S::tb, p::Kind::Normal)],
};
pub fn Path_cwd_340(mut cls: Val) -> R {
    return Ok(p::call_method(&p::call(&cls, Args::default())?, S::absolute, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_cwd_340__v(a: &mut [Val]) -> R {
    Path_cwd_340(std::mem::take(&mut a[0]))
}
static Path_cwd_340__D: p::FnDef =
    p::FnDef { name: "cwd", qualname: "Path.cwd", module: __NAME, params: &[(S::cls, p::Kind::Normal)] };
pub fn Path_home_341(mut cls: Val) -> R {
    return Ok(p::call_method(&p::call(&cls, Args::from([__k(77)]))?, S::expanduser, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_home_341__v(a: &mut [Val]) -> R {
    Path_home_341(std::mem::take(&mut a[0]))
}
static Path_home_341__D: p::FnDef =
    p::FnDef { name: "home", qualname: "Path.home", module: __NAME, params: &[(S::cls, p::Kind::Normal)] };
pub fn Path_absolute_342(mut self_: Val) -> R {
    let mut cwd = Val::Unbound;
    let mut result = Val::Unbound;
    if p::truthy(&p::call_method(&self_, S::is_absolute, Args::default())?)? {
        return Ok(self_.clone());
    } else {
        if p::truthy(&p::attr(&self_, S::drive)?)? {
            cwd = p::call_method(&p::attr(&self_, S::_flavour)?, S::abspath, Args::from([p::attr(&self_, S::drive)?]))?;
        } else {
            cwd = p::os::getcwd(Args::default())?;
            if (!p::truthy(&p::attr(&self_, S::root)?)? && !p::truthy(&p::attr(&self_, S::_tail)?)?) {
                result = p::call_method(&self_, S::with_segments, Args::from([cwd.clone()]))?;
                let t343_ = cwd.clone();
                p::set_attr(&result, S::_str, t343_)?;
                return Ok(result.clone());
            }
        }
    }
    return Ok(p::call_method(&self_, S::with_segments, Args::from([cwd.clone(), self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_absolute_342__v(a: &mut [Val]) -> R {
    Path_absolute_342(std::mem::take(&mut a[0]))
}
static Path_absolute_342__D: p::FnDef =
    p::FnDef { name: "absolute", qualname: "Path.absolute", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_resolve_check_eloop_345(mut e: Val) -> R {
    let mut winerror = Val::Unbound;
    winerror = p::attr_or(&e, S::winerror, Val::Int(0i64))?;
    if (p::eq(&p::attr(&e, S::errno)?, &__k(11))? || p::eq(&winerror, &__g(4)?)?) {
        {
            let e = p::raised(p::construct(
                T::RuntimeError,
                Args::from([p::modulo(&__k(78), &p::attr(&e, S::filename)?)?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_resolve_check_eloop_345__v(a: &mut [Val]) -> R {
    Path_resolve_check_eloop_345(std::mem::take(&mut a[0]))
}
static Path_resolve_check_eloop_345__D: p::FnDef = p::FnDef {
    name: "check_eloop",
    qualname: "Path.resolve.<locals>.check_eloop",
    module: __NAME,
    params: &[(S::e, p::Kind::Normal)],
};
pub fn Path_resolve_344(mut self_: Val, mut strict: Val) -> R {
    let mut check_eloop = Val::Unbound;
    let mut s = Val::Unbound;
    let mut e = Val::Unbound;
    let mut p_ = Val::Unbound;
    check_eloop = p::Func::plain(&Path_resolve_check_eloop_345__D, Path_resolve_check_eloop_345__v, vec![]);
    let r347_: R<()> = 'try346_: {
        s = p::t!('try346_, p::call_method(&p::t!('try346_, p::attr(&self_, S::_flavour)), S::realpath, Args::from([self_.clone()]).with(S::strict, strict.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r347_ {
        Ok(()) => {}
        Err(e348_) => {
            if e348_.is(T::OSError) {
                e = e348_.val();
                p::call(&check_eloop, Args::from([e.clone()]))?;
                return Err(e348_.clone());
            } else {
                return Err(e348_);
            }
        }
    }
    p_ = p::call_method(&self_, S::with_segments, Args::from([s.clone()]))?;
    if !p::truthy(&strict)? {
        let r350_: R<()> = 'try349_: {
            p::t!('try349_, p::call_method(&p_, S::stat, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r350_ {
            Ok(()) => {}
            Err(e351_) => {
                if e351_.is(T::OSError) {
                    e = e351_.val();
                    p::call(&check_eloop, Args::from([e.clone()]))?;
                    e = Val::Unbound;
                } else {
                    return Err(e351_);
                }
            }
        }
    }
    return Ok(p_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_resolve_344__v(a: &mut [Val]) -> R {
    Path_resolve_344(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_resolve_344__D: p::FnDef = p::FnDef {
    name: "resolve",
    qualname: "Path.resolve",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn Path_owner_352(mut self_: Val) -> R {
    let r354_: R<()> = 'try353_: {
        return Ok(
            p::t!('try353_, p::attr(&p::t!('try353_, p::call(&__k(79), Args::from([p::t!('try353_, p::attr(&p::t!('try353_, p::call_method(&self_, S::stat, Args::default())), S::st_uid))]))), S::pw_name)),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r354_ {
        Ok(()) => {}
        Err(e355_) => {
            if e355_.is(T::ImportError) {
                {
                    let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(80)]))?).during(&e355_);
                    return Err(e);
                }
            } else {
                return Err(e355_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_owner_352__v(a: &mut [Val]) -> R {
    Path_owner_352(std::mem::take(&mut a[0]))
}
static Path_owner_352__D: p::FnDef =
    p::FnDef { name: "owner", qualname: "Path.owner", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_group_356(mut self_: Val) -> R {
    let r358_: R<()> = 'try357_: {
        return Ok(
            p::t!('try357_, p::attr(&p::t!('try357_, p::call(&__k(81), Args::from([p::t!('try357_, p::attr(&p::t!('try357_, p::call_method(&self_, S::stat, Args::default())), S::st_gid))]))), S::gr_name)),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r358_ {
        Ok(()) => {}
        Err(e359_) => {
            if e359_.is(T::ImportError) {
                {
                    let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(82)]))?).during(&e359_);
                    return Err(e);
                }
            } else {
                return Err(e359_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_group_356__v(a: &mut [Val]) -> R {
    Path_group_356(std::mem::take(&mut a[0]))
}
static Path_group_356__D: p::FnDef =
    p::FnDef { name: "group", qualname: "Path.group", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_readlink_360(mut self_: Val) -> R {
    if !p::has_attr(&p::os::module(), S::readlink)? {
        {
            let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(83)]))?);
            return Err(e);
        }
    }
    return Ok(p::call_method(&self_, S::with_segments, Args::from([p::os::readlink(Args::from([self_.clone()]))?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_readlink_360__v(a: &mut [Val]) -> R {
    Path_readlink_360(std::mem::take(&mut a[0]))
}
static Path_readlink_360__D: p::FnDef =
    p::FnDef { name: "readlink", qualname: "Path.readlink", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_touch_361(mut self_: Val, mut mode: Val, mut exist_ok: Val) -> R {
    let mut flags = Val::Unbound;
    let mut fd = Val::Unbound;
    if p::truthy(&exist_ok)? {
        let r363_: R<()> = 'try362_: {
            p::t!('try362_, p::os::utime(Args::from([self_.clone(), Val::None])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r363_ {
            Ok(()) => {
                return Ok(Val::None);
            }
            Err(e364_) => {
                if e364_.is(T::OSError) {
                } else {
                    return Err(e364_);
                }
            }
        }
    }
    flags = p::bitor(&__k(84), &__k(85))?;
    if !p::truthy(&exist_ok)? {
        p::augment(p::Op::Or, __k(86), &mut flags)?;
    }
    fd = p::os::open(Args::from([self_.clone(), flags.clone(), mode.clone()]))?;
    p::os::close(Args::from([fd.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_touch_361__v(a: &mut [Val]) -> R {
    Path_touch_361(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_touch_361__D: p::FnDef = p::FnDef {
    name: "touch",
    qualname: "Path.touch",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::mode, p::Kind::Normal), (S::exist_ok, p::Kind::Normal)],
};
pub fn Path_mkdir_365(mut self_: Val, mut mode: Val, mut parents: Val, mut exist_ok: Val) -> R {
    let r367_: R<()> = 'try366_: {
        p::t!('try366_, p::os::mkdir(Args::from([self_.clone(), mode.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r367_ {
        Ok(()) => {}
        Err(e368_) => {
            if e368_.is(T::FileNotFoundError) {
                if (!p::truthy(&parents)? || p::eq(&p::attr(&self_, S::parent)?, &self_)?) {
                    return Err(e368_.clone());
                }
                p::call_method(
                    &p::attr(&self_, S::parent)?,
                    S::mkdir,
                    Args::default().with(S::parents, Val::Bool(true)).with(S::exist_ok, Val::Bool(true)),
                )?;
                p::call_method(
                    &self_,
                    S::mkdir,
                    Args::from([mode.clone()]).with(S::parents, Val::Bool(false)).with(S::exist_ok, exist_ok.clone()),
                )?;
            } else if e368_.is(T::OSError) {
                if (!p::truthy(&exist_ok)? || !p::truthy(&p::call_method(&self_, S::is_dir, Args::default())?)?) {
                    return Err(e368_.clone());
                }
            } else {
                return Err(e368_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_mkdir_365__v(a: &mut [Val]) -> R {
    Path_mkdir_365(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Path_mkdir_365__D: p::FnDef = p::FnDef {
    name: "mkdir",
    qualname: "Path.mkdir",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::parents, p::Kind::Normal),
        (S::exist_ok, p::Kind::Normal),
    ],
};
pub fn Path_chmod_369(mut self_: Val, mut mode: Val, mut follow_symlinks: Val) -> R {
    p::os::chmod(Args::from([self_.clone(), mode.clone()]).with(S::follow_symlinks, follow_symlinks.clone()))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_chmod_369__v(a: &mut [Val]) -> R {
    Path_chmod_369(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_chmod_369__D: p::FnDef = p::FnDef {
    name: "chmod",
    qualname: "Path.chmod",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::mode, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn Path_lchmod_370(mut self_: Val, mut mode: Val) -> R {
    p::call_method(&self_, S::chmod, Args::from([mode.clone()]).with(S::follow_symlinks, Val::Bool(false)))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_lchmod_370__v(a: &mut [Val]) -> R {
    Path_lchmod_370(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_lchmod_370__D: p::FnDef = p::FnDef {
    name: "lchmod",
    qualname: "Path.lchmod",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::mode, p::Kind::Normal)],
};
pub fn Path_unlink_371(mut self_: Val, mut missing_ok: Val) -> R {
    let r373_: R<()> = 'try372_: {
        p::t!('try372_, p::os::unlink(Args::from([self_.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r373_ {
        Ok(()) => {}
        Err(e374_) => {
            if e374_.is(T::FileNotFoundError) {
                if !p::truthy(&missing_ok)? {
                    return Err(e374_.clone());
                }
            } else {
                return Err(e374_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_unlink_371__v(a: &mut [Val]) -> R {
    Path_unlink_371(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_unlink_371__D: p::FnDef = p::FnDef {
    name: "unlink",
    qualname: "Path.unlink",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::missing_ok, p::Kind::Normal)],
};
pub fn Path_rmdir_375(mut self_: Val) -> R {
    p::os::rmdir(Args::from([self_.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_rmdir_375__v(a: &mut [Val]) -> R {
    Path_rmdir_375(std::mem::take(&mut a[0]))
}
static Path_rmdir_375__D: p::FnDef =
    p::FnDef { name: "rmdir", qualname: "Path.rmdir", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Path_rename_376(mut self_: Val, mut target: Val) -> R {
    p::os::rename(Args::from([self_.clone(), target.clone()]))?;
    return Ok(p::call_method(&self_, S::with_segments, Args::from([target.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_rename_376__v(a: &mut [Val]) -> R {
    Path_rename_376(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_rename_376__D: p::FnDef = p::FnDef {
    name: "rename",
    qualname: "Path.rename",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal)],
};
pub fn Path_replace_377(mut self_: Val, mut target: Val) -> R {
    p::os::rename(Args::from([self_.clone(), target.clone()]))?;
    return Ok(p::call_method(&self_, S::with_segments, Args::from([target.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_replace_377__v(a: &mut [Val]) -> R {
    Path_replace_377(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_replace_377__D: p::FnDef = p::FnDef {
    name: "replace",
    qualname: "Path.replace",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal)],
};
pub fn Path_symlink_to_378(mut self_: Val, mut target: Val, mut target_is_directory: Val) -> R {
    if !p::has_attr(&p::os::module(), S::symlink)? {
        {
            let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(87)]))?);
            return Err(e);
        }
    }
    p::os::symlink(Args::from([target.clone(), self_.clone(), target_is_directory.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_symlink_to_378__v(a: &mut [Val]) -> R {
    Path_symlink_to_378(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Path_symlink_to_378__D: p::FnDef = p::FnDef {
    name: "symlink_to",
    qualname: "Path.symlink_to",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal), (S::target_is_directory, p::Kind::Normal)],
};
pub fn Path_hardlink_to_379(mut self_: Val, mut target: Val) -> R {
    if !p::has_attr(&p::os::module(), S::link)? {
        {
            let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(88)]))?);
            return Err(e);
        }
    }
    p::os::link(Args::from([target.clone(), self_.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_hardlink_to_379__v(a: &mut [Val]) -> R {
    Path_hardlink_to_379(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Path_hardlink_to_379__D: p::FnDef = p::FnDef {
    name: "hardlink_to",
    qualname: "Path.hardlink_to",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::target, p::Kind::Normal)],
};
pub fn Path_expanduser_380(mut self_: Val) -> R {
    let mut homedir = Val::Unbound;
    let mut drv = Val::Unbound;
    let mut root = Val::Unbound;
    let mut tail = Val::Unbound;
    if (!(p::truthy(&p::attr(&self_, S::drive)?)? || p::truthy(&p::attr(&self_, S::root)?)?)
        && p::truthy(&p::attr(&self_, S::_tail)?)?
        && p::eq_str(
            &p::slice(&p::at(&p::attr(&self_, S::_tail)?, 0i64)?, &Val::None, &Val::Int(1i64), &Val::None)?,
            "~",
        )?)
    {
        homedir = p::call_method(
            &p::attr(&self_, S::_flavour)?,
            S::expanduser,
            Args::from([p::at(&p::attr(&self_, S::_tail)?, 0i64)?]),
        )?;
        if p::eq_str(&p::slice(&homedir, &Val::None, &Val::Int(1i64), &Val::None)?, "~")? {
            {
                let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(89)]))?);
                return Err(e);
            }
        }
        let t381_ = p::call_method(&self_, S::_parse_path, Args::from([homedir.clone()]))?;
        let [t382_, t383_, t384_] = p::unpack::<3>(&t381_)?;
        drv = t382_;
        root = t383_;
        tail = t384_;
        return Ok(p::call_method(
            &self_,
            S::_from_parsed_parts,
            Args::from([
                drv.clone(),
                root.clone(),
                p::add(&tail, &p::slice(&p::attr(&self_, S::_tail)?, &Val::Int(1i64), &Val::None, &Val::None)?)?,
            ]),
        )?);
    }
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Path_expanduser_380__v(a: &mut [Val]) -> R {
    Path_expanduser_380(std::mem::take(&mut a[0]))
}
static Path_expanduser_380__D: p::FnDef = p::FnDef {
    name: "expanduser",
    qualname: "Path.expanduser",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn PosixPath___new___385(mut cls: Val, mut args: Val, mut kwargs: Val) -> R {
    {
        let e = p::raised(p::construct(
            T::NotImplementedError,
            Args::from([{
                let mut s386_ = String::new();
                s386_.push_str("cannot instantiate ");
                p::piece(&mut s386_, &p::attr(&cls, S::__name__)?, 'r', "")?;
                s386_.push_str(" on your system");
                Val::str(s386_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn PosixPath___new___385__v(a: &mut [Val]) -> R {
    PosixPath___new___385(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static PosixPath___new___385__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "PosixPath.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn WindowsPath___new___387(mut cls: Val, mut args: Val, mut kwargs: Val) -> R {
    {
        let e = p::raised(p::construct(
            T::NotImplementedError,
            Args::from([{
                let mut s388_ = String::new();
                s388_.push_str("cannot instantiate ");
                p::piece(&mut s388_, &p::attr(&cls, S::__name__)?, 'r', "")?;
                s388_.push_str(" on your system");
                Val::str(s388_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn WindowsPath___new___387__v(a: &mut [Val]) -> R {
    WindowsPath___new___387(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static WindowsPath___new___387__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "WindowsPath.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
