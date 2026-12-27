//! `email._header_value_parser`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email._header_value_parser";
fn __part0() -> R<()> {
    crate::urllib::__init()?;
    crate::string::__init()?;
    __set(0, crate::string::g__hexdigits()?);
    crate::email::__init()?;
    crate::email::_encoded_words::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::utils::__init()?;
    __set(1, p::construct(T::Set, Args::from([__k(0)]))?);
    __set(2, p::bitor(&__g(1)?, &p::construct(T::Set, Args::from([__k(1)]))?)?);
    __set(3, p::construct(T::Set, Args::from([__k(2)]))?);
    __set(4, p::bitor(&__g(3)?, &__g(1)?)?);
    __set(5, p::sub(&__g(4)?, &p::construct(T::Set, Args::from([__k(3)]))?)?);
    __set(6, p::sub(&__g(3)?, &p::construct(T::Set, Args::from([__k(4)]))?)?);
    __set(
        7,
        p::sub(
            &p::bitor(&__g(3)?, &p::construct(T::Set, Args::from([__k(5)]))?)?,
            &p::construct(T::Set, Args::from([__k(3)]))?,
        )?,
    );
    __set(8, p::bitor(&__g(7)?, &__g(1)?)?);
    __set(9, p::bitor(&__g(7)?, &p::construct(T::Set, Args::from([__k(6)]))?)?);
    __set(10, p::bitor(&__g(9)?, &__g(1)?)?);
    __set(11, p::sub(&__g(10)?, &p::construct(T::Set, Args::from([__k(7)]))?)?);
    __set(12, p::set_of(vec![__k(8), __k(9)])?);
    __set(13, p::bitor(&__g(3)?, &__g(12)?)?);
    __set(14, p::re::compile(Args::from([__k(17), p::bitor(&__k(18), &__k(19))?]))?);
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, Val::None);
        ns.set(S::syntactic_break, Val::Bool(true));
        ns.set(S::ew_combine_allowed, Val::Bool(true));
        ns.set(S::__init__, p::Func::plain(&TokenList___init___2__D, TokenList___init___2__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&TokenList___str___5__D, TokenList___str___5__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&TokenList___repr___9__D, TokenList___repr___9__v, vec![]));
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &TokenList_value_10__D,
                TokenList_value_10__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_defects,
            p::functools::property(Args::from([p::Func::plain(
                &TokenList_all_defects_14__D,
                TokenList_all_defects_14__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::startswith_fws,
            p::Func::plain(&TokenList_startswith_fws_19__D, TokenList_startswith_fws_19__v, vec![]),
        );
        ns.set(
            S::as_ew_allowed,
            p::functools::property(Args::from([p::Func::plain(
                &TokenList_as_ew_allowed_20__D,
                TokenList_as_ew_allowed_20__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::comments,
            p::functools::property(Args::from([p::Func::plain(
                &TokenList_comments_25__D,
                TokenList_comments_25__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::contains_token_type,
            p::Func::plain(&TokenList_contains_token_type_29__D, TokenList_contains_token_type_29__v, vec![]),
        );
        ns.set(S::fold, p::Func::plain(&TokenList_fold_34__D, TokenList_fold_34__v, vec![]));
        ns.set(S::pprint, p::Func::plain(&TokenList_pprint_35__D, TokenList_pprint_35__v, vec![Val::Unbound, __k(21)]));
        ns.set(S::ppstr, p::Func::plain(&TokenList_ppstr_36__D, TokenList_ppstr_36__v, vec![Val::Unbound, __k(21)]));
        ns.set(S::_pp, p::Func::plain(&TokenList__pp_37__D, TokenList__pp_37__v, vec![Val::Unbound, __k(21)]));
        let made = p::build_class("TokenList", "TokenList", __NAME, vec![__k(20)], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &WhiteSpaceTokenList_value_41__D,
                WhiteSpaceTokenList_value_41__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::comments,
            p::functools::property(Args::from([p::Func::plain(
                &WhiteSpaceTokenList_comments_42__D,
                WhiteSpaceTokenList_comments_42__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("WhiteSpaceTokenList", "WhiteSpaceTokenList", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(31));
        let made = p::build_class("UnstructuredTokenList", "UnstructuredTokenList", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(32));
        let made = p::build_class("Phrase", "Phrase", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(33));
        let made = p::build_class("Word", "Word", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(20, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(34));
        let made = p::build_class("CFWSList", "CFWSList", __NAME, vec![__g(16)?], ns)?;
        made
    });
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(35));
        let made = p::build_class("Atom", "Atom", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(22, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(36));
        ns.set(S::encode_as_ew, Val::Bool(false));
        let made = p::build_class("Token", "Token", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(37));
        ns.set(S::cte, Val::None);
        ns.set(S::charset, Val::None);
        ns.set(S::lang, Val::None);
        let made = p::build_class("EncodedWord", "EncodedWord", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(38));
        ns.set(
            S::content,
            p::functools::property(Args::from([p::Func::plain(
                &QuotedString_content_46__D,
                QuotedString_content_46__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::quoted_value,
            p::functools::property(Args::from([p::Func::plain(
                &QuotedString_quoted_value_50__D,
                QuotedString_quoted_value_50__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::stripped_value,
            p::functools::property(Args::from([p::Func::plain(
                &QuotedString_stripped_value_54__D,
                QuotedString_stripped_value_54__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("QuotedString", "QuotedString", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(25, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(39));
        ns.set(S::__str__, p::Func::plain(&BareQuotedString___str___58__D, BareQuotedString___str___58__v, vec![]));
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &BareQuotedString_value_62__D,
                BareQuotedString_value_62__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("BareQuotedString", "BareQuotedString", __NAME, vec![__g(24)?], ns)?;
        made
    });
    __set(26, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(40));
        ns.set(S::__str__, p::Func::plain(&Comment___str___66__D, Comment___str___66__v, vec![]));
        ns.set(S::quote, p::Func::plain(&Comment_quote_70__D, Comment_quote_70__v, vec![]));
        ns.set(
            S::content,
            p::functools::property(Args::from([p::Func::plain(
                &Comment_content_71__D,
                Comment_content_71__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::comments,
            p::functools::property(Args::from([p::Func::plain(
                &Comment_comments_75__D,
                Comment_comments_75__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Comment", "Comment", __NAME, vec![__g(16)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(27, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(41));
        ns.set(
            S::addresses,
            p::functools::property(Args::from([p::Func::plain(
                &AddressList_addresses_76__D,
                AddressList_addresses_76__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &AddressList_mailboxes_80__D,
                AddressList_mailboxes_80__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &AddressList_all_mailboxes_85__D,
                AddressList_all_mailboxes_85__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("AddressList", "AddressList", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(28, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(42));
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &Address_display_name_90__D,
                Address_display_name_90__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &Address_mailboxes_91__D,
                Address_mailboxes_91__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &Address_all_mailboxes_92__D,
                Address_all_mailboxes_92__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Address", "Address", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(29, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(43));
        ns.set(
            S::mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &MailboxList_mailboxes_93__D,
                MailboxList_mailboxes_93__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &MailboxList_all_mailboxes_97__D,
                MailboxList_all_mailboxes_97__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("MailboxList", "MailboxList", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(30, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(45));
        ns.set(
            S::mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &GroupList_mailboxes_101__D,
                GroupList_mailboxes_101__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &GroupList_all_mailboxes_102__D,
                GroupList_all_mailboxes_102__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("GroupList", "GroupList", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(31, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(46));
        ns.set(
            S::mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &Group_mailboxes_103__D,
                Group_mailboxes_103__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::all_mailboxes,
            p::functools::property(Args::from([p::Func::plain(
                &Group_all_mailboxes_104__D,
                Group_all_mailboxes_104__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &Group_display_name_105__D,
                Group_display_name_105__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Group", "Group", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(32, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(47));
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &NameAddr_display_name_106__D,
                NameAddr_display_name_106__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::local_part,
            p::functools::property(Args::from([p::Func::plain(
                &NameAddr_local_part_107__D,
                NameAddr_local_part_107__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(
                &NameAddr_domain_108__D,
                NameAddr_domain_108__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::route,
            p::functools::property(Args::from([p::Func::plain(
                &NameAddr_route_109__D,
                NameAddr_route_109__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::addr_spec,
            p::functools::property(Args::from([p::Func::plain(
                &NameAddr_addr_spec_110__D,
                NameAddr_addr_spec_110__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("NameAddr", "NameAddr", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(33, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(48));
        ns.set(
            S::local_part,
            p::functools::property(Args::from([p::Func::plain(
                &AngleAddr_local_part_111__D,
                AngleAddr_local_part_111__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(
                &AngleAddr_domain_115__D,
                AngleAddr_domain_115__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::route,
            p::functools::property(Args::from([p::Func::plain(
                &AngleAddr_route_119__D,
                AngleAddr_route_119__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::addr_spec,
            p::functools::property(Args::from([p::Func::plain(
                &AngleAddr_addr_spec_123__D,
                AngleAddr_addr_spec_123__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("AngleAddr", "AngleAddr", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(34, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(50));
        ns.set(
            S::domains,
            p::functools::property(Args::from([p::Func::plain(
                &ObsRoute_domains_128__D,
                ObsRoute_domains_128__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("ObsRoute", "ObsRoute", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(35, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(51));
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &Mailbox_display_name_132__D,
                Mailbox_display_name_132__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::local_part,
            p::functools::property(Args::from([p::Func::plain(
                &Mailbox_local_part_133__D,
                Mailbox_local_part_133__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(
                &Mailbox_domain_134__D,
                Mailbox_domain_134__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::route,
            p::functools::property(Args::from([p::Func::plain(&Mailbox_route_135__D, Mailbox_route_135__v, vec![])]))?,
        );
        ns.set(
            S::addr_spec,
            p::functools::property(Args::from([p::Func::plain(
                &Mailbox_addr_spec_136__D,
                Mailbox_addr_spec_136__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Mailbox", "Mailbox", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(36, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(52));
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &InvalidMailbox_display_name_137__D,
                InvalidMailbox_display_name_137__v,
                vec![],
            )]))?,
        );
        let t138_ = p::bound_in(&ns, S::display_name)?;
        ns.set(S::local_part, t138_.clone());
        ns.set(S::domain, t138_.clone());
        ns.set(S::route, t138_.clone());
        ns.set(S::addr_spec, t138_);
        let made = p::build_class("InvalidMailbox", "InvalidMailbox", __NAME, vec![__g(15)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    __set(37, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(53));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(&Domain_domain_139__D, Domain_domain_139__v, vec![])]))?,
        );
        let made = p::build_class("Domain", "Domain", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(38, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(54));
        let made = p::build_class("DotAtom", "DotAtom", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(39, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(55));
        ns.set(S::as_ew_allowed, Val::Bool(true));
        let made = p::build_class("DotAtomText", "DotAtomText", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(40, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(56));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        let made = p::build_class("NoFoldLiteral", "NoFoldLiteral", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(41, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(57));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(
            S::local_part,
            p::functools::property(Args::from([p::Func::plain(
                &AddrSpec_local_part_140__D,
                AddrSpec_local_part_140__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(
                &AddrSpec_domain_141__D,
                AddrSpec_domain_141__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &AddrSpec_value_142__D,
                AddrSpec_value_142__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::addr_spec,
            p::functools::property(Args::from([p::Func::plain(
                &AddrSpec_addr_spec_143__D,
                AddrSpec_addr_spec_143__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("AddrSpec", "AddrSpec", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(42, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(59));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        let made = p::build_class("ObsLocalPart", "ObsLocalPart", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(43, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(60));
        ns.set(S::ew_combine_allowed, Val::Bool(false));
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &DisplayName_display_name_144__D,
                DisplayName_display_name_144__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &DisplayName_value_147__D,
                DisplayName_value_147__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("DisplayName", "DisplayName", __NAME, vec![__g(18)?], ns)?;
        made
    });
    __set(44, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(61));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &LocalPart_value_152__D,
                LocalPart_value_152__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::local_part,
            p::functools::property(Args::from([p::Func::plain(
                &LocalPart_local_part_153__D,
                LocalPart_local_part_153__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("LocalPart", "LocalPart", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(45, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(62));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(
                &DomainLiteral_domain_158__D,
                DomainLiteral_domain_158__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::ip,
            p::functools::property(Args::from([p::Func::plain(
                &DomainLiteral_ip_159__D,
                DomainLiteral_ip_159__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("DomainLiteral", "DomainLiteral", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(46, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(63));
        ns.set(S::major, Val::None);
        ns.set(S::minor, Val::None);
        let made = p::build_class("MIMEVersion", "MIMEVersion", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(47, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(64));
        ns.set(S::sectioned, Val::Bool(false));
        ns.set(S::extended, Val::Bool(false));
        ns.set(S::charset, __k(65));
        ns.set(
            S::section_number,
            p::functools::property(Args::from([p::Func::plain(
                &Parameter_section_number_163__D,
                Parameter_section_number_163__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::param_value,
            p::functools::property(Args::from([p::Func::plain(
                &Parameter_param_value_164__D,
                Parameter_param_value_164__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Parameter", "Parameter", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(48, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(66));
        let made = p::build_class("InvalidParameter", "InvalidParameter", __NAME, vec![__g(47)?], ns)?;
        made
    });
    __set(49, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(67));
        ns.set(
            S::stripped_value,
            p::functools::property(Args::from([p::Func::plain(
                &Attribute_stripped_value_174__D,
                Attribute_stripped_value_174__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Attribute", "Attribute", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(50, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(69));
        ns.set(S::number, Val::None);
        let made = p::build_class("Section", "Section", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(51, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(70));
        ns.set(
            S::stripped_value,
            p::functools::property(Args::from([p::Func::plain(
                &Value_stripped_value_178__D,
                Value_stripped_value_178__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Value", "Value", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(52, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(72));
        ns.set(S::syntactic_break, Val::Bool(false));
        ns.set(
            S::params,
            p::functools::property(Args::from([p::Func::plain(
                &MimeParameters_params_179__D,
                MimeParameters_params_179__v,
                vec![],
            )]))?,
        );
        ns.set(S::__str__, p::Func::plain(&MimeParameters___str___200__D, MimeParameters___str___200__v, vec![]));
        let made = p::build_class("MimeParameters", "MimeParameters", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(53, {
        let mut ns = p::Namespace::default();
        ns.set(S::syntactic_break, Val::Bool(false));
        ns.set(
            S::params,
            p::functools::property(Args::from([p::Func::plain(
                &ParameterizedHeaderValue_params_206__D,
                ParameterizedHeaderValue_params_206__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("ParameterizedHeaderValue", "ParameterizedHeaderValue", __NAME, vec![__g(15)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part3() -> R<()> {
    __set(54, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(80));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(S::maintype, __k(81));
        ns.set(S::subtype, __k(82));
        let made = p::build_class("ContentType", "ContentType", __NAME, vec![__g(53)?], ns)?;
        made
    });
    __set(55, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(83));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(S::content_disposition, Val::None);
        let made = p::build_class("ContentDisposition", "ContentDisposition", __NAME, vec![__g(53)?], ns)?;
        made
    });
    __set(56, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(84));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(S::cte, __k(85));
        let made = p::build_class("ContentTransferEncoding", "ContentTransferEncoding", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(57, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(86));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        let made = p::build_class("HeaderLabel", "HeaderLabel", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(58, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(87));
        ns.set(S::as_ew_allowed, Val::Bool(false));
        ns.set(S::fold, p::Func::plain(&MsgID_fold_210__D, MsgID_fold_210__v, vec![]));
        let made = p::build_class("MsgID", "MsgID", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(59, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(88));
        let made = p::build_class("MessageID", "MessageID", __NAME, vec![__g(58)?], ns)?;
        made
    });
    __set(60, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(89));
        let made = p::build_class("InvalidMessageID", "InvalidMessageID", __NAME, vec![__g(59)?], ns)?;
        made
    });
    __set(61, {
        let mut ns = p::Namespace::default();
        ns.set(S::token_type, __k(90));
        let made = p::build_class("Header", "Header", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(62, {
        let mut ns = p::Namespace::default();
        ns.set(S::as_ew_allowed, Val::Bool(true));
        ns.set(S::ew_combine_allowed, Val::Bool(true));
        ns.set(S::syntactic_break, Val::Bool(true));
        ns.set(S::__new__, p::Func::plain(&Terminal___new___211__D, Terminal___new___211__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&Terminal___repr___214__D, Terminal___repr___214__v, vec![]));
        ns.set(S::pprint, p::Func::plain(&Terminal_pprint_215__D, Terminal_pprint_215__v, vec![]));
        ns.set(
            S::all_defects,
            p::functools::property(Args::from([p::Func::plain(
                &Terminal_all_defects_216__D,
                Terminal_all_defects_216__v,
                vec![],
            )]))?,
        );
        ns.set(S::_pp, p::Func::plain(&Terminal__pp_217__D, Terminal__pp_217__v, vec![Val::Unbound, __k(21)]));
        ns.set(
            S::pop_trailing_ws,
            p::Func::plain(&Terminal_pop_trailing_ws_218__D, Terminal_pop_trailing_ws_218__v, vec![]),
        );
        ns.set(
            S::comments,
            p::functools::property(Args::from([p::Func::plain(
                &Terminal_comments_219__D,
                Terminal_comments_219__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::contains_token_type,
            p::Func::plain(&Terminal_contains_token_type_220__D, Terminal_contains_token_type_220__v, vec![]),
        );
        ns.set(
            S::__getnewargs__,
            p::Func::plain(&Terminal___getnewargs___221__D, Terminal___getnewargs___221__v, vec![]),
        );
        let made = p::build_class("Terminal", "Terminal", __NAME, vec![__k(91)], ns)?;
        made
    });
    __set(63, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &WhiteSpaceTerminal_value_222__D,
                WhiteSpaceTerminal_value_222__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::startswith_fws,
            p::Func::plain(&WhiteSpaceTerminal_startswith_fws_223__D, WhiteSpaceTerminal_startswith_fws_223__v, vec![]),
        );
        let made = p::build_class("WhiteSpaceTerminal", "WhiteSpaceTerminal", __NAME, vec![__g(62)?], ns)?;
        made
    });
    __set(64, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &ValueTerminal_value_225__D,
                ValueTerminal_value_225__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::startswith_fws,
            p::Func::plain(&ValueTerminal_startswith_fws_226__D, ValueTerminal_startswith_fws_226__v, vec![]),
        );
        let made = p::build_class("ValueTerminal", "ValueTerminal", __NAME, vec![__g(62)?], ns)?;
        made
    });
    __set(65, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value,
            p::functools::property(Args::from([p::Func::plain(
                &EWWhiteSpaceTerminal_value_227__D,
                EWWhiteSpaceTerminal_value_227__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__str__,
            p::Func::plain(&EWWhiteSpaceTerminal___str___228__D, EWWhiteSpaceTerminal___str___228__v, vec![]),
        );
        let made = p::build_class("EWWhiteSpaceTerminal", "EWWhiteSpaceTerminal", __NAME, vec![__g(63)?], ns)?;
        made
    });
    __set(66, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "_InvalidEwError",
            "_InvalidEwError",
            __NAME,
            vec![crate::email::errors::g__HeaderParseError()?],
            ns,
        )?;
        made
    });
    __set(67, p::call(&__g(64)?, Args::from([__k(3), __k(95)]))?);
    __set(68, p::call(&__g(64)?, Args::from([__k(96), __k(97)]))?);
    let t229_ = Val::Bool(false);
    p::set_attr(&__g(68)?, S::as_ew_allowed, t229_)?;
    let t230_ = Val::Bool(false);
    p::set_attr(&__g(68)?, S::syntactic_break, t230_)?;
    __set(69, p::call(&__g(64)?, Args::from([__k(58), __k(98)]))?);
    __set(
        70,
        p::attr(
            &p::re::compile(Args::from([p::call_method(
                &__k(99),
                S::format,
                Args::from([p::strs::join("", &__g(1)?)?]),
            )?]))?,
            S::split,
        )?,
    );
    __set(
        71,
        p::attr(
            &p::re::compile(Args::from([p::call_method(
                &__k(100),
                S::format,
                Args::from([p::re::escape(Args::from([p::strs::join("", &__g(4)?)?]))?]),
            )?]))?,
            S::r#match,
        )?,
    );
    __set(72, p::attr(&p::re::compile(Args::from([__k(101)]))?, S::findall)?);
    __set(
        73,
        p::attr(
            &p::re::compile(Args::from([p::call_method(
                &__k(100),
                S::format,
                Args::from([p::re::escape(Args::from([p::strs::join("", &__g(8)?)?]))?]),
            )?]))?,
            S::r#match,
        )?,
    );
    __set(
        74,
        p::attr(
            &p::re::compile(Args::from([p::call_method(
                &__k(100),
                S::format,
                Args::from([p::re::escape(Args::from([p::strs::join("", &__g(10)?)?]))?]),
            )?]))?,
            S::r#match,
        )?,
    );
    __set(
        75,
        p::attr(
            &p::re::compile(Args::from([p::call_method(
                &__k(100),
                S::format,
                Args::from([p::re::escape(Args::from([p::strs::join("", &__g(11)?)?]))?]),
            )?]))?,
            S::r#match,
        )?,
    );
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1, __part2, __part3])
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
pub fn g__hexdigits() -> R {
    __g(0)
}
pub fn g__WSP() -> R {
    __g(1)
}
pub fn g__CFWS_LEADER() -> R {
    __g(2)
}
pub fn g__SPECIALS() -> R {
    __g(3)
}
pub fn g__ATOM_ENDS() -> R {
    __g(4)
}
pub fn g__DOT_ATOM_ENDS() -> R {
    __g(5)
}
pub fn g__PHRASE_ENDS() -> R {
    __g(6)
}
pub fn g__TSPECIALS() -> R {
    __g(7)
}
pub fn g__TOKEN_ENDS() -> R {
    __g(8)
}
pub fn g__ASPECIALS() -> R {
    __g(9)
}
pub fn g__ATTRIBUTE_ENDS() -> R {
    __g(10)
}
pub fn g__EXTENDED_ATTRIBUTE_ENDS() -> R {
    __g(11)
}
pub fn g__NLSET() -> R {
    __g(12)
}
pub fn g__SPECIALSNL() -> R {
    __g(13)
}
pub fn g__rfc2047_matcher() -> R {
    __g(14)
}
pub fn g__TokenList() -> R {
    __g(15)
}
pub fn g__WhiteSpaceTokenList() -> R {
    __g(16)
}
pub fn g__UnstructuredTokenList() -> R {
    __g(17)
}
pub fn g__Phrase() -> R {
    __g(18)
}
pub fn g__Word() -> R {
    __g(19)
}
pub fn g__CFWSList() -> R {
    __g(20)
}
pub fn g__Atom() -> R {
    __g(21)
}
pub fn g__Token() -> R {
    __g(22)
}
pub fn g__EncodedWord() -> R {
    __g(23)
}
pub fn g__QuotedString() -> R {
    __g(24)
}
pub fn g__BareQuotedString() -> R {
    __g(25)
}
pub fn g__Comment() -> R {
    __g(26)
}
pub fn g__AddressList() -> R {
    __g(27)
}
pub fn g__Address() -> R {
    __g(28)
}
pub fn g__MailboxList() -> R {
    __g(29)
}
pub fn g__GroupList() -> R {
    __g(30)
}
pub fn g__Group() -> R {
    __g(31)
}
pub fn g__NameAddr() -> R {
    __g(32)
}
pub fn g__AngleAddr() -> R {
    __g(33)
}
pub fn g__ObsRoute() -> R {
    __g(34)
}
pub fn g__Mailbox() -> R {
    __g(35)
}
pub fn g__InvalidMailbox() -> R {
    __g(36)
}
pub fn g__Domain() -> R {
    __g(37)
}
pub fn g__DotAtom() -> R {
    __g(38)
}
pub fn g__DotAtomText() -> R {
    __g(39)
}
pub fn g__NoFoldLiteral() -> R {
    __g(40)
}
pub fn g__AddrSpec() -> R {
    __g(41)
}
pub fn g__ObsLocalPart() -> R {
    __g(42)
}
pub fn g__DisplayName() -> R {
    __g(43)
}
pub fn g__LocalPart() -> R {
    __g(44)
}
pub fn g__DomainLiteral() -> R {
    __g(45)
}
pub fn g__MIMEVersion() -> R {
    __g(46)
}
pub fn g__Parameter() -> R {
    __g(47)
}
pub fn g__InvalidParameter() -> R {
    __g(48)
}
pub fn g__Attribute() -> R {
    __g(49)
}
pub fn g__Section() -> R {
    __g(50)
}
pub fn g__Value() -> R {
    __g(51)
}
pub fn g__MimeParameters() -> R {
    __g(52)
}
pub fn g__ParameterizedHeaderValue() -> R {
    __g(53)
}
pub fn g__ContentType() -> R {
    __g(54)
}
pub fn g__ContentDisposition() -> R {
    __g(55)
}
pub fn g__ContentTransferEncoding() -> R {
    __g(56)
}
pub fn g__HeaderLabel() -> R {
    __g(57)
}
pub fn g__MsgID() -> R {
    __g(58)
}
pub fn g__MessageID() -> R {
    __g(59)
}
pub fn g__InvalidMessageID() -> R {
    __g(60)
}
pub fn g__Header() -> R {
    __g(61)
}
pub fn g__Terminal() -> R {
    __g(62)
}
pub fn g__WhiteSpaceTerminal() -> R {
    __g(63)
}
pub fn g__ValueTerminal() -> R {
    __g(64)
}
pub fn g__EWWhiteSpaceTerminal() -> R {
    __g(65)
}
pub fn g___InvalidEwError() -> R {
    __g(66)
}
pub fn g__DOT() -> R {
    __g(67)
}
pub fn g__ListSeparator() -> R {
    __g(68)
}
pub fn g__RouteComponentMarker() -> R {
    __g(69)
}
pub fn g___wsp_splitter() -> R {
    __g(70)
}
pub fn g___non_atom_end_matcher() -> R {
    __g(71)
}
pub fn g___non_printable_finder() -> R {
    __g(72)
}
pub fn g___non_token_end_matcher() -> R {
    __g(73)
}
pub fn g___non_attribute_end_matcher() -> R {
    __g(74)
}
pub fn g___non_extended_attribute_end_matcher() -> R {
    __g(75)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "sys" => p::os::sys::module(),
        "urllib" => crate::urllib::module(),
        "itemgetter" => __k(268),
        "_ew" => crate::email::_encoded_words::module(),
        "errors" => crate::email::errors::module(),
        "utils" => crate::email::utils::module(),
        "make_quoted_pairs" => make_quoted_pairs__f(),
        "make_parenthesis_pairs" => make_parenthesis_pairs__f(),
        "quote_string" => quote_string__f(),
        "_validate_xtext" => _validate_xtext__f(),
        "_get_ptext_to_endchars" => _get_ptext_to_endchars__f(),
        "get_fws" => get_fws__f(),
        "get_encoded_word" => get_encoded_word__f(),
        "get_unstructured" => get_unstructured__f(),
        "get_qp_ctext" => get_qp_ctext__f(),
        "get_qcontent" => get_qcontent__f(),
        "get_atext" => get_atext__f(),
        "get_bare_quoted_string" => get_bare_quoted_string__f(),
        "get_comment" => get_comment__f(),
        "get_cfws" => get_cfws__f(),
        "get_quoted_string" => get_quoted_string__f(),
        "get_atom" => get_atom__f(),
        "get_dot_atom_text" => get_dot_atom_text__f(),
        "get_dot_atom" => get_dot_atom__f(),
        "get_word" => get_word__f(),
        "get_phrase" => get_phrase__f(),
        "get_local_part" => get_local_part__f(),
        "get_obs_local_part" => get_obs_local_part__f(),
        "get_dtext" => get_dtext__f(),
        "_check_for_early_dl_end" => _check_for_early_dl_end__f(),
        "get_domain_literal" => get_domain_literal__f(),
        "get_domain" => get_domain__f(),
        "get_addr_spec" => get_addr_spec__f(),
        "get_obs_route" => get_obs_route__f(),
        "get_angle_addr" => get_angle_addr__f(),
        "get_display_name" => get_display_name__f(),
        "get_name_addr" => get_name_addr__f(),
        "get_mailbox" => get_mailbox__f(),
        "get_invalid_mailbox" => get_invalid_mailbox__f(),
        "get_mailbox_list" => get_mailbox_list__f(),
        "get_group_list" => get_group_list__f(),
        "get_group" => get_group__f(),
        "get_address" => get_address__f(),
        "get_address_list" => get_address_list__f(),
        "get_no_fold_literal" => get_no_fold_literal__f(),
        "get_msg_id" => get_msg_id__f(),
        "parse_message_id" => parse_message_id__f(),
        "parse_mime_version" => parse_mime_version__f(),
        "get_invalid_parameter" => get_invalid_parameter__f(),
        "get_ttext" => get_ttext__f(),
        "get_token" => get_token__f(),
        "get_attrtext" => get_attrtext__f(),
        "get_attribute" => get_attribute__f(),
        "get_extended_attrtext" => get_extended_attrtext__f(),
        "get_extended_attribute" => get_extended_attribute__f(),
        "get_section" => get_section__f(),
        "get_value" => get_value__f(),
        "get_parameter" => get_parameter__f(),
        "parse_mime_parameters" => parse_mime_parameters__f(),
        "_find_mime_parameters" => _find_mime_parameters__f(),
        "parse_content_type_header" => parse_content_type_header__f(),
        "parse_content_disposition_header" => parse_content_disposition_header__f(),
        "parse_content_transfer_encoding_header" => parse_content_transfer_encoding_header__f(),
        "_steal_trailing_WSP_if_exists" => _steal_trailing_WSP_if_exists__f(),
        "_refold_parse_tree" => _refold_parse_tree__f(),
        "_fold_as_ew" => _fold_as_ew__f(),
        "_fold_mime_parameters" => _fold_mime_parameters__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(137); static __K: p::Globals = p::Globals::new(269); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str(" \t"),
    || Val::str("("),
    || Val::str("()<>@,:;.\\\"[]"),
    || Val::str("."),
    || Val::str(".\"("),
    || Val::str("/?="),
    || Val::str("*'%"),
    || Val::str("%"),
    || Val::str("\n"),
    || Val::str("\r"),
    || Val::str("\\"),
    || Val::str("\\\\"),
    || Val::str("\""),
    || Val::str("\\\""),
    || Val::str("\\("),
    || Val::str(")"),
    || Val::str("\\)"),
    || {
        Val::str(
            "\n   =\\?            # literal =?\n   [^?]*          # charset\n   \\?             # literal ?\n   [qQbB]         # literal 'q' or 'b', case insensitive\n   \\?             # literal ?\n  .*?             # encoded word\n  \\?=             # literal ?=\n",
        )
    },
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || p::tval(T::List),
    || Val::str(""),
    || Val::str("{}({})"),
    || p::tval(T::Property),
    || p::builtins::function(S::sum).unwrap_or_default(),
    || Val::str("{}{}/{}("),
    || Val::str("    !! invalid element in token list: {!r}"),
    || Val::str("    "),
    || Val::str(" Defects: {}"),
    || Val::str("{}){}"),
    || Val::str(" "),
    || Val::str("unstructured"),
    || Val::str("phrase"),
    || Val::str("word"),
    || Val::str("cfws"),
    || Val::str("atom"),
    || Val::str("token"),
    || Val::str("encoded-word"),
    || Val::str("quoted-string"),
    || Val::str("bare-quoted-string"),
    || Val::str("comment"),
    || Val::str("address-list"),
    || Val::str("address"),
    || Val::str("mailbox-list"),
    || Val::tuple([Val::str("mailbox"), Val::str("invalid-mailbox")]),
    || Val::str("group-list"),
    || Val::str("group"),
    || Val::str("name-addr"),
    || Val::str("angle-addr"),
    || Val::str("<>"),
    || Val::str("obs-route"),
    || Val::str("mailbox"),
    || Val::str("invalid-mailbox"),
    || Val::str("domain"),
    || Val::str("dot-atom"),
    || Val::str("dot-atom-text"),
    || Val::str("no-fold-literal"),
    || Val::str("addr-spec"),
    || Val::str("@"),
    || Val::str("obs-local-part"),
    || Val::str("display-name"),
    || Val::str("local-part"),
    || Val::str("domain-literal"),
    || Val::str("mime-version"),
    || Val::str("parameter"),
    || Val::str("us-ascii"),
    || Val::str("invalid-parameter"),
    || Val::str("attribute"),
    || Val::str("attrtext"),
    || Val::str("section"),
    || Val::str("value"),
    || Val::tuple([Val::str("quoted-string"), Val::str("attribute"), Val::str("extended-attribute")]),
    || Val::str("mime-parameters"),
    || Val::str("duplicate parameter name; duplicate(s) ignored"),
    || Val::str("duplicate parameter name; duplicate ignored"),
    || Val::str("inconsistent RFC2231 parameter numbering"),
    || Val::str("surrogateescape"),
    || Val::str("latin-1"),
    || Val::str("replace"),
    || Val::str("{}={}"),
    || Val::str("content-type"),
    || Val::str("text"),
    || Val::str("plain"),
    || Val::str("content-disposition"),
    || Val::str("content-transfer-encoding"),
    || Val::str("7bit"),
    || Val::str("header-label"),
    || Val::str("msg-id"),
    || Val::str("message-id"),
    || Val::str("invalid-message-id"),
    || Val::str("header"),
    || p::tval(T::Str),
    || Val::str("/"),
    || Val::str("{}{}/{}({}){}"),
    || Val::str(" {}"),
    || Val::str("dot"),
    || Val::str(","),
    || Val::str("list-separator"),
    || Val::str("route-component-marker"),
    || Val::str("([{}]+)"),
    || Val::str("[^{}]+"),
    || Val::str("[\\x00-\\x20\\x7F]"),
    || Val::str("Non-ASCII characters found in header token"),
    || Val::str("fws"),
    || Val::str("=?"),
    || Val::str("expected encoded word but found {}"),
    || Val::str("?="),
    || Val::str("?"),
    || Val::str("whitespace inside encoded word"),
    || Val::str("encoded word format invalid: '{}'"),
    || Val::str("missing trailing whitespace after encoded-word"),
    || Val::str("utext"),
    || Val::str("missing whitespace before encoded word"),
    || Val::str("()"),
    || Val::str("ptext"),
    || Val::str("expected atext but found '{}'"),
    || Val::str("atext"),
    || Val::str("expected '\"' but found '{}'"),
    || Val::str("vtext"),
    || Val::str("encoded word inside quoted string"),
    || Val::str("end of header inside quoted string"),
    || Val::str("expected '(' but found '{}'"),
    || Val::str("end of header inside comment"),
    || Val::str("expected atom but found '{}'"),
    || Val::str("expected atom at a start of dot-atom-text but found '{}'"),
    || Val::str("expected atom at end of dot-atom-text but found '{}'"),
    || Val::str("Expected 'atom' or 'quoted-string' but found nothing."),
    || Val::str("Expected 'atom' or 'quoted-string' but found '{}'"),
    || Val::str("phrase does not start with word"),
    || Val::str("period in 'phrase'"),
    || Val::str("comment found without atom"),
    || Val::str("expected local-part but found '{}'"),
    || Val::str("local-part is not dot-atom, quoted-string, or obs-local-part"),
    || Val::str("local-part is not a dot-atom (contains CFWS)"),
    || Val::str("ascii"),
    || Val::str("local-part contains non-ASCII characters)"),
    || Val::str("invalid repeated '.'"),
    || Val::str("misplaced-special"),
    || Val::str("'\\' character outside of quoted-string/ccontent"),
    || Val::str("missing '.' between words"),
    || Val::str("expected obs-local-part but found '{}'"),
    || Val::str("Invalid leading '.' in local part"),
    || Val::str("Invalid trailing '.' in local part"),
    || Val::str("invalid-obs-local-part"),
    || Val::str("[]"),
    || Val::str("quoted printable found in domain-literal"),
    || Val::str("end of input inside domain-literal"),
    || Val::str("]"),
    || Val::str("domain-literal-end"),
    || Val::str("expected domain-literal"),
    || Val::str("expected '[' at start of domain-literal but found '{}'"),
    || Val::str("["),
    || Val::str("domain-literal-start"),
    || Val::str("expected ']' at end of domain-literal but found '{}'"),
    || Val::str("expected domain but found '{}'"),
    || Val::str("Invalid Domain"),
    || Val::str("domain is not a dot-atom (contains CFWS)"),
    || Val::str("addr-spec local part with no domain"),
    || Val::str("address-at-symbol"),
    || Val::str("expected obs-route domain but found '{}'"),
    || Val::str("end of header while parsing obs-route"),
    || Val::str("expected ':' marking end of obs-route but found '{}'"),
    || Val::str(":"),
    || Val::str("end-of-obs-route-marker"),
    || Val::str("expected angle-addr but found '{}'"),
    || Val::str("<"),
    || Val::str("angle-addr-start"),
    || Val::str(">"),
    || Val::str("angle-addr-end"),
    || Val::str("null addr-spec in angle-addr"),
    || Val::str("obsolete route specification in angle-addr"),
    || Val::str("expected addr-spec or obs-route but found '{}'"),
    || Val::str("missing trailing '>' on angle-addr"),
    || Val::str("expected name-addr but found '{}'"),
    || Val::str("expected mailbox but found '{}'"),
    || Val::str(",;"),
    || Val::str("empty element in mailbox-list"),
    || Val::str("invalid mailbox in mailbox-list"),
    || Val::str("end of header before group-list"),
    || Val::str("end of header in group-list"),
    || Val::str("group-list with empty entries"),
    || Val::str("expected ':' at end of group display name but found '{}'"),
    || Val::str("group-display-name-terminator"),
    || Val::str(";"),
    || Val::str("group-terminator"),
    || Val::str("end of header in group"),
    || Val::str("expected ';' at end of group but found {}"),
    || Val::str("expected address but found '{}'"),
    || Val::str("address-list entry with no content"),
    || Val::str("invalid address in address-list"),
    || Val::str("empty element in address-list"),
    || Val::str("expected no-fold-literal but found '{}'"),
    || Val::str("expected '[' at the start of no-fold-literal but found '{}'"),
    || Val::str("no-fold-literal-start"),
    || Val::str("expected ']' at the end of no-fold-literal but found '{}'"),
    || Val::str("no-fold-literal-end"),
    || Val::str("expected msg-id but found '{}'"),
    || Val::str("msg-id-start"),
    || Val::str("obsolete id-left in msg-id"),
    || Val::str("expected dot-atom-text or obs-id-left but found '{}'"),
    || Val::str("msg-id with no id-right"),
    || Val::str("msg-id-end"),
    || Val::str("obsolete id-right in msg-id"),
    || Val::str("expected dot-atom-text, no-fold-literal or obs-id-right but found '{}'"),
    || Val::str("missing trailing '>' on msg-id"),
    || Val::str("Unexpected {!r}"),
    || Val::str("Invalid msg-id: {!r}"),
    || Val::str("Missing MIME version number (eg: 1.0)"),
    || Val::str("Expected MIME version number but found only CFWS"),
    || Val::str("Expected MIME major version number but found {!r}"),
    || Val::str("xtext"),
    || Val::str("digits"),
    || Val::str("Incomplete MIME version; found only major number"),
    || Val::str("version-separator"),
    || Val::str("Expected MIME minor version number but found {!r}"),
    || Val::str("Excess non-CFWS text after MIME version"),
    || Val::str("expected ttext but found '{}'"),
    || Val::str("ttext"),
    || Val::str("expected token but found '{}'"),
    || Val::str("expected attrtext but found {!r}"),
    || Val::str("expected extended attrtext but found {!r}"),
    || Val::str("extended-attrtext"),
    || Val::str("Expected section but found {}"),
    || Val::str("*"),
    || Val::str("section-marker"),
    || Val::str("Expected section number but found {}"),
    || Val::str("section number has an invalid leading 0"),
    || Val::str("Expected value but found end of string"),
    || Val::str("Expected value but found only {}"),
    || Val::str("Parameter contains name ({}) but no value"),
    || Val::str("Incomplete parameter"),
    || Val::str("extended-parameter-marker"),
    || Val::str("Parameter not followed by '='"),
    || Val::str("="),
    || Val::str("parameter-separator"),
    || Val::str("Quoted string value for extended parameter is invalid"),
    || Val::str("Parameter marked as extended but appears to have a quoted string value that is non-encoded"),
    || Val::str("Apparent initial-extended-value but attribute was not marked as extended or was not initial section"),
    || Val::str("Missing required charset/lang delimiters"),
    || Val::str("Expected RFC2231 char/lang encoding delimiter, but found {!r}"),
    || Val::str("'"),
    || Val::str("RFC2231-delimiter"),
    || Val::str("Expected RFC2231 char/lang encoding delimiter, but found {}"),
    || Val::str("DQUOTE"),
    || Val::str("parameter entry with no content"),
    || Val::str("invalid parameter {!r}"),
    || Val::str("parameter with invalid trailing text {!r}"),
    || Val::str("Missing content type specification"),
    || Val::str("Expected content maintype but found {!r}"),
    || Val::str("Invalid content type"),
    || Val::str("content-type-separator"),
    || Val::str("Expected content subtype but found {!r}"),
    || Val::str("Only parameters are valid after content type, but found {!r}"),
    || Val::str("Missing content disposition"),
    || Val::str("Expected content disposition but found {!r}"),
    || Val::str("Only parameters are valid after content disposition, but found {!r}"),
    || Val::str("Missing content transfer encoding"),
    || Val::str("Expected content transfer encoding but found {!r}"),
    || Val::str("Extra text after content transfer encoding"),
    || p::native_attr(&p::os::sys::module(), S::maxsize),
    || Val::str("utf-8"),
    || Val::str("wrap_as_ew_blocked"),
    || Val::str("unknown-8bit"),
    || Val::str("max_line_length is too small to fit an encoded word"),
    || Val::str("strict"),
    || Val::str("{}*={}''{}"),
    || Val::str("''"),
    || Val::str(" {}*{}*={}{}"),
    || p::native_attr(&p::functools::operator::module(), S::itemgetter),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "hexdigits",
    "WSP",
    "CFWS_LEADER",
    "SPECIALS",
    "ATOM_ENDS",
    "DOT_ATOM_ENDS",
    "PHRASE_ENDS",
    "TSPECIALS",
    "TOKEN_ENDS",
    "ASPECIALS",
    "ATTRIBUTE_ENDS",
    "EXTENDED_ATTRIBUTE_ENDS",
    "NLSET",
    "SPECIALSNL",
    "rfc2047_matcher",
    "TokenList",
    "WhiteSpaceTokenList",
    "UnstructuredTokenList",
    "Phrase",
    "Word",
    "CFWSList",
    "Atom",
    "Token",
    "EncodedWord",
    "QuotedString",
    "BareQuotedString",
    "Comment",
    "AddressList",
    "Address",
    "MailboxList",
    "GroupList",
    "Group",
    "NameAddr",
    "AngleAddr",
    "ObsRoute",
    "Mailbox",
    "InvalidMailbox",
    "Domain",
    "DotAtom",
    "DotAtomText",
    "NoFoldLiteral",
    "AddrSpec",
    "ObsLocalPart",
    "DisplayName",
    "LocalPart",
    "DomainLiteral",
    "MIMEVersion",
    "Parameter",
    "InvalidParameter",
    "Attribute",
    "Section",
    "Value",
    "MimeParameters",
    "ParameterizedHeaderValue",
    "ContentType",
    "ContentDisposition",
    "ContentTransferEncoding",
    "HeaderLabel",
    "MsgID",
    "MessageID",
    "InvalidMessageID",
    "Header",
    "Terminal",
    "WhiteSpaceTerminal",
    "ValueTerminal",
    "EWWhiteSpaceTerminal",
    "_InvalidEwError",
    "DOT",
    "ListSeparator",
    "RouteComponentMarker",
    "_wsp_splitter",
    "_non_atom_end_matcher",
    "_non_printable_finder",
    "_non_token_end_matcher",
    "_non_attribute_end_matcher",
    "_non_extended_attribute_end_matcher",
    "make_quoted_pairs",
    "make_parenthesis_pairs",
    "quote_string",
    "_validate_xtext",
    "_get_ptext_to_endchars",
    "get_fws",
    "get_encoded_word",
    "get_unstructured",
    "get_qp_ctext",
    "get_qcontent",
    "get_atext",
    "get_bare_quoted_string",
    "get_comment",
    "get_cfws",
    "get_quoted_string",
    "get_atom",
    "get_dot_atom_text",
    "get_dot_atom",
    "get_word",
    "get_phrase",
    "get_local_part",
    "get_obs_local_part",
    "get_dtext",
    "_check_for_early_dl_end",
    "get_domain_literal",
    "get_domain",
    "get_addr_spec",
    "get_obs_route",
    "get_angle_addr",
    "get_display_name",
    "get_name_addr",
    "get_mailbox",
    "get_invalid_mailbox",
    "get_mailbox_list",
    "get_group_list",
    "get_group",
    "get_address",
    "get_address_list",
    "get_no_fold_literal",
    "get_msg_id",
    "parse_message_id",
    "parse_mime_version",
    "get_invalid_parameter",
    "get_ttext",
    "get_token",
    "get_attrtext",
    "get_attribute",
    "get_extended_attrtext",
    "get_extended_attribute",
    "get_section",
    "get_value",
    "get_parameter",
    "parse_mime_parameters",
    "_find_mime_parameters",
    "parse_content_type_header",
    "parse_content_disposition_header",
    "parse_content_transfer_encoding_header",
    "_steal_trailing_WSP_if_exists",
    "_refold_parse_tree",
    "_fold_as_ew",
    "_fold_mime_parameters",
];
pub fn make_quoted_pairs(mut value: Val) -> R {
    return Ok(p::call_method(
        &p::call_method(&Val::Str(p::str(&value)?), S::replace, Args::from([__k(10), __k(11)]))?,
        S::replace,
        Args::from([__k(12), __k(13)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make_quoted_pairs__v(a: &mut [Val]) -> R {
    make_quoted_pairs(std::mem::take(&mut a[0]))
}
static make_quoted_pairs__D: p::FnDef = p::FnDef {
    name: "make_quoted_pairs",
    qualname: "make_quoted_pairs",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn make_quoted_pairs__f() -> Val {
    p::cached(&__G, 76, || p::Func::plain(&make_quoted_pairs__D, make_quoted_pairs__v, vec![]))
}
pub fn make_parenthesis_pairs(mut value: Val) -> R {
    return Ok(p::call_method(
        &p::call_method(
            &p::call_method(&Val::Str(p::str(&value)?), S::replace, Args::from([__k(10), __k(11)]))?,
            S::replace,
            Args::from([__k(1), __k(14)]),
        )?,
        S::replace,
        Args::from([__k(15), __k(16)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make_parenthesis_pairs__v(a: &mut [Val]) -> R {
    make_parenthesis_pairs(std::mem::take(&mut a[0]))
}
static make_parenthesis_pairs__D: p::FnDef = p::FnDef {
    name: "make_parenthesis_pairs",
    qualname: "make_parenthesis_pairs",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn make_parenthesis_pairs__f() -> Val {
    p::cached(&__G, 77, || p::Func::plain(&make_parenthesis_pairs__D, make_parenthesis_pairs__v, vec![]))
}
pub fn quote_string(mut value: Val) -> R {
    let mut escaped = Val::Unbound;
    escaped = make_quoted_pairs(value.clone())?;
    return Ok({
        let mut s1_ = String::new();
        s1_.push_str("\"");
        p::piece(&mut s1_, &escaped, ' ', "")?;
        s1_.push_str("\"");
        Val::str(s1_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote_string__v(a: &mut [Val]) -> R {
    quote_string(std::mem::take(&mut a[0]))
}
static quote_string__D: p::FnDef =
    p::FnDef { name: "quote_string", qualname: "quote_string", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn quote_string__f() -> Val {
    p::cached(&__G, 78, || p::Func::plain(&quote_string__D, quote_string__v, vec![]))
}
pub fn TokenList___init___2(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::super_call(&__g(15)?, &self_, S::__init__, {
        let mut a3_ = Args::default();
        a3_.extend(&args)?;
        a3_.extend_kw(&kw)?;
        a3_
    })?;
    let t4_ = Val::list(vec![]);
    p::set_attr(&self_, S::defects, t4_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList___init___2__v(a: &mut [Val]) -> R {
    TokenList___init___2(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static TokenList___init___2__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "TokenList.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn TokenList___str___5(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(21),
        S::join,
        Args::from([Val::list({
            let mut v6_: Vec<Val> = vec![];
            let mut it7_ = p::iter(&self_)?;
            while let Some(t8_) = it7_.next()? {
                let mut x = Val::Unbound;
                x = t8_;
                v6_.push(Val::Str(p::str(&x)?));
            }
            v6_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList___str___5__v(a: &mut [Val]) -> R {
    TokenList___str___5(std::mem::take(&mut a[0]))
}
static TokenList___str___5__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "TokenList.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn TokenList___repr___9(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(22),
        S::format,
        Args::from([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::super_call(&__g(15)?, &self_, S::__repr__, Args::default())?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList___repr___9__v(a: &mut [Val]) -> R {
    TokenList___repr___9(std::mem::take(&mut a[0]))
}
static TokenList___repr___9__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "TokenList.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TokenList_value_10(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(21),
        S::join,
        Args::from([Val::list({
            let mut v11_: Vec<Val> = vec![];
            let mut it12_ = p::iter(&self_)?;
            while let Some(t13_) = it12_.next()? {
                let mut x = Val::Unbound;
                x = t13_;
                if !p::truthy(&p::attr(&x, S::value)?)? {
                    continue;
                }
                v11_.push(p::attr(&x, S::value)?);
            }
            v11_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_value_10__v(a: &mut [Val]) -> R {
    TokenList_value_10(std::mem::take(&mut a[0]))
}
static TokenList_value_10__D: p::FnDef =
    p::FnDef { name: "value", qualname: "TokenList.value", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
static TokenList_all_defects_genexpr_15__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "TokenList.all_defects.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn TokenList_all_defects_14(mut self_: Val) -> R {
    return Ok(p::call(
        &__k(24),
        Args::from([
            p::call1(
                &{
                    p::Func::closure(
                        &TokenList_all_defects_genexpr_15__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut arg0__ = std::mem::take(&mut a__[0]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut x = Val::Unbound;
                                let mut it16_ = p::iter(&arg0__)?;
                                'l18_: while let Some(t17_) = it16_.next()? {
                                    x = t17_;
                                    y__.give(p::attr(&x, S::all_defects)?).await?;
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                },
                p::builtins::iter_value(&self_)?,
            )?,
            p::attr(&self_, S::defects)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_all_defects_14__v(a: &mut [Val]) -> R {
    TokenList_all_defects_14(std::mem::take(&mut a[0]))
}
static TokenList_all_defects_14__D: p::FnDef = p::FnDef {
    name: "all_defects",
    qualname: "TokenList.all_defects",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TokenList_startswith_fws_19(mut self_: Val) -> R {
    return Ok(p::call_method(&p::at(&self_, 0i64)?, S::startswith_fws, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_startswith_fws_19__v(a: &mut [Val]) -> R {
    TokenList_startswith_fws_19(std::mem::take(&mut a[0]))
}
static TokenList_startswith_fws_19__D: p::FnDef = p::FnDef {
    name: "startswith_fws",
    qualname: "TokenList.startswith_fws",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TokenList_as_ew_allowed_20(mut self_: Val) -> R {
    return Ok(Val::Bool('any22_: {
        let mut it23_ = p::iter(&self_)?;
        while let Some(t24_) = it23_.next()? {
            let mut part = Val::Unbound;
            part = t24_;
            if !p::truthy(&p::attr(&part, S::as_ew_allowed)?)? {
                break 'any22_ false;
            }
        }
        true
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_as_ew_allowed_20__v(a: &mut [Val]) -> R {
    TokenList_as_ew_allowed_20(std::mem::take(&mut a[0]))
}
static TokenList_as_ew_allowed_20__D: p::FnDef = p::FnDef {
    name: "as_ew_allowed",
    qualname: "TokenList.as_ew_allowed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TokenList_comments_25(mut self_: Val) -> R {
    let mut comments = Val::Unbound;
    let mut token = Val::Unbound;
    comments = Val::list(vec![]);
    let mut it26_ = p::iter(&self_)?;
    'l28_: while let Some(t27_) = it26_.next()? {
        token = t27_;
        p::call_method(&comments, S::extend, Args::from([p::attr(&token, S::comments)?]))?;
    }
    return Ok(comments.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_comments_25__v(a: &mut [Val]) -> R {
    TokenList_comments_25(std::mem::take(&mut a[0]))
}
static TokenList_comments_25__D: p::FnDef = p::FnDef {
    name: "comments",
    qualname: "TokenList.comments",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TokenList_contains_token_type_29(mut self_: Val, mut token_types: Val) -> R {
    let mut t = Val::Unbound;
    if p::contains(&token_types, &p::attr(&self_, S::token_type)?)? {
        return Ok(Val::Bool(true));
    }
    let mut it30_ = p::iter(&self_)?;
    'l32_: while let Some(t31_) = it30_.next()? {
        t = t31_;
        if p::truthy(&p::call_method(&t, S::contains_token_type, {
            let mut a33_ = Args::default();
            a33_.extend(&token_types)?;
            a33_
        })?)? {
            return Ok(Val::Bool(true));
        }
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_contains_token_type_29__v(a: &mut [Val]) -> R {
    TokenList_contains_token_type_29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TokenList_contains_token_type_29__D: p::FnDef = p::FnDef {
    name: "contains_token_type",
    qualname: "TokenList.contains_token_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::token_types, p::Kind::Rest)],
};
pub fn TokenList_fold_34(mut self_: Val, mut policy: Val) -> R {
    return Ok(_refold_parse_tree(self_.clone(), policy.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_fold_34__v(a: &mut [Val]) -> R {
    TokenList_fold_34(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TokenList_fold_34__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "TokenList.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::policy, p::Kind::KeywordOnly)],
};
pub fn TokenList_pprint_35(mut self_: Val, mut indent: Val) -> R {
    p::builtins::print(Args::from([p::call_method(
        &self_,
        S::ppstr,
        Args::default().with(S::indent, indent.clone()),
    )?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_pprint_35__v(a: &mut [Val]) -> R {
    TokenList_pprint_35(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TokenList_pprint_35__D: p::FnDef = p::FnDef {
    name: "pprint",
    qualname: "TokenList.pprint",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::indent, p::Kind::Normal)],
};
pub fn TokenList_ppstr_36(mut self_: Val, mut indent: Val) -> R {
    return Ok(p::strs::join("\n", &p::call_method(&self_, S::_pp, Args::default().with(S::indent, indent.clone()))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TokenList_ppstr_36__v(a: &mut [Val]) -> R {
    TokenList_ppstr_36(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TokenList_ppstr_36__D: p::FnDef = p::FnDef {
    name: "ppstr",
    qualname: "TokenList.ppstr",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::indent, p::Kind::Normal)],
};
pub fn TokenList__pp_37(mut self_: Val, mut indent: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut token = Val::Unbound;
        let mut extra = Val::Unbound;
        y__.give(p::call_method(
            &__k(25),
            S::format,
            Args::from([
                indent.clone(),
                p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
                p::attr(&self_, S::token_type)?,
            ]),
        )?)
        .await?;
        let mut it38_ = p::iter(&self_)?;
        'l40_: while let Some(t39_) = it38_.next()? {
            token = t39_;
            if !p::has_attr(&token, S::_pp)? {
                y__.give(p::add(&indent, &p::call_method(&__k(26), S::format, Args::from([token.clone()]))?)?).await?;
            } else {
                y__.from(&p::call_method(&token, S::_pp, Args::from([p::add(&indent, &__k(27))?]))?).await?;
            }
        }
        if p::truthy(&p::attr(&self_, S::defects)?)? {
            extra = p::call_method(&__k(28), S::format, Args::from([p::attr(&self_, S::defects)?]))?;
        } else {
            extra = __k(21);
        }
        y__.give(p::call_method(&__k(29), S::format, Args::from([indent.clone(), extra.clone()]))?).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn TokenList__pp_37__v(a: &mut [Val]) -> R {
    TokenList__pp_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static TokenList__pp_37__D: p::FnDef = p::FnDef {
    name: "_pp",
    qualname: "TokenList._pp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::indent, p::Kind::Normal)],
};
pub fn WhiteSpaceTokenList_value_41(mut self_: Val) -> R {
    return Ok(__k(30));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn WhiteSpaceTokenList_value_41__v(a: &mut [Val]) -> R {
    WhiteSpaceTokenList_value_41(std::mem::take(&mut a[0]))
}
static WhiteSpaceTokenList_value_41__D: p::FnDef = p::FnDef {
    name: "value",
    qualname: "WhiteSpaceTokenList.value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn WhiteSpaceTokenList_comments_42(mut self_: Val) -> R {
    return Ok({
        let mut v43_: Vec<Val> = vec![];
        let mut it44_ = p::iter(&self_)?;
        while let Some(t45_) = it44_.next()? {
            let mut x = Val::Unbound;
            x = t45_;
            if !p::eq_str(&p::attr(&x, S::token_type)?, "comment")? {
                continue;
            }
            v43_.push(p::attr(&x, S::content)?);
        }
        Val::list(v43_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn WhiteSpaceTokenList_comments_42__v(a: &mut [Val]) -> R {
    WhiteSpaceTokenList_comments_42(std::mem::take(&mut a[0]))
}
static WhiteSpaceTokenList_comments_42__D: p::FnDef = p::FnDef {
    name: "comments",
    qualname: "WhiteSpaceTokenList.comments",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn QuotedString_content_46(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it47_ = p::iter(&self_)?;
    'l49_: while let Some(t48_) = it47_.next()? {
        x = t48_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "bare-quoted-string")? {
            return Ok(p::attr(&x, S::value)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QuotedString_content_46__v(a: &mut [Val]) -> R {
    QuotedString_content_46(std::mem::take(&mut a[0]))
}
static QuotedString_content_46__D: p::FnDef = p::FnDef {
    name: "content",
    qualname: "QuotedString.content",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn QuotedString_quoted_value_50(mut self_: Val) -> R {
    let mut res = Val::Unbound;
    let mut x = Val::Unbound;
    res = Val::list(vec![]);
    let mut it51_ = p::iter(&self_)?;
    'l53_: while let Some(t52_) = it51_.next()? {
        x = t52_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "bare-quoted-string")? {
            p::call_method(&res, S::append, Args::from([Val::Str(p::str(&x)?)]))?;
        } else {
            p::call_method(&res, S::append, Args::from([p::attr(&x, S::value)?]))?;
        }
    }
    return Ok(p::strs::join("", &res)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QuotedString_quoted_value_50__v(a: &mut [Val]) -> R {
    QuotedString_quoted_value_50(std::mem::take(&mut a[0]))
}
static QuotedString_quoted_value_50__D: p::FnDef = p::FnDef {
    name: "quoted_value",
    qualname: "QuotedString.quoted_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn QuotedString_stripped_value_54(mut self_: Val) -> R {
    let mut token = Val::Unbound;
    let mut it55_ = p::iter(&self_)?;
    'l57_: while let Some(t56_) = it55_.next()? {
        token = t56_;
        if p::eq_str(&p::attr(&token, S::token_type)?, "bare-quoted-string")? {
            return Ok(p::attr(&token, S::value)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn QuotedString_stripped_value_54__v(a: &mut [Val]) -> R {
    QuotedString_stripped_value_54(std::mem::take(&mut a[0]))
}
static QuotedString_stripped_value_54__D: p::FnDef = p::FnDef {
    name: "stripped_value",
    qualname: "QuotedString.stripped_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BareQuotedString___str___58(mut self_: Val) -> R {
    return Ok(quote_string(p::call_method(
        &__k(21),
        S::join,
        Args::from([Val::list({
            let mut v59_: Vec<Val> = vec![];
            let mut it60_ = p::iter(&self_)?;
            while let Some(t61_) = it60_.next()? {
                let mut x = Val::Unbound;
                x = t61_;
                v59_.push(Val::Str(p::str(&x)?));
            }
            v59_
        })]),
    )?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BareQuotedString___str___58__v(a: &mut [Val]) -> R {
    BareQuotedString___str___58(std::mem::take(&mut a[0]))
}
static BareQuotedString___str___58__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "BareQuotedString.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BareQuotedString_value_62(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(21),
        S::join,
        Args::from([Val::list({
            let mut v63_: Vec<Val> = vec![];
            let mut it64_ = p::iter(&self_)?;
            while let Some(t65_) = it64_.next()? {
                let mut x = Val::Unbound;
                x = t65_;
                v63_.push(Val::Str(p::str(&x)?));
            }
            v63_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BareQuotedString_value_62__v(a: &mut [Val]) -> R {
    BareQuotedString_value_62(std::mem::take(&mut a[0]))
}
static BareQuotedString_value_62__D: p::FnDef = p::FnDef {
    name: "value",
    qualname: "BareQuotedString.value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Comment___str___66(mut self_: Val) -> R {
    return Ok(p::strs::join(
        "",
        &p::call(
            &__k(24),
            Args::from([
                Val::list(vec![
                    Val::list(vec![__k(1)]),
                    {
                        let mut v67_: Vec<Val> = vec![];
                        let mut it68_ = p::iter(&self_)?;
                        while let Some(t69_) = it68_.next()? {
                            let mut x = Val::Unbound;
                            x = t69_;
                            v67_.push(p::call_method(&self_, S::quote, Args::from([x.clone()]))?);
                        }
                        Val::list(v67_)
                    },
                    Val::list(vec![__k(15)]),
                ]),
                Val::list(vec![]),
            ]),
        )?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Comment___str___66__v(a: &mut [Val]) -> R {
    Comment___str___66(std::mem::take(&mut a[0]))
}
static Comment___str___66__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Comment.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Comment_quote_70(mut self_: Val, mut value: Val) -> R {
    if p::eq_str(&p::attr(&value, S::token_type)?, "comment")? {
        return Ok(Val::Str(p::str(&value)?));
    }
    return Ok(p::call_method(
        &p::call_method(
            &p::call_method(&Val::Str(p::str(&value)?), S::replace, Args::from([__k(10), __k(11)]))?,
            S::replace,
            Args::from([__k(1), __k(14)]),
        )?,
        S::replace,
        Args::from([__k(15), __k(16)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Comment_quote_70__v(a: &mut [Val]) -> R {
    Comment_quote_70(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Comment_quote_70__D: p::FnDef = p::FnDef {
    name: "quote",
    qualname: "Comment.quote",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Comment_content_71(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(21),
        S::join,
        Args::from([Val::list({
            let mut v72_: Vec<Val> = vec![];
            let mut it73_ = p::iter(&self_)?;
            while let Some(t74_) = it73_.next()? {
                let mut x = Val::Unbound;
                x = t74_;
                v72_.push(Val::Str(p::str(&x)?));
            }
            v72_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Comment_content_71__v(a: &mut [Val]) -> R {
    Comment_content_71(std::mem::take(&mut a[0]))
}
static Comment_content_71__D: p::FnDef =
    p::FnDef { name: "content", qualname: "Comment.content", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Comment_comments_75(mut self_: Val) -> R {
    return Ok(Val::list(vec![p::attr(&self_, S::content)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Comment_comments_75__v(a: &mut [Val]) -> R {
    Comment_comments_75(std::mem::take(&mut a[0]))
}
static Comment_comments_75__D: p::FnDef =
    p::FnDef { name: "comments", qualname: "Comment.comments", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AddressList_addresses_76(mut self_: Val) -> R {
    return Ok({
        let mut v77_: Vec<Val> = vec![];
        let mut it78_ = p::iter(&self_)?;
        while let Some(t79_) = it78_.next()? {
            let mut x = Val::Unbound;
            x = t79_;
            if !p::eq_str(&p::attr(&x, S::token_type)?, "address")? {
                continue;
            }
            v77_.push(x.clone());
        }
        Val::list(v77_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList_addresses_76__v(a: &mut [Val]) -> R {
    AddressList_addresses_76(std::mem::take(&mut a[0]))
}
static AddressList_addresses_76__D: p::FnDef = p::FnDef {
    name: "addresses",
    qualname: "AddressList.addresses",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static AddressList_mailboxes_genexpr_81__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "AddressList.mailboxes.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn AddressList_mailboxes_80(mut self_: Val) -> R {
    return Ok(p::call(
        &__k(24),
        Args::from([
            p::call1(
                &{
                    p::Func::closure(
                        &AddressList_mailboxes_genexpr_81__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut arg0__ = std::mem::take(&mut a__[0]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut x = Val::Unbound;
                                let mut it82_ = p::iter(&arg0__)?;
                                'l84_: while let Some(t83_) = it82_.next()? {
                                    x = t83_;
                                    if p::eq_str(&p::attr(&x, S::token_type)?, "address")? {
                                        y__.give(p::attr(&x, S::mailboxes)?).await?;
                                    }
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                },
                p::builtins::iter_value(&self_)?,
            )?,
            Val::list(vec![]),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList_mailboxes_80__v(a: &mut [Val]) -> R {
    AddressList_mailboxes_80(std::mem::take(&mut a[0]))
}
static AddressList_mailboxes_80__D: p::FnDef = p::FnDef {
    name: "mailboxes",
    qualname: "AddressList.mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static AddressList_all_mailboxes_genexpr_86__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "AddressList.all_mailboxes.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn AddressList_all_mailboxes_85(mut self_: Val) -> R {
    return Ok(p::call(
        &__k(24),
        Args::from([
            p::call1(
                &{
                    p::Func::closure(
                        &AddressList_all_mailboxes_genexpr_86__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut arg0__ = std::mem::take(&mut a__[0]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut x = Val::Unbound;
                                let mut it87_ = p::iter(&arg0__)?;
                                'l89_: while let Some(t88_) = it87_.next()? {
                                    x = t88_;
                                    if p::eq_str(&p::attr(&x, S::token_type)?, "address")? {
                                        y__.give(p::attr(&x, S::all_mailboxes)?).await?;
                                    }
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                },
                p::builtins::iter_value(&self_)?,
            )?,
            Val::list(vec![]),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList_all_mailboxes_85__v(a: &mut [Val]) -> R {
    AddressList_all_mailboxes_85(std::mem::take(&mut a[0]))
}
static AddressList_all_mailboxes_85__D: p::FnDef = p::FnDef {
    name: "all_mailboxes",
    qualname: "AddressList.all_mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Address_display_name_90(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "group")? {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::display_name)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_display_name_90__v(a: &mut [Val]) -> R {
    Address_display_name_90(std::mem::take(&mut a[0]))
}
static Address_display_name_90__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "Address.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Address_mailboxes_91(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "mailbox")? {
        return Ok(Val::list(vec![p::at(&self_, 0i64)?]));
    } else {
        if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "invalid-mailbox")? {
            return Ok(Val::list(vec![]));
        }
    }
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_mailboxes_91__v(a: &mut [Val]) -> R {
    Address_mailboxes_91(std::mem::take(&mut a[0]))
}
static Address_mailboxes_91__D: p::FnDef = p::FnDef {
    name: "mailboxes",
    qualname: "Address.mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Address_all_mailboxes_92(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "mailbox")? {
        return Ok(Val::list(vec![p::at(&self_, 0i64)?]));
    } else {
        if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "invalid-mailbox")? {
            return Ok(Val::list(vec![p::at(&self_, 0i64)?]));
        }
    }
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::all_mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_all_mailboxes_92__v(a: &mut [Val]) -> R {
    Address_all_mailboxes_92(std::mem::take(&mut a[0]))
}
static Address_all_mailboxes_92__D: p::FnDef = p::FnDef {
    name: "all_mailboxes",
    qualname: "Address.all_mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MailboxList_mailboxes_93(mut self_: Val) -> R {
    return Ok({
        let mut v94_: Vec<Val> = vec![];
        let mut it95_ = p::iter(&self_)?;
        while let Some(t96_) = it95_.next()? {
            let mut x = Val::Unbound;
            x = t96_;
            if !p::eq_str(&p::attr(&x, S::token_type)?, "mailbox")? {
                continue;
            }
            v94_.push(x.clone());
        }
        Val::list(v94_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MailboxList_mailboxes_93__v(a: &mut [Val]) -> R {
    MailboxList_mailboxes_93(std::mem::take(&mut a[0]))
}
static MailboxList_mailboxes_93__D: p::FnDef = p::FnDef {
    name: "mailboxes",
    qualname: "MailboxList.mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MailboxList_all_mailboxes_97(mut self_: Val) -> R {
    return Ok({
        let mut v98_: Vec<Val> = vec![];
        let mut it99_ = p::iter(&self_)?;
        while let Some(t100_) = it99_.next()? {
            let mut x = Val::Unbound;
            x = t100_;
            if !p::contains(&__k(44), &p::attr(&x, S::token_type)?)? {
                continue;
            }
            v98_.push(x.clone());
        }
        Val::list(v98_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MailboxList_all_mailboxes_97__v(a: &mut [Val]) -> R {
    MailboxList_all_mailboxes_97(std::mem::take(&mut a[0]))
}
static MailboxList_all_mailboxes_97__D: p::FnDef = p::FnDef {
    name: "all_mailboxes",
    qualname: "MailboxList.all_mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn GroupList_mailboxes_101(mut self_: Val) -> R {
    if (!p::truthy(&self_)? || !p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "mailbox-list")?) {
        return Ok(Val::list(vec![]));
    }
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn GroupList_mailboxes_101__v(a: &mut [Val]) -> R {
    GroupList_mailboxes_101(std::mem::take(&mut a[0]))
}
static GroupList_mailboxes_101__D: p::FnDef = p::FnDef {
    name: "mailboxes",
    qualname: "GroupList.mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn GroupList_all_mailboxes_102(mut self_: Val) -> R {
    if (!p::truthy(&self_)? || !p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "mailbox-list")?) {
        return Ok(Val::list(vec![]));
    }
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::all_mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn GroupList_all_mailboxes_102__v(a: &mut [Val]) -> R {
    GroupList_all_mailboxes_102(std::mem::take(&mut a[0]))
}
static GroupList_all_mailboxes_102__D: p::FnDef = p::FnDef {
    name: "all_mailboxes",
    qualname: "GroupList.all_mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Group_mailboxes_103(mut self_: Val) -> R {
    if !p::eq_str(&p::attr(&p::at(&self_, 2i64)?, S::token_type)?, "group-list")? {
        return Ok(Val::list(vec![]));
    }
    return Ok(p::attr(&p::at(&self_, 2i64)?, S::mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group_mailboxes_103__v(a: &mut [Val]) -> R {
    Group_mailboxes_103(std::mem::take(&mut a[0]))
}
static Group_mailboxes_103__D: p::FnDef =
    p::FnDef { name: "mailboxes", qualname: "Group.mailboxes", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Group_all_mailboxes_104(mut self_: Val) -> R {
    if !p::eq_str(&p::attr(&p::at(&self_, 2i64)?, S::token_type)?, "group-list")? {
        return Ok(Val::list(vec![]));
    }
    return Ok(p::attr(&p::at(&self_, 2i64)?, S::all_mailboxes)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group_all_mailboxes_104__v(a: &mut [Val]) -> R {
    Group_all_mailboxes_104(std::mem::take(&mut a[0]))
}
static Group_all_mailboxes_104__D: p::FnDef = p::FnDef {
    name: "all_mailboxes",
    qualname: "Group.all_mailboxes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Group_display_name_105(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::display_name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group_display_name_105__v(a: &mut [Val]) -> R {
    Group_display_name_105(std::mem::take(&mut a[0]))
}
static Group_display_name_105__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "Group.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn NameAddr_display_name_106(mut self_: Val) -> R {
    if p::eq(p::len(&self_)?, 1i64)? {
        return Ok(Val::None);
    }
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::display_name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NameAddr_display_name_106__v(a: &mut [Val]) -> R {
    NameAddr_display_name_106(std::mem::take(&mut a[0]))
}
static NameAddr_display_name_106__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "NameAddr.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn NameAddr_local_part_107(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, (-1i64))?, S::local_part)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NameAddr_local_part_107__v(a: &mut [Val]) -> R {
    NameAddr_local_part_107(std::mem::take(&mut a[0]))
}
static NameAddr_local_part_107__D: p::FnDef = p::FnDef {
    name: "local_part",
    qualname: "NameAddr.local_part",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn NameAddr_domain_108(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, (-1i64))?, S::domain)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NameAddr_domain_108__v(a: &mut [Val]) -> R {
    NameAddr_domain_108(std::mem::take(&mut a[0]))
}
static NameAddr_domain_108__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "NameAddr.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn NameAddr_route_109(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, (-1i64))?, S::route)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NameAddr_route_109__v(a: &mut [Val]) -> R {
    NameAddr_route_109(std::mem::take(&mut a[0]))
}
static NameAddr_route_109__D: p::FnDef =
    p::FnDef { name: "route", qualname: "NameAddr.route", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn NameAddr_addr_spec_110(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, (-1i64))?, S::addr_spec)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NameAddr_addr_spec_110__v(a: &mut [Val]) -> R {
    NameAddr_addr_spec_110(std::mem::take(&mut a[0]))
}
static NameAddr_addr_spec_110__D: p::FnDef = p::FnDef {
    name: "addr_spec",
    qualname: "NameAddr.addr_spec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AngleAddr_local_part_111(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it112_ = p::iter(&self_)?;
    'l114_: while let Some(t113_) = it112_.next()? {
        x = t113_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "addr-spec")? {
            return Ok(p::attr(&x, S::local_part)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AngleAddr_local_part_111__v(a: &mut [Val]) -> R {
    AngleAddr_local_part_111(std::mem::take(&mut a[0]))
}
static AngleAddr_local_part_111__D: p::FnDef = p::FnDef {
    name: "local_part",
    qualname: "AngleAddr.local_part",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AngleAddr_domain_115(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it116_ = p::iter(&self_)?;
    'l118_: while let Some(t117_) = it116_.next()? {
        x = t117_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "addr-spec")? {
            return Ok(p::attr(&x, S::domain)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AngleAddr_domain_115__v(a: &mut [Val]) -> R {
    AngleAddr_domain_115(std::mem::take(&mut a[0]))
}
static AngleAddr_domain_115__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "AngleAddr.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AngleAddr_route_119(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it120_ = p::iter(&self_)?;
    'l122_: while let Some(t121_) = it120_.next()? {
        x = t121_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "obs-route")? {
            return Ok(p::attr(&x, S::domains)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AngleAddr_route_119__v(a: &mut [Val]) -> R {
    AngleAddr_route_119(std::mem::take(&mut a[0]))
}
static AngleAddr_route_119__D: p::FnDef =
    p::FnDef { name: "route", qualname: "AngleAddr.route", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AngleAddr_addr_spec_123(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it124_ = p::iter(&self_)?;
    'e127_: {
        'l126_: while let Some(t125_) = it124_.next()? {
            x = t125_;
            if p::eq_str(&p::attr(&x, S::token_type)?, "addr-spec")? {
                if p::truthy(&p::attr(&x, S::local_part)?)? {
                    return Ok(p::attr(&x, S::addr_spec)?);
                } else {
                    return Ok(p::add(&quote_string(p::attr(&x, S::local_part)?)?, &p::attr(&x, S::addr_spec)?)?);
                }
            }
        }
        return Ok(__k(49));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AngleAddr_addr_spec_123__v(a: &mut [Val]) -> R {
    AngleAddr_addr_spec_123(std::mem::take(&mut a[0]))
}
static AngleAddr_addr_spec_123__D: p::FnDef = p::FnDef {
    name: "addr_spec",
    qualname: "AngleAddr.addr_spec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ObsRoute_domains_128(mut self_: Val) -> R {
    return Ok({
        let mut v129_: Vec<Val> = vec![];
        let mut it130_ = p::iter(&self_)?;
        while let Some(t131_) = it130_.next()? {
            let mut x = Val::Unbound;
            x = t131_;
            if !p::eq_str(&p::attr(&x, S::token_type)?, "domain")? {
                continue;
            }
            v129_.push(p::attr(&x, S::domain)?);
        }
        Val::list(v129_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ObsRoute_domains_128__v(a: &mut [Val]) -> R {
    ObsRoute_domains_128(std::mem::take(&mut a[0]))
}
static ObsRoute_domains_128__D: p::FnDef =
    p::FnDef { name: "domains", qualname: "ObsRoute.domains", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Mailbox_display_name_132(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "name-addr")? {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::display_name)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Mailbox_display_name_132__v(a: &mut [Val]) -> R {
    Mailbox_display_name_132(std::mem::take(&mut a[0]))
}
static Mailbox_display_name_132__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "Mailbox.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Mailbox_local_part_133(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::local_part)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Mailbox_local_part_133__v(a: &mut [Val]) -> R {
    Mailbox_local_part_133(std::mem::take(&mut a[0]))
}
static Mailbox_local_part_133__D: p::FnDef = p::FnDef {
    name: "local_part",
    qualname: "Mailbox.local_part",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Mailbox_domain_134(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::domain)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Mailbox_domain_134__v(a: &mut [Val]) -> R {
    Mailbox_domain_134(std::mem::take(&mut a[0]))
}
static Mailbox_domain_134__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "Mailbox.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Mailbox_route_135(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "name-addr")? {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::route)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Mailbox_route_135__v(a: &mut [Val]) -> R {
    Mailbox_route_135(std::mem::take(&mut a[0]))
}
static Mailbox_route_135__D: p::FnDef =
    p::FnDef { name: "route", qualname: "Mailbox.route", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Mailbox_addr_spec_136(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::addr_spec)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Mailbox_addr_spec_136__v(a: &mut [Val]) -> R {
    Mailbox_addr_spec_136(std::mem::take(&mut a[0]))
}
static Mailbox_addr_spec_136__D: p::FnDef = p::FnDef {
    name: "addr_spec",
    qualname: "Mailbox.addr_spec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn InvalidMailbox_display_name_137(mut self_: Val) -> R {
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn InvalidMailbox_display_name_137__v(a: &mut [Val]) -> R {
    InvalidMailbox_display_name_137(std::mem::take(&mut a[0]))
}
static InvalidMailbox_display_name_137__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "InvalidMailbox.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Domain_domain_139(mut self_: Val) -> R {
    return Ok(p::strs::join(
        "",
        &p::call_method(&p::super_attr(&__g(37)?, &self_, S::value)?, S::split, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Domain_domain_139__v(a: &mut [Val]) -> R {
    Domain_domain_139(std::mem::take(&mut a[0]))
}
static Domain_domain_139__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "Domain.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AddrSpec_local_part_140(mut self_: Val) -> R {
    return Ok(p::attr(&p::at(&self_, 0i64)?, S::local_part)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrSpec_local_part_140__v(a: &mut [Val]) -> R {
    AddrSpec_local_part_140(std::mem::take(&mut a[0]))
}
static AddrSpec_local_part_140__D: p::FnDef = p::FnDef {
    name: "local_part",
    qualname: "AddrSpec.local_part",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrSpec_domain_141(mut self_: Val) -> R {
    if p::lt(p::len(&self_)?, 3i64)? {
        return Ok(Val::None);
    }
    return Ok(p::attr(&p::at(&self_, (-1i64))?, S::domain)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrSpec_domain_141__v(a: &mut [Val]) -> R {
    AddrSpec_domain_141(std::mem::take(&mut a[0]))
}
static AddrSpec_domain_141__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "AddrSpec.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AddrSpec_value_142(mut self_: Val) -> R {
    if p::lt(p::len(&self_)?, 3i64)? {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::value)?);
    }
    return Ok(p::add(
        &p::add(
            &p::call_method(&p::attr(&p::at(&self_, 0i64)?, S::value)?, S::rstrip, Args::default())?,
            &p::attr(&p::at(&self_, 1i64)?, S::value)?,
        )?,
        &p::call_method(&p::attr(&p::at(&self_, 2i64)?, S::value)?, S::lstrip, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrSpec_value_142__v(a: &mut [Val]) -> R {
    AddrSpec_value_142(std::mem::take(&mut a[0]))
}
static AddrSpec_value_142__D: p::FnDef =
    p::FnDef { name: "value", qualname: "AddrSpec.value", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn AddrSpec_addr_spec_143(mut self_: Val) -> R {
    let mut nameset = Val::Unbound;
    let mut lp = Val::Unbound;
    nameset = p::construct(T::Set, Args::from([p::attr(&self_, S::local_part)?]))?;
    if p::gt(p::len(&nameset)?, p::len(&p::sub(&nameset, &__g(5)?)?)?)? {
        lp = quote_string(p::attr(&self_, S::local_part)?)?;
    } else {
        lp = p::attr(&self_, S::local_part)?;
    }
    if !p::attr(&self_, S::domain)?.is_none() {
        return Ok(p::add(&p::add(&lp, &__k(58))?, &p::attr(&self_, S::domain)?)?);
    }
    return Ok(lp.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrSpec_addr_spec_143__v(a: &mut [Val]) -> R {
    AddrSpec_addr_spec_143(std::mem::take(&mut a[0]))
}
static AddrSpec_addr_spec_143__D: p::FnDef = p::FnDef {
    name: "addr_spec",
    qualname: "AddrSpec.addr_spec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DisplayName_display_name_144(mut self_: Val) -> R {
    let mut res = Val::Unbound;
    res = p::call(&__g(15)?, Args::from([self_.clone()]))?;
    if p::eq(p::len(&res)?, 0i64)? {
        return Ok(p::attr(&res, S::value)?);
    }
    if p::eq_str(&p::attr(&p::at(&res, 0i64)?, S::token_type)?, "cfws")? {
        p::call_method(&res, S::pop, Args::from([Val::Int(0i64)]))?;
    } else {
        if (p::isinstance(&p::at(&res, 0i64)?, &__g(15)?)?
            && p::eq_str(&p::attr(&p::at(&p::at(&res, 0i64)?, 0i64)?, S::token_type)?, "cfws")?)
        {
            let t145_ = p::call(
                &__g(15)?,
                Args::from([p::slice(&p::at(&res, 0i64)?, &Val::Int(1i64), &Val::None, &Val::None)?]),
            )?;
            p::setitem(&res, &Val::Int(0i64), t145_)?;
        }
    }
    if p::eq_str(&p::attr(&p::at(&res, (-1i64))?, S::token_type)?, "cfws")? {
        p::call_method(&res, S::pop, Args::default())?;
    } else {
        if (p::isinstance(&p::at(&res, (-1i64))?, &__g(15)?)?
            && p::eq_str(&p::attr(&p::at(&p::at(&res, (-1i64))?, (-1i64))?, S::token_type)?, "cfws")?)
        {
            let t146_ = p::call(
                &__g(15)?,
                Args::from([p::slice(&p::at(&res, (-1i64))?, &Val::None, &Val::Int((-1i64)), &Val::None)?]),
            )?;
            p::setitem(&res, &Val::Int((-1i64)), t146_)?;
        }
    }
    return Ok(p::attr(&res, S::value)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DisplayName_display_name_144__v(a: &mut [Val]) -> R {
    DisplayName_display_name_144(std::mem::take(&mut a[0]))
}
static DisplayName_display_name_144__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "DisplayName.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DisplayName_value_147(mut self_: Val) -> R {
    let mut quote = Val::Unbound;
    let mut x = Val::Unbound;
    let mut pre = Val::Unbound;
    let mut post = Val::Unbound;
    quote = Val::Bool(false);
    if p::truthy(&p::attr(&self_, S::defects)?)? {
        quote = Val::Bool(true);
    } else {
        let mut it148_ = p::iter(&self_)?;
        'l150_: while let Some(t149_) = it148_.next()? {
            x = t149_;
            if p::eq_str(&p::attr(&x, S::token_type)?, "quoted-string")? {
                quote = Val::Bool(true);
            }
        }
    }
    if (p::ne(p::len(&self_)?, 0i64)? && p::truthy(&quote)?) {
        let t151_ = __k(21);
        pre = t151_.clone();
        post = t151_;
        if (p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "cfws")?
            || (p::isinstance(&p::at(&self_, 0i64)?, &__g(15)?)?
                && p::eq_str(&p::attr(&p::at(&p::at(&self_, 0i64)?, 0i64)?, S::token_type)?, "cfws")?))
        {
            pre = __k(30);
        }
        if (p::eq_str(&p::attr(&p::at(&self_, (-1i64))?, S::token_type)?, "cfws")?
            || (p::isinstance(&p::at(&self_, (-1i64))?, &__g(15)?)?
                && p::eq_str(&p::attr(&p::at(&p::at(&self_, (-1i64))?, (-1i64))?, S::token_type)?, "cfws")?))
        {
            post = __k(30);
        }
        return Ok(p::add(&p::add(&pre, &quote_string(p::attr(&self_, S::display_name)?)?)?, &post)?);
    } else {
        return Ok(p::super_attr(&__g(43)?, &self_, S::value)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DisplayName_value_147__v(a: &mut [Val]) -> R {
    DisplayName_value_147(std::mem::take(&mut a[0]))
}
static DisplayName_value_147__D: p::FnDef =
    p::FnDef { name: "value", qualname: "DisplayName.value", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn LocalPart_value_152(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&p::at(&self_, 0i64)?, S::token_type)?, "quoted-string")? {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::quoted_value)?);
    } else {
        return Ok(p::attr(&p::at(&self_, 0i64)?, S::value)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LocalPart_value_152__v(a: &mut [Val]) -> R {
    LocalPart_value_152(std::mem::take(&mut a[0]))
}
static LocalPart_value_152__D: p::FnDef =
    p::FnDef { name: "value", qualname: "LocalPart.value", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn LocalPart_local_part_153(mut self_: Val) -> R {
    let mut res = Val::Unbound;
    let mut last = Val::Unbound;
    let mut last_is_tl = Val::Unbound;
    let mut tok = Val::Unbound;
    let mut is_tl = Val::Unbound;
    res = Val::list(vec![__g(67)?]);
    last = __g(67)?;
    last_is_tl = Val::Bool(false);
    let mut it154_ = p::iter(&p::add(&p::at(&self_, 0i64)?, &Val::list(vec![__g(67)?]))?)?;
    'l156_: while let Some(t155_) = it154_.next()? {
        tok = t155_;
        if p::eq_str(&p::attr(&tok, S::token_type)?, "cfws")? {
            continue 'l156_;
        }
        if (p::truthy(&last_is_tl)?
            && p::eq_str(&p::attr(&tok, S::token_type)?, "dot")?
            && p::eq_str(&p::attr(&p::at(&last, (-1i64))?, S::token_type)?, "cfws")?)
        {
            let t157_ = p::call(&__g(15)?, Args::from([p::slice(&last, &Val::None, &Val::Int((-1i64)), &Val::None)?]))?;
            p::setitem(&res, &Val::Int((-1i64)), t157_)?;
        }
        is_tl = Val::Bool(p::isinstance(&tok, &__g(15)?)?);
        if (p::truthy(&is_tl)?
            && p::eq_str(&p::attr(&last, S::token_type)?, "dot")?
            && p::eq_str(&p::attr(&p::at(&tok, 0i64)?, S::token_type)?, "cfws")?)
        {
            p::call_method(
                &res,
                S::append,
                Args::from([p::call(
                    &__g(15)?,
                    Args::from([p::slice(&tok, &Val::Int(1i64), &Val::None, &Val::None)?]),
                )?]),
            )?;
        } else {
            p::call_method(&res, S::append, Args::from([tok.clone()]))?;
        }
        last = p::at(&res, (-1i64))?;
        last_is_tl = is_tl.clone();
    }
    res = p::call(&__g(15)?, Args::from([p::slice(&res, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?]))?;
    return Ok(p::attr(&res, S::value)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn LocalPart_local_part_153__v(a: &mut [Val]) -> R {
    LocalPart_local_part_153(std::mem::take(&mut a[0]))
}
static LocalPart_local_part_153__D: p::FnDef = p::FnDef {
    name: "local_part",
    qualname: "LocalPart.local_part",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DomainLiteral_domain_158(mut self_: Val) -> R {
    return Ok(p::strs::join(
        "",
        &p::call_method(&p::super_attr(&__g(45)?, &self_, S::value)?, S::split, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DomainLiteral_domain_158__v(a: &mut [Val]) -> R {
    DomainLiteral_domain_158(std::mem::take(&mut a[0]))
}
static DomainLiteral_domain_158__D: p::FnDef = p::FnDef {
    name: "domain",
    qualname: "DomainLiteral.domain",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DomainLiteral_ip_159(mut self_: Val) -> R {
    let mut x = Val::Unbound;
    let mut it160_ = p::iter(&self_)?;
    'l162_: while let Some(t161_) = it160_.next()? {
        x = t161_;
        if p::eq_str(&p::attr(&x, S::token_type)?, "ptext")? {
            return Ok(p::attr(&x, S::value)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DomainLiteral_ip_159__v(a: &mut [Val]) -> R {
    DomainLiteral_ip_159(std::mem::take(&mut a[0]))
}
static DomainLiteral_ip_159__D: p::FnDef =
    p::FnDef { name: "ip", qualname: "DomainLiteral.ip", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Parameter_section_number_163(mut self_: Val) -> R {
    return Ok((if p::truthy(&p::attr(&self_, S::sectioned)?)? {
        p::attr(&p::at(&self_, 1i64)?, S::number)?
    } else {
        Val::Int(0i64)
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Parameter_section_number_163__v(a: &mut [Val]) -> R {
    Parameter_section_number_163(std::mem::take(&mut a[0]))
}
static Parameter_section_number_163__D: p::FnDef = p::FnDef {
    name: "section_number",
    qualname: "Parameter.section_number",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Parameter_param_value_164(mut self_: Val) -> R {
    let mut token = Val::Unbound;
    let mut it165_ = p::iter(&self_)?;
    'l167_: while let Some(t166_) = it165_.next()? {
        token = t166_;
        if p::eq_str(&p::attr(&token, S::token_type)?, "value")? {
            return Ok(p::attr(&token, S::stripped_value)?);
        }
        if p::eq_str(&p::attr(&token, S::token_type)?, "quoted-string")? {
            let mut it168_ = p::iter(&token)?;
            'l170_: while let Some(t169_) = it168_.next()? {
                token = t169_;
                if p::eq_str(&p::attr(&token, S::token_type)?, "bare-quoted-string")? {
                    let mut it171_ = p::iter(&token)?;
                    'l173_: while let Some(t172_) = it171_.next()? {
                        token = t172_;
                        if p::eq_str(&p::attr(&token, S::token_type)?, "value")? {
                            return Ok(p::attr(&token, S::stripped_value)?);
                        }
                    }
                }
            }
        }
    }
    return Ok(__k(21));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Parameter_param_value_164__v(a: &mut [Val]) -> R {
    Parameter_param_value_164(std::mem::take(&mut a[0]))
}
static Parameter_param_value_164__D: p::FnDef = p::FnDef {
    name: "param_value",
    qualname: "Parameter.param_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Attribute_stripped_value_174(mut self_: Val) -> R {
    let mut token = Val::Unbound;
    let mut it175_ = p::iter(&self_)?;
    'l177_: while let Some(t176_) = it175_.next()? {
        token = t176_;
        if p::truthy(&p::call_method(&p::attr(&token, S::token_type)?, S::endswith, Args::from([__k(68)]))?)? {
            return Ok(p::attr(&token, S::value)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Attribute_stripped_value_174__v(a: &mut [Val]) -> R {
    Attribute_stripped_value_174(std::mem::take(&mut a[0]))
}
static Attribute_stripped_value_174__D: p::FnDef = p::FnDef {
    name: "stripped_value",
    qualname: "Attribute.stripped_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Value_stripped_value_178(mut self_: Val) -> R {
    let mut token = Val::Unbound;
    token = p::at(&self_, 0i64)?;
    if p::eq_str(&p::attr(&token, S::token_type)?, "cfws")? {
        token = p::at(&self_, 1i64)?;
    }
    if p::truthy(&p::call_method(&p::attr(&token, S::token_type)?, S::endswith, Args::from([__k(71)]))?)? {
        return Ok(p::attr(&token, S::stripped_value)?);
    }
    return Ok(p::attr(&self_, S::value)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Value_stripped_value_178__v(a: &mut [Val]) -> R {
    Value_stripped_value_178(std::mem::take(&mut a[0]))
}
static Value_stripped_value_178__D: p::FnDef = p::FnDef {
    name: "stripped_value",
    qualname: "Value.stripped_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MimeParameters_params_179(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut params = Val::Unbound;
        let mut token = Val::Unbound;
        let mut name = Val::Unbound;
        let mut parts = Val::Unbound;
        let mut first_param = Val::Unbound;
        let mut charset = Val::Unbound;
        let mut value_parts = Val::Unbound;
        let mut i = Val::Unbound;
        let mut section_number = Val::Unbound;
        let mut param = Val::Unbound;
        let mut value = Val::Unbound;
        params = Val::dict(Default::default());
        let mut it180_ = p::iter(&self_)?;
        'l182_: while let Some(t181_) = it180_.next()? {
            token = t181_;
            if !p::truthy(&p::call_method(&p::attr(&token, S::token_type)?, S::endswith, Args::from([__k(64)]))?)? {
                continue 'l182_;
            }
            if !p::eq_str(&p::attr(&p::at(&token, 0i64)?, S::token_type)?, "attribute")? {
                continue 'l182_;
            }
            name = p::call_method(&p::attr(&p::at(&token, 0i64)?, S::value)?, S::strip, Args::default())?;
            if !p::contains(&params, &name)? {
                let t183_ = Val::list(vec![]);
                p::setitem(&params, &name, t183_)?;
            }
            p::call_method(
                &p::getitem(&params, &name)?,
                S::append,
                Args::from([Val::tuple([p::attr(&token, S::section_number)?, token.clone()])]),
            )?;
        }
        let mut it184_ = p::iter(&p::call_method(&params, S::items, Args::default())?)?;
        'l186_: while let Some(t185_) = it184_.next()? {
            let [t187_, t188_] = p::unpack::<2>(&t185_)?;
            name = t187_;
            parts = t188_;
            parts = p::builtins::sorted(
                Args::from([parts.clone()])
                    .with(S::key, p::functools::operator::itemgetter(Args::from([Val::Int(0i64)]))?),
            )?;
            first_param = p::at(&p::at(&parts, 0i64)?, 1i64)?;
            charset = p::attr(&first_param, S::charset)?;
            if (!p::truthy(&p::attr(&first_param, S::extended)?)? && p::gt(p::len(&parts)?, 1i64)?) {
                if p::eq(&p::at(&p::at(&parts, 1i64)?, 0i64)?, 0i64)? {
                    p::call_method(
                        &p::attr(&p::at(&p::at(&parts, 1i64)?, 1i64)?, S::defects)?,
                        S::append,
                        Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(73)]))?]),
                    )?;
                    parts = p::slice(&parts, &Val::None, &Val::Int(1i64), &Val::None)?;
                }
            }
            value_parts = Val::list(vec![]);
            i = Val::Int(0i64);
            let mut it189_ = p::iter(&parts)?;
            'l191_: while let Some(t190_) = it189_.next()? {
                let [t192_, t193_] = p::unpack::<2>(&t190_)?;
                section_number = t192_;
                param = t193_;
                if p::ne(&section_number, &i)? {
                    if !p::truthy(&p::attr(&param, S::extended)?)? {
                        p::call_method(
                            &p::attr(&param, S::defects)?,
                            S::append,
                            Args::from([p::call(
                                &crate::email::errors::g__InvalidHeaderDefect()?,
                                Args::from([__k(74)]),
                            )?]),
                        )?;
                        continue 'l191_;
                    } else {
                        p::call_method(
                            &p::attr(&param, S::defects)?,
                            S::append,
                            Args::from([p::call(
                                &crate::email::errors::g__InvalidHeaderDefect()?,
                                Args::from([__k(75)]),
                            )?]),
                        )?;
                    }
                }
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                value = p::attr(&param, S::param_value)?;
                if p::truthy(&p::attr(&param, S::extended)?)? {
                    let r195_: R<()> = 'try194_: {
                        value = p::t!('try194_, crate::urllib::parse::unquote_to_bytes(value.clone()));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r195_ {
                        Ok(()) => {
                            let r198_: R<()> = 'try197_: {
                                value = p::t!('try197_, p::call_method(&value, S::decode, Args::from([charset.clone(), __k(76)])));
                                #[allow(unreachable_code)]
                                Ok(())
                            };
                            match r198_ {
                                Ok(()) => {}
                                Err(e199_) => {
                                    if (e199_.is(T::LookupError) || e199_.is(T::UnicodeEncodeError)) {
                                        value = p::call_method(&value, S::decode, Args::from([__k(65), __k(76)]))?;
                                    } else {
                                        return Err(e199_);
                                    }
                                }
                            }
                            if p::truthy(&crate::email::utils::_has_surrogates(value.clone())?)? {
                                p::call_method(
                                    &p::attr(&param, S::defects)?,
                                    S::append,
                                    Args::from([p::call(
                                        &crate::email::errors::g__UndecodableBytesDefect()?,
                                        Args::default(),
                                    )?]),
                                )?;
                            }
                        }
                        Err(e196_) => {
                            if e196_.is(T::UnicodeEncodeError) {
                                value = crate::urllib::parse::unquote(value.clone(), __k(77), __k(78))?;
                            } else {
                                return Err(e196_);
                            }
                        }
                    }
                }
                p::call_method(&value_parts, S::append, Args::from([value.clone()]))?;
            }
            value = p::strs::join("", &value_parts)?;
            y__.give(Val::tuple([name.clone(), value.clone()])).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn MimeParameters_params_179__v(a: &mut [Val]) -> R {
    MimeParameters_params_179(std::mem::take(&mut a[0]))
}
static MimeParameters_params_179__D: p::FnDef = p::FnDef {
    name: "params",
    qualname: "MimeParameters.params",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MimeParameters___str___200(mut self_: Val) -> R {
    let mut params = Val::Unbound;
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    params = Val::list(vec![]);
    let mut it201_ = p::iter(&p::attr(&self_, S::params)?)?;
    'l203_: while let Some(t202_) = it201_.next()? {
        let [t204_, t205_] = p::unpack::<2>(&t202_)?;
        name = t204_;
        value = t205_;
        if p::truthy(&value)? {
            p::call_method(
                &params,
                S::append,
                Args::from([p::call_method(
                    &__k(79),
                    S::format,
                    Args::from([name.clone(), quote_string(value.clone())?]),
                )?]),
            )?;
        } else {
            p::call_method(&params, S::append, Args::from([name.clone()]))?;
        }
    }
    params = p::strs::join("; ", &params)?;
    return Ok((if p::truthy(&params)? { p::add(&__k(30), &params)? } else { __k(21) }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MimeParameters___str___200__v(a: &mut [Val]) -> R {
    MimeParameters___str___200(std::mem::take(&mut a[0]))
}
static MimeParameters___str___200__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "MimeParameters.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ParameterizedHeaderValue_params_206(mut self_: Val) -> R {
    let mut token = Val::Unbound;
    let mut it207_ = p::builtins::reversed(&self_)?;
    'l209_: while let Some(t208_) = it207_.next()? {
        token = t208_;
        if p::eq_str(&p::attr(&token, S::token_type)?, "mime-parameters")? {
            return Ok(p::attr(&token, S::params)?);
        }
    }
    return Ok(Val::dict(Default::default()));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParameterizedHeaderValue_params_206__v(a: &mut [Val]) -> R {
    ParameterizedHeaderValue_params_206(std::mem::take(&mut a[0]))
}
static ParameterizedHeaderValue_params_206__D: p::FnDef = p::FnDef {
    name: "params",
    qualname: "ParameterizedHeaderValue.params",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MsgID_fold_210(mut self_: Val, mut policy: Val) -> R {
    return Ok(p::add(&Val::Str(p::str(&self_)?), &p::attr(&policy, S::linesep)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MsgID_fold_210__v(a: &mut [Val]) -> R {
    MsgID_fold_210(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MsgID_fold_210__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "MsgID.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::policy, p::Kind::Normal)],
};
pub fn Terminal___new___211(mut cls: Val, mut value: Val, mut token_type: Val) -> R {
    let mut self_ = Val::Unbound;
    self_ = p::super_call(&__g(62)?, &cls, S::__new__, Args::from([cls.clone(), value.clone()]))?;
    let t212_ = token_type.clone();
    p::set_attr(&self_, S::token_type, t212_)?;
    let t213_ = Val::list(vec![]);
    p::set_attr(&self_, S::defects, t213_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal___new___211__v(a: &mut [Val]) -> R {
    Terminal___new___211(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Terminal___new___211__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "Terminal.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::token_type, p::Kind::Normal)],
};
pub fn Terminal___repr___214(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(22),
        S::format,
        Args::from([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::super_call(&__g(62)?, &self_, S::__repr__, Args::default())?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal___repr___214__v(a: &mut [Val]) -> R {
    Terminal___repr___214(std::mem::take(&mut a[0]))
}
static Terminal___repr___214__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "Terminal.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Terminal_pprint_215(mut self_: Val) -> R {
    p::builtins::print(Args::from([p::add(
        &p::add(&p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, &__k(92))?,
        &p::attr(&self_, S::token_type)?,
    )?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal_pprint_215__v(a: &mut [Val]) -> R {
    Terminal_pprint_215(std::mem::take(&mut a[0]))
}
static Terminal_pprint_215__D: p::FnDef =
    p::FnDef { name: "pprint", qualname: "Terminal.pprint", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Terminal_all_defects_216(mut self_: Val) -> R {
    return Ok(Val::list(p::to_vec(&p::attr(&self_, S::defects)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal_all_defects_216__v(a: &mut [Val]) -> R {
    Terminal_all_defects_216(std::mem::take(&mut a[0]))
}
static Terminal_all_defects_216__D: p::FnDef = p::FnDef {
    name: "all_defects",
    qualname: "Terminal.all_defects",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Terminal__pp_217(mut self_: Val, mut indent: Val) -> R {
    return Ok(Val::list(vec![p::call_method(
        &__k(93),
        S::format,
        Args::from([
            indent.clone(),
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&self_, S::token_type)?,
            p::super_call(&__g(62)?, &self_, S::__repr__, Args::default())?,
            (if !p::truthy(&p::attr(&self_, S::defects)?)? {
                __k(21)
            } else {
                p::call_method(&__k(94), S::format, Args::from([p::attr(&self_, S::defects)?]))?
            }),
        ]),
    )?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal__pp_217__v(a: &mut [Val]) -> R {
    Terminal__pp_217(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Terminal__pp_217__D: p::FnDef = p::FnDef {
    name: "_pp",
    qualname: "Terminal._pp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::indent, p::Kind::Normal)],
};
pub fn Terminal_pop_trailing_ws_218(mut self_: Val) -> R {
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal_pop_trailing_ws_218__v(a: &mut [Val]) -> R {
    Terminal_pop_trailing_ws_218(std::mem::take(&mut a[0]))
}
static Terminal_pop_trailing_ws_218__D: p::FnDef = p::FnDef {
    name: "pop_trailing_ws",
    qualname: "Terminal.pop_trailing_ws",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Terminal_comments_219(mut self_: Val) -> R {
    return Ok(Val::list(vec![]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal_comments_219__v(a: &mut [Val]) -> R {
    Terminal_comments_219(std::mem::take(&mut a[0]))
}
static Terminal_comments_219__D: p::FnDef = p::FnDef {
    name: "comments",
    qualname: "Terminal.comments",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Terminal_contains_token_type_220(mut self_: Val, mut token_types: Val) -> R {
    return Ok(Val::Bool(p::contains(&token_types, &p::attr(&self_, S::token_type)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal_contains_token_type_220__v(a: &mut [Val]) -> R {
    Terminal_contains_token_type_220(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Terminal_contains_token_type_220__D: p::FnDef = p::FnDef {
    name: "contains_token_type",
    qualname: "Terminal.contains_token_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::token_types, p::Kind::Rest)],
};
pub fn Terminal___getnewargs___221(mut self_: Val) -> R {
    return Ok(Val::tuple([Val::Str(p::str(&self_)?), p::attr(&self_, S::token_type)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Terminal___getnewargs___221__v(a: &mut [Val]) -> R {
    Terminal___getnewargs___221(std::mem::take(&mut a[0]))
}
static Terminal___getnewargs___221__D: p::FnDef = p::FnDef {
    name: "__getnewargs__",
    qualname: "Terminal.__getnewargs__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn WhiteSpaceTerminal_value_222(mut self_: Val) -> R {
    return Ok(__k(30));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn WhiteSpaceTerminal_value_222__v(a: &mut [Val]) -> R {
    WhiteSpaceTerminal_value_222(std::mem::take(&mut a[0]))
}
static WhiteSpaceTerminal_value_222__D: p::FnDef = p::FnDef {
    name: "value",
    qualname: "WhiteSpaceTerminal.value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn WhiteSpaceTerminal_startswith_fws_223(mut self_: Val) -> R {
    return Ok({
        let t224_ = self_.clone();
        if p::truthy(&t224_)? { Val::Bool(p::contains(&__g(1)?, &p::at(&self_, 0i64)?)?) } else { t224_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn WhiteSpaceTerminal_startswith_fws_223__v(a: &mut [Val]) -> R {
    WhiteSpaceTerminal_startswith_fws_223(std::mem::take(&mut a[0]))
}
static WhiteSpaceTerminal_startswith_fws_223__D: p::FnDef = p::FnDef {
    name: "startswith_fws",
    qualname: "WhiteSpaceTerminal.startswith_fws",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ValueTerminal_value_225(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ValueTerminal_value_225__v(a: &mut [Val]) -> R {
    ValueTerminal_value_225(std::mem::take(&mut a[0]))
}
static ValueTerminal_value_225__D: p::FnDef =
    p::FnDef { name: "value", qualname: "ValueTerminal.value", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ValueTerminal_startswith_fws_226(mut self_: Val) -> R {
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ValueTerminal_startswith_fws_226__v(a: &mut [Val]) -> R {
    ValueTerminal_startswith_fws_226(std::mem::take(&mut a[0]))
}
static ValueTerminal_startswith_fws_226__D: p::FnDef = p::FnDef {
    name: "startswith_fws",
    qualname: "ValueTerminal.startswith_fws",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn EWWhiteSpaceTerminal_value_227(mut self_: Val) -> R {
    return Ok(__k(21));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EWWhiteSpaceTerminal_value_227__v(a: &mut [Val]) -> R {
    EWWhiteSpaceTerminal_value_227(std::mem::take(&mut a[0]))
}
static EWWhiteSpaceTerminal_value_227__D: p::FnDef = p::FnDef {
    name: "value",
    qualname: "EWWhiteSpaceTerminal.value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn EWWhiteSpaceTerminal___str___228(mut self_: Val) -> R {
    return Ok(__k(21));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EWWhiteSpaceTerminal___str___228__v(a: &mut [Val]) -> R {
    EWWhiteSpaceTerminal___str___228(std::mem::take(&mut a[0]))
}
static EWWhiteSpaceTerminal___str___228__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "EWWhiteSpaceTerminal.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _validate_xtext(mut xtext: Val) -> R {
    let mut non_printables = Val::Unbound;
    non_printables = p::call(&__g(72)?, Args::from([xtext.clone()]))?;
    if p::truthy(&non_printables)? {
        p::call_method(
            &p::attr(&xtext, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__NonPrintableDefect()?,
                Args::from([non_printables.clone()]),
            )?]),
        )?;
    }
    if p::truthy(&crate::email::utils::_has_surrogates(xtext.clone())?)? {
        p::call_method(
            &p::attr(&xtext, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__UndecodableBytesDefect()?, Args::from([__k(102)]))?]),
        )?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _validate_xtext__v(a: &mut [Val]) -> R {
    _validate_xtext(std::mem::take(&mut a[0]))
}
static _validate_xtext__D: p::FnDef = p::FnDef {
    name: "_validate_xtext",
    qualname: "_validate_xtext",
    module: __NAME,
    params: &[(S::xtext, p::Kind::Normal)],
};
pub fn _validate_xtext__f() -> Val {
    p::cached(&__G, 79, || p::Func::plain(&_validate_xtext__D, _validate_xtext__v, vec![]))
}
pub fn _get_ptext_to_endchars(mut value: Val, mut endchars: Val) -> R {
    let mut fragment = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut vchars = Val::Unbound;
    let mut escape = Val::Unbound;
    let mut had_qp = Val::Unbound;
    let mut pos = Val::Unbound;
    let t231_ = p::call(&__g(70)?, Args::from([value.clone(), Val::Int(1i64)]))?;
    let mut r234_ = p::unpack_rest(&t231_, 1, 0)?.into_iter();
    let t232_ = r234_.next().unwrap_or_default();
    let t233_ = r234_.next().unwrap_or_default();
    fragment = t232_;
    remainder = t233_;
    vchars = Val::list(vec![]);
    escape = Val::Bool(false);
    had_qp = Val::Bool(false);
    let mut it235_ = p::range_iter(&[Val::Int(p::len(&fragment)?)])?;
    'e238_: {
        'l237_: while let Some(t236_) = it235_.next()? {
            pos = t236_;
            if p::eq_str(&p::getitem(&fragment, &pos)?, "\\")? {
                if p::truthy(&escape)? {
                    escape = Val::Bool(false);
                    had_qp = Val::Bool(true);
                } else {
                    escape = Val::Bool(true);
                    continue 'l237_;
                }
            }
            if p::truthy(&escape)? {
                escape = Val::Bool(false);
            } else {
                if p::contains(&endchars, &p::getitem(&fragment, &pos)?)? {
                    break 'e238_;
                }
            }
            p::call_method(&vchars, S::append, Args::from([p::getitem(&fragment, &pos)?]))?;
        }
        pos = p::add(&(*p::bound(&pos, "pos")?), 1i64)?;
    }
    return Ok(Val::tuple([
        p::strs::join("", &vchars)?,
        p::strs::join("", &p::add(&Val::list(vec![p::slice(&fragment, &pos, &Val::None, &Val::None)?]), &remainder)?)?,
        had_qp.clone(),
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_ptext_to_endchars__v(a: &mut [Val]) -> R {
    _get_ptext_to_endchars(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _get_ptext_to_endchars__D: p::FnDef = p::FnDef {
    name: "_get_ptext_to_endchars",
    qualname: "_get_ptext_to_endchars",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal), (S::endchars, p::Kind::Normal)],
};
pub fn _get_ptext_to_endchars__f() -> Val {
    p::cached(&__G, 80, || p::Func::plain(&_get_ptext_to_endchars__D, _get_ptext_to_endchars__v, vec![]))
}
pub fn get_fws(mut value: Val) -> R {
    let mut newvalue = Val::Unbound;
    let mut fws = Val::Unbound;
    newvalue = p::call_method(&value, S::lstrip, Args::default())?;
    fws = p::call(
        &__g(63)?,
        Args::from([
            p::slice(&value, &Val::None, &p::sub(p::len(&value)?, p::len(&newvalue)?)?, &Val::None)?,
            __k(103),
        ]),
    )?;
    return Ok(Val::tuple([fws.clone(), newvalue.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_fws__v(a: &mut [Val]) -> R {
    get_fws(std::mem::take(&mut a[0]))
}
static get_fws__D: p::FnDef =
    p::FnDef { name: "get_fws", qualname: "get_fws", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_fws__f() -> Val {
    p::cached(&__G, 81, || p::Func::plain(&get_fws__D, get_fws__v, vec![]))
}
pub fn get_encoded_word(mut value: Val, mut terminal_type: Val) -> R {
    let mut ew = Val::Unbound;
    let mut tok = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut remstr = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut text = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut lang = Val::Unbound;
    let mut defects = Val::Unbound;
    let mut token = Val::Unbound;
    let mut chars = Val::Unbound;
    let mut vtext = Val::Unbound;
    ew = p::call(&__g(23)?, Args::default())?;
    if !p::truthy(&p::call_method(&value, S::startswith, Args::from([__k(104)]))?)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(105), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    let t239_ = p::call_method(
        &p::slice(&value, &Val::Int(2i64), &Val::None, &Val::None)?,
        S::split,
        Args::from([__k(106), Val::Int(1i64)]),
    )?;
    let mut r242_ = p::unpack_rest(&t239_, 1, 0)?.into_iter();
    let t240_ = r242_.next().unwrap_or_default();
    let t241_ = r242_.next().unwrap_or_default();
    tok = t240_;
    remainder = t241_;
    if p::eq(&tok, &p::slice(&value, &Val::Int(2i64), &Val::None, &Val::None)?)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(105), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    remstr = p::strs::join("", &remainder)?;
    if (p::gt(p::len(&remstr)?, 1i64)?
        && p::contains(&crate::string::g__hexdigits()?, &p::at(&remstr, 0i64)?)?
        && p::contains(&crate::string::g__hexdigits()?, &p::at(&remstr, 1i64)?)?
        && p::lt(&p::call_method(&tok, S::count, Args::from([__k(107)]))?, 2i64)?)
    {
        let t243_ = p::call_method(&remstr, S::split, Args::from([__k(106), Val::Int(1i64)]))?;
        let mut r246_ = p::unpack_rest(&t243_, 1, 0)?.into_iter();
        let t244_ = r246_.next().unwrap_or_default();
        let t245_ = r246_.next().unwrap_or_default();
        rest = t244_;
        remainder = t245_;
        tok = p::add(&p::add(&tok, &__k(106))?, &rest)?;
    }
    if p::gt(p::len(&p::call_method(&tok, S::split, Args::default())?)?, 1i64)? {
        p::call_method(
            &p::attr(&ew, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(108)]))?]),
        )?;
    }
    let t247_ = value.clone();
    p::set_attr(&ew, S::cte, t247_)?;
    value = p::strs::join("", &remainder)?;
    let r249_: R<()> = 'try248_: {
        let t251_ = p::t!('try248_, crate::email::_encoded_words::decode(p::t!('try248_, p::add(&p::t!('try248_, p::add(&__k(104), &tok)), &__k(106)))));
        let [t252_, t253_, t254_, t255_] = p::t!('try248_, p::unpack::<4>(&t251_));
        text = t252_;
        charset = t253_;
        lang = t254_;
        defects = t255_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r249_ {
        Ok(()) => {}
        Err(e250_) => {
            if (e250_.is(T::ValueError) || e250_.is(T::KeyError)) {
                {
                    let e = p::raised(p::call(
                        &__g(66)?,
                        Args::from([p::call_method(&__k(109), S::format, Args::from([p::attr(&ew, S::cte)?]))?]),
                    )?)
                    .during(&e250_);
                    return Err(e);
                }
            } else {
                return Err(e250_);
            }
        }
    }
    let t256_ = charset.clone();
    p::set_attr(&ew, S::charset, t256_)?;
    let t257_ = lang.clone();
    p::set_attr(&ew, S::lang, t257_)?;
    p::call_method(&p::attr(&ew, S::defects)?, S::extend, Args::from([defects.clone()]))?;
    'l258_: while p::truthy(&text)? {
        if p::contains(&__g(1)?, &p::at(&text, 0i64)?)? {
            let t259_ = get_fws(text.clone())?;
            let [t260_, t261_] = p::unpack::<2>(&t259_)?;
            token = t260_;
            text = t261_;
            p::call_method(&ew, S::append, Args::from([token.clone()]))?;
            continue 'l258_;
        }
        let t262_ = p::call(&__g(70)?, Args::from([text.clone(), Val::Int(1i64)]))?;
        let mut r265_ = p::unpack_rest(&t262_, 1, 0)?.into_iter();
        let t263_ = r265_.next().unwrap_or_default();
        let t264_ = r265_.next().unwrap_or_default();
        chars = t263_;
        remainder = t264_;
        vtext = p::call(&__g(64)?, Args::from([chars.clone(), terminal_type.clone()]))?;
        _validate_xtext(vtext.clone())?;
        p::call_method(&ew, S::append, Args::from([vtext.clone()]))?;
        text = p::strs::join("", &remainder)?;
    }
    if (p::truthy(&value)? && !p::contains(&__g(1)?, &p::at(&value, 0i64)?)?) {
        p::call_method(
            &p::attr(&ew, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(110)]))?]),
        )?;
    }
    return Ok(Val::tuple([ew.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_encoded_word__v(a: &mut [Val]) -> R {
    get_encoded_word(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static get_encoded_word__D: p::FnDef = p::FnDef {
    name: "get_encoded_word",
    qualname: "get_encoded_word",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal), (S::terminal_type, p::Kind::Normal)],
};
pub fn get_encoded_word__f() -> Val {
    p::cached(&__G, 82, || {
        p::Func::plain(&get_encoded_word__D, get_encoded_word__v, vec![Val::Unbound, Val::str("vtext")])
    })
}
pub fn get_unstructured(mut value: Val) -> R {
    let mut unstructured = Val::Unbound;
    let mut token = Val::Unbound;
    let mut valid_ew = Val::Unbound;
    let mut have_ws = Val::Unbound;
    let mut tok = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut vtext = Val::Unbound;
    unstructured = p::call(&__g(17)?, Args::default())?;
    'l266_: while p::truthy(&value)? {
        if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
            let t267_ = get_fws(value.clone())?;
            let [t268_, t269_] = p::unpack::<2>(&t267_)?;
            token = t268_;
            value = t269_;
            p::call_method(&unstructured, S::append, Args::from([token.clone()]))?;
            continue 'l266_;
        }
        valid_ew = Val::Bool(true);
        if p::truthy(&p::call_method(&value, S::startswith, Args::from([__k(104)]))?)? {
            let r271_: R<()> = 'try270_: {
                let t273_ = p::t!('try270_, get_encoded_word(value.clone(), __k(111)));
                let [t274_, t275_] = p::t!('try270_, p::unpack::<2>(&t273_));
                token = t274_;
                value = t275_;
                #[allow(unreachable_code)]
                Ok(())
            };
            match r271_ {
                Ok(()) => {
                    have_ws = Val::Bool(true);
                    if p::gt(p::len(&unstructured)?, 0i64)? {
                        if !p::eq_str(&p::attr(&p::at(&unstructured, (-1i64))?, S::token_type)?, "fws")? {
                            p::call_method(
                                &p::attr(&unstructured, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__InvalidHeaderDefect()?,
                                    Args::from([__k(112)]),
                                )?]),
                            )?;
                            have_ws = Val::Bool(false);
                        }
                    }
                    if (p::truthy(&have_ws)? && p::gt(p::len(&unstructured)?, 1i64)?) {
                        if p::eq_str(&p::attr(&p::at(&unstructured, (-2i64))?, S::token_type)?, "encoded-word")? {
                            let t276_ = p::call(&__g(65)?, Args::from([p::at(&unstructured, (-1i64))?, __k(103)]))?;
                            p::setitem(&unstructured, &Val::Int((-1i64)), t276_)?;
                        }
                    }
                    p::call_method(&unstructured, S::append, Args::from([token.clone()]))?;
                    continue 'l266_;
                }
                Err(e272_) => {
                    if e272_.matches(&__g(66)?)? {
                        valid_ew = Val::Bool(false);
                    } else if e272_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    } else {
                        return Err(e272_);
                    }
                }
            }
        }
        let t277_ = p::call(&__g(70)?, Args::from([value.clone(), Val::Int(1i64)]))?;
        let mut r280_ = p::unpack_rest(&t277_, 1, 0)?.into_iter();
        let t278_ = r280_.next().unwrap_or_default();
        let t279_ = r280_.next().unwrap_or_default();
        tok = t278_;
        remainder = t279_;
        if (p::truthy(&valid_ew)? && p::truthy(&p::call_method(&__g(14)?, S::search, Args::from([tok.clone()]))?)?) {
            let t281_ = p::call_method(&value, S::partition, Args::from([__k(104)]))?;
            let mut r284_ = p::unpack_rest(&t281_, 1, 0)?.into_iter();
            let t282_ = r284_.next().unwrap_or_default();
            let t283_ = r284_.next().unwrap_or_default();
            tok = t282_;
            remainder = t283_;
        }
        vtext = p::call(&__g(64)?, Args::from([tok.clone(), __k(111)]))?;
        _validate_xtext(vtext.clone())?;
        p::call_method(&unstructured, S::append, Args::from([vtext.clone()]))?;
        value = p::strs::join("", &remainder)?;
    }
    return Ok(unstructured.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_unstructured__v(a: &mut [Val]) -> R {
    get_unstructured(std::mem::take(&mut a[0]))
}
static get_unstructured__D: p::FnDef = p::FnDef {
    name: "get_unstructured",
    qualname: "get_unstructured",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_unstructured__f() -> Val {
    p::cached(&__G, 83, || p::Func::plain(&get_unstructured__D, get_unstructured__v, vec![]))
}
pub fn get_qp_ctext(mut value: Val) -> R {
    let mut ptext = Val::Unbound;
    let mut __ = Val::Unbound;
    let t285_ = _get_ptext_to_endchars(value.clone(), __k(113))?;
    let [t286_, t287_, t288_] = p::unpack::<3>(&t285_)?;
    ptext = t286_;
    value = t287_;
    __ = t288_;
    ptext = p::call(&__g(63)?, Args::from([ptext.clone(), __k(114)]))?;
    _validate_xtext(ptext.clone())?;
    return Ok(Val::tuple([ptext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_qp_ctext__v(a: &mut [Val]) -> R {
    get_qp_ctext(std::mem::take(&mut a[0]))
}
static get_qp_ctext__D: p::FnDef =
    p::FnDef { name: "get_qp_ctext", qualname: "get_qp_ctext", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_qp_ctext__f() -> Val {
    p::cached(&__G, 84, || p::Func::plain(&get_qp_ctext__D, get_qp_ctext__v, vec![]))
}
pub fn get_qcontent(mut value: Val) -> R {
    let mut ptext = Val::Unbound;
    let mut __ = Val::Unbound;
    let t289_ = _get_ptext_to_endchars(value.clone(), __k(12))?;
    let [t290_, t291_, t292_] = p::unpack::<3>(&t289_)?;
    ptext = t290_;
    value = t291_;
    __ = t292_;
    ptext = p::call(&__g(64)?, Args::from([ptext.clone(), __k(114)]))?;
    _validate_xtext(ptext.clone())?;
    return Ok(Val::tuple([ptext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_qcontent__v(a: &mut [Val]) -> R {
    get_qcontent(std::mem::take(&mut a[0]))
}
static get_qcontent__D: p::FnDef =
    p::FnDef { name: "get_qcontent", qualname: "get_qcontent", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_qcontent__f() -> Val {
    p::cached(&__G, 85, || p::Func::plain(&get_qcontent__D, get_qcontent__v, vec![]))
}
pub fn get_atext(mut value: Val) -> R {
    let mut m = Val::Unbound;
    let mut atext = Val::Unbound;
    m = p::call(&__g(71)?, Args::from([value.clone()]))?;
    if !p::truthy(&m)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(115), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    atext = p::call_method(&m, S::group, Args::default())?;
    value = p::slice(&value, &Val::Int(p::len(&atext)?), &Val::None, &Val::None)?;
    atext = p::call(&__g(64)?, Args::from([atext.clone(), __k(116)]))?;
    _validate_xtext(atext.clone())?;
    return Ok(Val::tuple([atext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_atext__v(a: &mut [Val]) -> R {
    get_atext(std::mem::take(&mut a[0]))
}
static get_atext__D: p::FnDef =
    p::FnDef { name: "get_atext", qualname: "get_atext", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_atext__f() -> Val {
    p::cached(&__G, 86, || p::Func::plain(&get_atext__D, get_atext__v, vec![]))
}
pub fn get_bare_quoted_string(mut value: Val) -> R {
    let mut bare_quoted_string = Val::Unbound;
    let mut token = Val::Unbound;
    let mut valid_ew = Val::Unbound;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "\"")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(117), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    bare_quoted_string = p::call(&__g(25)?, Args::default())?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, "\"")?) {
        let t293_ = get_qcontent(value.clone())?;
        let [t294_, t295_] = p::unpack::<2>(&t293_)?;
        token = t294_;
        value = t295_;
        p::call_method(&bare_quoted_string, S::append, Args::from([token.clone()]))?;
    }
    'l296_: while (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, "\"")?) {
        if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
            let t297_ = get_fws(value.clone())?;
            let [t298_, t299_] = p::unpack::<2>(&t297_)?;
            token = t298_;
            value = t299_;
        } else {
            if p::eq_str(&p::slice(&value, &Val::None, &Val::Int(2i64), &Val::None)?, "=?")? {
                valid_ew = Val::Bool(false);
                let r301_: R<()> = 'try300_: {
                    let t303_ = p::t!('try300_, get_encoded_word(value.clone(), __k(118)));
                    let [t304_, t305_] = p::t!('try300_, p::unpack::<2>(&t303_));
                    token = t304_;
                    value = t305_;
                    p::t!('try300_, p::call_method(&p::t!('try300_, p::attr(&bare_quoted_string, S::defects)), S::append, Args::from([p::t!('try300_, p::call(&p::t!('try300_, crate::email::errors::g__InvalidHeaderDefect()), Args::from([__k(119)])))])));
                    valid_ew = Val::Bool(true);
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r301_ {
                    Ok(()) => {}
                    Err(e302_) => {
                        if e302_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            let t306_ = get_qcontent(value.clone())?;
                            let [t307_, t308_] = p::unpack::<2>(&t306_)?;
                            token = t307_;
                            value = t308_;
                        } else {
                            return Err(e302_);
                        }
                    }
                }
                if (p::truthy(&valid_ew)? && p::gt(p::len(&bare_quoted_string)?, 1i64)?) {
                    if (p::eq_str(&p::attr(&p::at(&bare_quoted_string, (-1i64))?, S::token_type)?, "fws")?
                        && p::eq_str(&p::attr(&p::at(&bare_quoted_string, (-2i64))?, S::token_type)?, "encoded-word")?)
                    {
                        let t309_ = p::call(&__g(65)?, Args::from([p::at(&bare_quoted_string, (-1i64))?, __k(103)]))?;
                        p::setitem(&bare_quoted_string, &Val::Int((-1i64)), t309_)?;
                    }
                }
            } else {
                let t310_ = get_qcontent(value.clone())?;
                let [t311_, t312_] = p::unpack::<2>(&t310_)?;
                token = t311_;
                value = t312_;
            }
        }
        p::call_method(&bare_quoted_string, S::append, Args::from([token.clone()]))?;
    }
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&bare_quoted_string, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(120)]))?]),
        )?;
        return Ok(Val::tuple([bare_quoted_string.clone(), value.clone()]));
    }
    return Ok(Val::tuple([bare_quoted_string.clone(), p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_bare_quoted_string__v(a: &mut [Val]) -> R {
    get_bare_quoted_string(std::mem::take(&mut a[0]))
}
static get_bare_quoted_string__D: p::FnDef = p::FnDef {
    name: "get_bare_quoted_string",
    qualname: "get_bare_quoted_string",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_bare_quoted_string__f() -> Val {
    p::cached(&__G, 87, || p::Func::plain(&get_bare_quoted_string__D, get_bare_quoted_string__v, vec![]))
}
pub fn get_comment(mut value: Val) -> R {
    let mut comment = Val::Unbound;
    let mut token = Val::Unbound;
    if (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, "(")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(121), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    comment = p::call(&__g(26)?, Args::default())?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    'l313_: while (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ")")?) {
        if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
            let t314_ = get_fws(value.clone())?;
            let [t315_, t316_] = p::unpack::<2>(&t314_)?;
            token = t315_;
            value = t316_;
        } else {
            if p::eq_str(&p::at(&value, 0i64)?, "(")? {
                let t317_ = get_comment(value.clone())?;
                let [t318_, t319_] = p::unpack::<2>(&t317_)?;
                token = t318_;
                value = t319_;
            } else {
                let t320_ = get_qp_ctext(value.clone())?;
                let [t321_, t322_] = p::unpack::<2>(&t320_)?;
                token = t321_;
                value = t322_;
            }
        }
        p::call_method(&comment, S::append, Args::from([token.clone()]))?;
    }
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&comment, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(122)]))?]),
        )?;
        return Ok(Val::tuple([comment.clone(), value.clone()]));
    }
    return Ok(Val::tuple([comment.clone(), p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_comment__v(a: &mut [Val]) -> R {
    get_comment(std::mem::take(&mut a[0]))
}
static get_comment__D: p::FnDef =
    p::FnDef { name: "get_comment", qualname: "get_comment", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_comment__f() -> Val {
    p::cached(&__G, 88, || p::Func::plain(&get_comment__D, get_comment__v, vec![]))
}
pub fn get_cfws(mut value: Val) -> R {
    let mut cfws = Val::Unbound;
    let mut token = Val::Unbound;
    cfws = p::call(&__g(20)?, Args::default())?;
    'l323_: while (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
            let t324_ = get_fws(value.clone())?;
            let [t325_, t326_] = p::unpack::<2>(&t324_)?;
            token = t325_;
            value = t326_;
        } else {
            let t327_ = get_comment(value.clone())?;
            let [t328_, t329_] = p::unpack::<2>(&t327_)?;
            token = t328_;
            value = t329_;
        }
        p::call_method(&cfws, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([cfws.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_cfws__v(a: &mut [Val]) -> R {
    get_cfws(std::mem::take(&mut a[0]))
}
static get_cfws__D: p::FnDef =
    p::FnDef { name: "get_cfws", qualname: "get_cfws", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_cfws__f() -> Val {
    p::cached(&__G, 89, || p::Func::plain(&get_cfws__D, get_cfws__v, vec![]))
}
pub fn get_quoted_string(mut value: Val) -> R {
    let mut quoted_string = Val::Unbound;
    let mut token = Val::Unbound;
    quoted_string = p::call(&__g(24)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t330_ = get_cfws(value.clone())?;
        let [t331_, t332_] = p::unpack::<2>(&t330_)?;
        token = t331_;
        value = t332_;
        p::call_method(&quoted_string, S::append, Args::from([token.clone()]))?;
    }
    let t333_ = get_bare_quoted_string(value.clone())?;
    let [t334_, t335_] = p::unpack::<2>(&t333_)?;
    token = t334_;
    value = t335_;
    p::call_method(&quoted_string, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t336_ = get_cfws(value.clone())?;
        let [t337_, t338_] = p::unpack::<2>(&t336_)?;
        token = t337_;
        value = t338_;
        p::call_method(&quoted_string, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([quoted_string.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_quoted_string__v(a: &mut [Val]) -> R {
    get_quoted_string(std::mem::take(&mut a[0]))
}
static get_quoted_string__D: p::FnDef = p::FnDef {
    name: "get_quoted_string",
    qualname: "get_quoted_string",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_quoted_string__f() -> Val {
    p::cached(&__G, 90, || p::Func::plain(&get_quoted_string__D, get_quoted_string__v, vec![]))
}
pub fn get_atom(mut value: Val) -> R {
    let mut atom = Val::Unbound;
    let mut token = Val::Unbound;
    atom = p::call(&__g(21)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t339_ = get_cfws(value.clone())?;
        let [t340_, t341_] = p::unpack::<2>(&t339_)?;
        token = t340_;
        value = t341_;
        p::call_method(&atom, S::append, Args::from([token.clone()]))?;
    }
    if (p::truthy(&value)? && p::contains(&__g(4)?, &p::at(&value, 0i64)?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(123), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::truthy(&p::call_method(&value, S::startswith, Args::from([__k(104)]))?)? {
        let r343_: R<()> = 'try342_: {
            let t345_ = p::t!('try342_, get_encoded_word(value.clone(), __k(118)));
            let [t346_, t347_] = p::t!('try342_, p::unpack::<2>(&t345_));
            token = t346_;
            value = t347_;
            #[allow(unreachable_code)]
            Ok(())
        };
        match r343_ {
            Ok(()) => {}
            Err(e344_) => {
                if e344_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    let t348_ = get_atext(value.clone())?;
                    let [t349_, t350_] = p::unpack::<2>(&t348_)?;
                    token = t349_;
                    value = t350_;
                } else {
                    return Err(e344_);
                }
            }
        }
    } else {
        let t351_ = get_atext(value.clone())?;
        let [t352_, t353_] = p::unpack::<2>(&t351_)?;
        token = t352_;
        value = t353_;
    }
    p::call_method(&atom, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t354_ = get_cfws(value.clone())?;
        let [t355_, t356_] = p::unpack::<2>(&t354_)?;
        token = t355_;
        value = t356_;
        p::call_method(&atom, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([atom.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_atom__v(a: &mut [Val]) -> R {
    get_atom(std::mem::take(&mut a[0]))
}
static get_atom__D: p::FnDef =
    p::FnDef { name: "get_atom", qualname: "get_atom", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_atom__f() -> Val {
    p::cached(&__G, 91, || p::Func::plain(&get_atom__D, get_atom__v, vec![]))
}
pub fn get_dot_atom_text(mut value: Val) -> R {
    let mut dot_atom_text = Val::Unbound;
    let mut token = Val::Unbound;
    dot_atom_text = p::call(&__g(39)?, Args::default())?;
    if (!p::truthy(&value)? || p::contains(&__g(4)?, &p::at(&value, 0i64)?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(124), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    'l357_: while (p::truthy(&value)? && !p::contains(&__g(4)?, &p::at(&value, 0i64)?)?) {
        let t358_ = get_atext(value.clone())?;
        let [t359_, t360_] = p::unpack::<2>(&t358_)?;
        token = t359_;
        value = t360_;
        p::call_method(&dot_atom_text, S::append, Args::from([token.clone()]))?;
        if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ".")?) {
            p::call_method(&dot_atom_text, S::append, Args::from([__g(67)?]))?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        }
    }
    if p::same(&p::at(&dot_atom_text, (-1i64))?, &__g(67)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(125), S::format, Args::from([p::add(&__k(3), &value)?]))?]),
            )?);
            return Err(e);
        }
    }
    return Ok(Val::tuple([dot_atom_text.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_dot_atom_text__v(a: &mut [Val]) -> R {
    get_dot_atom_text(std::mem::take(&mut a[0]))
}
static get_dot_atom_text__D: p::FnDef = p::FnDef {
    name: "get_dot_atom_text",
    qualname: "get_dot_atom_text",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_dot_atom_text__f() -> Val {
    p::cached(&__G, 92, || p::Func::plain(&get_dot_atom_text__D, get_dot_atom_text__v, vec![]))
}
pub fn get_dot_atom(mut value: Val) -> R {
    let mut dot_atom = Val::Unbound;
    let mut token = Val::Unbound;
    dot_atom = p::call(&__g(38)?, Args::default())?;
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t361_ = get_cfws(value.clone())?;
        let [t362_, t363_] = p::unpack::<2>(&t361_)?;
        token = t362_;
        value = t363_;
        p::call_method(&dot_atom, S::append, Args::from([token.clone()]))?;
    }
    if p::truthy(&p::call_method(&value, S::startswith, Args::from([__k(104)]))?)? {
        let r365_: R<()> = 'try364_: {
            let t367_ = p::t!('try364_, get_encoded_word(value.clone(), __k(118)));
            let [t368_, t369_] = p::t!('try364_, p::unpack::<2>(&t367_));
            token = t368_;
            value = t369_;
            #[allow(unreachable_code)]
            Ok(())
        };
        match r365_ {
            Ok(()) => {}
            Err(e366_) => {
                if e366_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    let t370_ = get_dot_atom_text(value.clone())?;
                    let [t371_, t372_] = p::unpack::<2>(&t370_)?;
                    token = t371_;
                    value = t372_;
                } else {
                    return Err(e366_);
                }
            }
        }
    } else {
        let t373_ = get_dot_atom_text(value.clone())?;
        let [t374_, t375_] = p::unpack::<2>(&t373_)?;
        token = t374_;
        value = t375_;
    }
    p::call_method(&dot_atom, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t376_ = get_cfws(value.clone())?;
        let [t377_, t378_] = p::unpack::<2>(&t376_)?;
        token = t377_;
        value = t378_;
        p::call_method(&dot_atom, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([dot_atom.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_dot_atom__v(a: &mut [Val]) -> R {
    get_dot_atom(std::mem::take(&mut a[0]))
}
static get_dot_atom__D: p::FnDef =
    p::FnDef { name: "get_dot_atom", qualname: "get_dot_atom", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_dot_atom__f() -> Val {
    p::cached(&__G, 93, || p::Func::plain(&get_dot_atom__D, get_dot_atom__v, vec![]))
}
pub fn get_word(mut value: Val) -> R {
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t379_ = get_cfws(value.clone())?;
        let [t380_, t381_] = p::unpack::<2>(&t379_)?;
        leader = t380_;
        value = t381_;
    } else {
        leader = Val::None;
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(126)]))?);
            return Err(e);
        }
    }
    if p::eq_str(&p::at(&value, 0i64)?, "\"")? {
        let t382_ = get_quoted_string(value.clone())?;
        let [t383_, t384_] = p::unpack::<2>(&t382_)?;
        token = t383_;
        value = t384_;
    } else {
        if p::contains(&__g(3)?, &p::at(&value, 0i64)?)? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(127), S::format, Args::from([value.clone()]))?]),
                )?);
                return Err(e);
            }
        } else {
            let t385_ = get_atom(value.clone())?;
            let [t386_, t387_] = p::unpack::<2>(&t385_)?;
            token = t386_;
            value = t387_;
        }
    }
    if !leader.is_none() {
        let t388_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t388_)?;
    }
    return Ok(Val::tuple([token.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_word__v(a: &mut [Val]) -> R {
    get_word(std::mem::take(&mut a[0]))
}
static get_word__D: p::FnDef =
    p::FnDef { name: "get_word", qualname: "get_word", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_word__f() -> Val {
    p::cached(&__G, 94, || p::Func::plain(&get_word__D, get_word__v, vec![]))
}
pub fn get_phrase(mut value: Val) -> R {
    let mut phrase = Val::Unbound;
    let mut token = Val::Unbound;
    phrase = p::call(&__g(18)?, Args::default())?;
    let r390_: R<()> = 'try389_: {
        let t392_ = p::t!('try389_, get_word(value.clone()));
        let [t393_, t394_] = p::t!('try389_, p::unpack::<2>(&t392_));
        token = t393_;
        value = t394_;
        p::t!('try389_, p::call_method(&phrase, S::append, Args::from([token.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r390_ {
        Ok(()) => {}
        Err(e391_) => {
            if e391_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                p::call_method(
                    &p::attr(&phrase, S::defects)?,
                    S::append,
                    Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(128)]))?]),
                )?;
            } else {
                return Err(e391_);
            }
        }
    }
    'l395_: while (p::truthy(&value)? && !p::contains(&__g(6)?, &p::at(&value, 0i64)?)?) {
        if p::eq_str(&p::at(&value, 0i64)?, ".")? {
            p::call_method(&phrase, S::append, Args::from([__g(67)?]))?;
            p::call_method(
                &p::attr(&phrase, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__ObsoleteHeaderDefect()?, Args::from([__k(129)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        } else {
            let r397_: R<()> = 'try396_: {
                let t399_ = p::t!('try396_, get_word(value.clone()));
                let [t400_, t401_] = p::t!('try396_, p::unpack::<2>(&t399_));
                token = t400_;
                value = t401_;
                #[allow(unreachable_code)]
                Ok(())
            };
            match r397_ {
                Ok(()) => {}
                Err(e398_) => {
                    if e398_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                        if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
                            let t402_ = get_cfws(value.clone())?;
                            let [t403_, t404_] = p::unpack::<2>(&t402_)?;
                            token = t403_;
                            value = t404_;
                            p::call_method(
                                &p::attr(&phrase, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__ObsoleteHeaderDefect()?,
                                    Args::from([__k(130)]),
                                )?]),
                            )?;
                        } else {
                            return Err(e398_.clone());
                        }
                    } else {
                        return Err(e398_);
                    }
                }
            }
            p::call_method(&phrase, S::append, Args::from([token.clone()]))?;
        }
    }
    return Ok(Val::tuple([phrase.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_phrase__v(a: &mut [Val]) -> R {
    get_phrase(std::mem::take(&mut a[0]))
}
static get_phrase__D: p::FnDef =
    p::FnDef { name: "get_phrase", qualname: "get_phrase", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_phrase__f() -> Val {
    p::cached(&__G, 95, || p::Func::plain(&get_phrase__D, get_phrase__v, vec![]))
}
pub fn get_local_part(mut value: Val) -> R {
    let mut local_part = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    let mut obs_local_part = Val::Unbound;
    local_part = p::call(&__g(44)?, Args::default())?;
    leader = Val::None;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t405_ = get_cfws(value.clone())?;
        let [t406_, t407_] = p::unpack::<2>(&t405_)?;
        leader = t406_;
        value = t407_;
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(131), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    let r409_: R<()> = 'try408_: {
        let t411_ = p::t!('try408_, get_dot_atom(value.clone()));
        let [t412_, t413_] = p::t!('try408_, p::unpack::<2>(&t411_));
        token = t412_;
        value = t413_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r409_ {
        Ok(()) => {}
        Err(e410_) => {
            if e410_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r415_: R<()> = 'try414_: {
                    let t417_ = p::t!('try414_, get_word(value.clone()));
                    let [t418_, t419_] = p::t!('try414_, p::unpack::<2>(&t417_));
                    token = t418_;
                    value = t419_;
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r415_ {
                    Ok(()) => {}
                    Err(e416_) => {
                        if e416_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            if (!p::eq_str(&p::at(&value, 0i64)?, "\\")?
                                && p::contains(&__g(6)?, &p::at(&value, 0i64)?)?)
                            {
                                return Err(e416_.clone());
                            }
                            token = p::call(&__g(15)?, Args::default())?;
                        } else {
                            return Err(e416_);
                        }
                    }
                }
            } else {
                return Err(e410_);
            }
        }
    }
    if !leader.is_none() {
        let t420_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t420_)?;
    }
    p::call_method(&local_part, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)?
        && (p::eq_str(&p::at(&value, 0i64)?, "\\")? || !p::contains(&__g(6)?, &p::at(&value, 0i64)?)?))
    {
        let t421_ = get_obs_local_part(p::add(&Val::Str(p::str(&local_part)?), &value)?)?;
        let [t422_, t423_] = p::unpack::<2>(&t421_)?;
        obs_local_part = t422_;
        value = t423_;
        if p::eq_str(&p::attr(&obs_local_part, S::token_type)?, "invalid-obs-local-part")? {
            p::call_method(
                &p::attr(&local_part, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(132)]))?]),
            )?;
        } else {
            p::call_method(
                &p::attr(&local_part, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__ObsoleteHeaderDefect()?, Args::from([__k(133)]))?]),
            )?;
        }
        let t424_ = obs_local_part.clone();
        p::setitem(&local_part, &Val::Int(0i64), t424_)?;
    }
    let r426_: R<()> = 'try425_: {
        p::t!('try425_, p::call_method(&p::t!('try425_, p::attr(&local_part, S::value)), S::encode, Args::from([__k(134)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r426_ {
        Ok(()) => {}
        Err(e427_) => {
            if e427_.is(T::UnicodeEncodeError) {
                p::call_method(
                    &p::attr(&local_part, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__NonASCIILocalPartDefect()?,
                        Args::from([__k(135)]),
                    )?]),
                )?;
            } else {
                return Err(e427_);
            }
        }
    }
    return Ok(Val::tuple([local_part.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_local_part__v(a: &mut [Val]) -> R {
    get_local_part(std::mem::take(&mut a[0]))
}
static get_local_part__D: p::FnDef = p::FnDef {
    name: "get_local_part",
    qualname: "get_local_part",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_local_part__f() -> Val {
    p::cached(&__G, 96, || p::Func::plain(&get_local_part__D, get_local_part__v, vec![]))
}
pub fn get_obs_local_part(mut value: Val) -> R {
    let mut obs_local_part = Val::Unbound;
    let mut last_non_ws_was_dot = Val::Unbound;
    let mut token = Val::Unbound;
    obs_local_part = p::call(&__g(42)?, Args::default())?;
    last_non_ws_was_dot = Val::Bool(false);
    'l428_: while (p::truthy(&value)?
        && (p::eq_str(&p::at(&value, 0i64)?, "\\")? || !p::contains(&__g(6)?, &p::at(&value, 0i64)?)?))
    {
        if p::eq_str(&p::at(&value, 0i64)?, ".")? {
            if p::truthy(&last_non_ws_was_dot)? {
                p::call_method(
                    &p::attr(&obs_local_part, S::defects)?,
                    S::append,
                    Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(136)]))?]),
                )?;
            }
            p::call_method(&obs_local_part, S::append, Args::from([__g(67)?]))?;
            last_non_ws_was_dot = Val::Bool(true);
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
            continue 'l428_;
        } else {
            if p::eq_str(&p::at(&value, 0i64)?, "\\")? {
                p::call_method(
                    &obs_local_part,
                    S::append,
                    Args::from([p::call(&__g(64)?, Args::from([p::at(&value, 0i64)?, __k(137)]))?]),
                )?;
                value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
                p::call_method(
                    &p::attr(&obs_local_part, S::defects)?,
                    S::append,
                    Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(138)]))?]),
                )?;
                last_non_ws_was_dot = Val::Bool(false);
                continue 'l428_;
            }
        }
        if (p::truthy(&obs_local_part)?
            && !p::eq_str(&p::attr(&p::at(&obs_local_part, (-1i64))?, S::token_type)?, "dot")?)
        {
            p::call_method(
                &p::attr(&obs_local_part, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(139)]))?]),
            )?;
        }
        let r430_: R<()> = 'try429_: {
            let t432_ = p::t!('try429_, get_word(value.clone()));
            let [t433_, t434_] = p::t!('try429_, p::unpack::<2>(&t432_));
            token = t433_;
            value = t434_;
            last_non_ws_was_dot = Val::Bool(false);
            #[allow(unreachable_code)]
            Ok(())
        };
        match r430_ {
            Ok(()) => {}
            Err(e431_) => {
                if e431_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    if !p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
                        return Err(e431_.clone());
                    }
                    let t435_ = get_cfws(value.clone())?;
                    let [t436_, t437_] = p::unpack::<2>(&t435_)?;
                    token = t436_;
                    value = t437_;
                } else {
                    return Err(e431_);
                }
            }
        }
        p::call_method(&obs_local_part, S::append, Args::from([token.clone()]))?;
    }
    if !p::truthy(&obs_local_part)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(140), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if (p::eq_str(&p::attr(&p::at(&obs_local_part, 0i64)?, S::token_type)?, "dot")?
        || (p::eq_str(&p::attr(&p::at(&obs_local_part, 0i64)?, S::token_type)?, "cfws")?
            && p::gt(p::len(&obs_local_part)?, 1i64)?
            && p::eq_str(&p::attr(&p::at(&obs_local_part, 1i64)?, S::token_type)?, "dot")?))
    {
        p::call_method(
            &p::attr(&obs_local_part, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(141)]))?]),
        )?;
    }
    if (p::eq_str(&p::attr(&p::at(&obs_local_part, (-1i64))?, S::token_type)?, "dot")?
        || (p::eq_str(&p::attr(&p::at(&obs_local_part, (-1i64))?, S::token_type)?, "cfws")?
            && p::gt(p::len(&obs_local_part)?, 1i64)?
            && p::eq_str(&p::attr(&p::at(&obs_local_part, (-2i64))?, S::token_type)?, "dot")?))
    {
        p::call_method(
            &p::attr(&obs_local_part, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(142)]))?]),
        )?;
    }
    if p::truthy(&p::attr(&obs_local_part, S::defects)?)? {
        let t438_ = __k(143);
        p::set_attr(&obs_local_part, S::token_type, t438_)?;
    }
    return Ok(Val::tuple([obs_local_part.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_obs_local_part__v(a: &mut [Val]) -> R {
    get_obs_local_part(std::mem::take(&mut a[0]))
}
static get_obs_local_part__D: p::FnDef = p::FnDef {
    name: "get_obs_local_part",
    qualname: "get_obs_local_part",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_obs_local_part__f() -> Val {
    p::cached(&__G, 97, || p::Func::plain(&get_obs_local_part__D, get_obs_local_part__v, vec![]))
}
pub fn get_dtext(mut value: Val) -> R {
    let mut ptext = Val::Unbound;
    let mut had_qp = Val::Unbound;
    let t439_ = _get_ptext_to_endchars(value.clone(), __k(144))?;
    let [t440_, t441_, t442_] = p::unpack::<3>(&t439_)?;
    ptext = t440_;
    value = t441_;
    had_qp = t442_;
    ptext = p::call(&__g(64)?, Args::from([ptext.clone(), __k(114)]))?;
    if p::truthy(&had_qp)? {
        p::call_method(
            &p::attr(&ptext, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__ObsoleteHeaderDefect()?, Args::from([__k(145)]))?]),
        )?;
    }
    _validate_xtext(ptext.clone())?;
    return Ok(Val::tuple([ptext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_dtext__v(a: &mut [Val]) -> R {
    get_dtext(std::mem::take(&mut a[0]))
}
static get_dtext__D: p::FnDef =
    p::FnDef { name: "get_dtext", qualname: "get_dtext", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_dtext__f() -> Val {
    p::cached(&__G, 98, || p::Func::plain(&get_dtext__D, get_dtext__v, vec![]))
}
pub fn _check_for_early_dl_end(mut value: Val, mut domain_literal: Val) -> R {
    if p::truthy(&value)? {
        return Ok(Val::Bool(false));
    }
    p::call_method(
        &domain_literal,
        S::append,
        Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(146)]))?]),
    )?;
    p::call_method(&domain_literal, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(147), __k(148)]))?]))?;
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_for_early_dl_end__v(a: &mut [Val]) -> R {
    _check_for_early_dl_end(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _check_for_early_dl_end__D: p::FnDef = p::FnDef {
    name: "_check_for_early_dl_end",
    qualname: "_check_for_early_dl_end",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal), (S::domain_literal, p::Kind::Normal)],
};
pub fn _check_for_early_dl_end__f() -> Val {
    p::cached(&__G, 99, || p::Func::plain(&_check_for_early_dl_end__D, _check_for_early_dl_end__v, vec![]))
}
pub fn get_domain_literal(mut value: Val) -> R {
    let mut domain_literal = Val::Unbound;
    let mut token = Val::Unbound;
    domain_literal = p::call(&__g(45)?, Args::default())?;
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t443_ = get_cfws(value.clone())?;
        let [t444_, t445_] = p::unpack::<2>(&t443_)?;
        token = t444_;
        value = t445_;
        p::call_method(&domain_literal, S::append, Args::from([token.clone()]))?;
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(149)]))?);
            return Err(e);
        }
    }
    if !p::eq_str(&p::at(&value, 0i64)?, "[")? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(150), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if p::truthy(&_check_for_early_dl_end(value.clone(), domain_literal.clone())?)? {
        return Ok(Val::tuple([domain_literal.clone(), value.clone()]));
    }
    p::call_method(&domain_literal, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(151), __k(152)]))?]))?;
    if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
        let t446_ = get_fws(value.clone())?;
        let [t447_, t448_] = p::unpack::<2>(&t446_)?;
        token = t447_;
        value = t448_;
        p::call_method(&domain_literal, S::append, Args::from([token.clone()]))?;
    }
    let t449_ = get_dtext(value.clone())?;
    let [t450_, t451_] = p::unpack::<2>(&t449_)?;
    token = t450_;
    value = t451_;
    p::call_method(&domain_literal, S::append, Args::from([token.clone()]))?;
    if p::truthy(&_check_for_early_dl_end(value.clone(), domain_literal.clone())?)? {
        return Ok(Val::tuple([domain_literal.clone(), value.clone()]));
    }
    if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
        let t452_ = get_fws(value.clone())?;
        let [t453_, t454_] = p::unpack::<2>(&t452_)?;
        token = t453_;
        value = t454_;
        p::call_method(&domain_literal, S::append, Args::from([token.clone()]))?;
    }
    if p::truthy(&_check_for_early_dl_end(value.clone(), domain_literal.clone())?)? {
        return Ok(Val::tuple([domain_literal.clone(), value.clone()]));
    }
    if !p::eq_str(&p::at(&value, 0i64)?, "]")? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(153), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&domain_literal, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(147), __k(148)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t455_ = get_cfws(value.clone())?;
        let [t456_, t457_] = p::unpack::<2>(&t455_)?;
        token = t456_;
        value = t457_;
        p::call_method(&domain_literal, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([domain_literal.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_domain_literal__v(a: &mut [Val]) -> R {
    get_domain_literal(std::mem::take(&mut a[0]))
}
static get_domain_literal__D: p::FnDef = p::FnDef {
    name: "get_domain_literal",
    qualname: "get_domain_literal",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_domain_literal__f() -> Val {
    p::cached(&__G, 100, || p::Func::plain(&get_domain_literal__D, get_domain_literal__v, vec![]))
}
pub fn get_domain(mut value: Val) -> R {
    let mut domain = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    domain = p::call(&__g(37)?, Args::default())?;
    leader = Val::None;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t458_ = get_cfws(value.clone())?;
        let [t459_, t460_] = p::unpack::<2>(&t458_)?;
        leader = t459_;
        value = t460_;
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(154), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::eq_str(&p::at(&value, 0i64)?, "[")? {
        let t461_ = get_domain_literal(value.clone())?;
        let [t462_, t463_] = p::unpack::<2>(&t461_)?;
        token = t462_;
        value = t463_;
        if !leader.is_none() {
            let t464_ = Val::list(vec![leader.clone()]);
            p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t464_)?;
        }
        p::call_method(&domain, S::append, Args::from([token.clone()]))?;
        return Ok(Val::tuple([domain.clone(), value.clone()]));
    }
    let r466_: R<()> = 'try465_: {
        let t468_ = p::t!('try465_, get_dot_atom(value.clone()));
        let [t469_, t470_] = p::t!('try465_, p::unpack::<2>(&t468_));
        token = t469_;
        value = t470_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r466_ {
        Ok(()) => {}
        Err(e467_) => {
            if e467_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let t471_ = get_atom(value.clone())?;
                let [t472_, t473_] = p::unpack::<2>(&t471_)?;
                token = t472_;
                value = t473_;
            } else {
                return Err(e467_);
            }
        }
    }
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, "@")?) {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(155)]))?);
            return Err(e);
        }
    }
    if !leader.is_none() {
        let t474_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t474_)?;
    }
    p::call_method(&domain, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ".")?) {
        p::call_method(
            &p::attr(&domain, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__ObsoleteHeaderDefect()?, Args::from([__k(156)]))?]),
        )?;
        if p::eq_str(&p::attr(&p::at(&domain, 0i64)?, S::token_type)?, "dot-atom")? {
            let t475_ = p::at(&domain, 0i64)?;
            p::setitem(&domain, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t475_)?;
        }
        'l476_: while (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ".")?) {
            p::call_method(&domain, S::append, Args::from([__g(67)?]))?;
            let t477_ = get_atom(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?;
            let [t478_, t479_] = p::unpack::<2>(&t477_)?;
            token = t478_;
            value = t479_;
            p::call_method(&domain, S::append, Args::from([token.clone()]))?;
        }
    }
    return Ok(Val::tuple([domain.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_domain__v(a: &mut [Val]) -> R {
    get_domain(std::mem::take(&mut a[0]))
}
static get_domain__D: p::FnDef =
    p::FnDef { name: "get_domain", qualname: "get_domain", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_domain__f() -> Val {
    p::cached(&__G, 101, || p::Func::plain(&get_domain__D, get_domain__v, vec![]))
}
pub fn get_addr_spec(mut value: Val) -> R {
    let mut addr_spec = Val::Unbound;
    let mut token = Val::Unbound;
    addr_spec = p::call(&__g(41)?, Args::default())?;
    let t480_ = get_local_part(value.clone())?;
    let [t481_, t482_] = p::unpack::<2>(&t480_)?;
    token = t481_;
    value = t482_;
    p::call_method(&addr_spec, S::append, Args::from([token.clone()]))?;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "@")?) {
        p::call_method(
            &p::attr(&addr_spec, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(157)]))?]),
        )?;
        return Ok(Val::tuple([addr_spec.clone(), value.clone()]));
    }
    p::call_method(&addr_spec, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(58), __k(158)]))?]))?;
    let t483_ = get_domain(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    let [t484_, t485_] = p::unpack::<2>(&t483_)?;
    token = t484_;
    value = t485_;
    p::call_method(&addr_spec, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([addr_spec.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_addr_spec__v(a: &mut [Val]) -> R {
    get_addr_spec(std::mem::take(&mut a[0]))
}
static get_addr_spec__D: p::FnDef = p::FnDef {
    name: "get_addr_spec",
    qualname: "get_addr_spec",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_addr_spec__f() -> Val {
    p::cached(&__G, 102, || p::Func::plain(&get_addr_spec__D, get_addr_spec__v, vec![]))
}
pub fn get_obs_route(mut value: Val) -> R {
    let mut obs_route = Val::Unbound;
    let mut token = Val::Unbound;
    obs_route = p::call(&__g(34)?, Args::default())?;
    'l486_: while (p::truthy(&value)?
        && (p::eq_str(&p::at(&value, 0i64)?, ",")? || p::contains(&__g(2)?, &p::at(&value, 0i64)?)?))
    {
        if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
            let t487_ = get_cfws(value.clone())?;
            let [t488_, t489_] = p::unpack::<2>(&t487_)?;
            token = t488_;
            value = t489_;
            p::call_method(&obs_route, S::append, Args::from([token.clone()]))?;
        } else {
            if p::eq_str(&p::at(&value, 0i64)?, ",")? {
                p::call_method(&obs_route, S::append, Args::from([__g(68)?]))?;
                value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
            }
        }
    }
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "@")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(159), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&obs_route, S::append, Args::from([__g(69)?]))?;
    let t490_ = get_domain(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    let [t491_, t492_] = p::unpack::<2>(&t490_)?;
    token = t491_;
    value = t492_;
    p::call_method(&obs_route, S::append, Args::from([token.clone()]))?;
    'l493_: while (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ",")?) {
        p::call_method(&obs_route, S::append, Args::from([__g(68)?]))?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        if !p::truthy(&value)? {
            break 'l493_;
        }
        if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
            let t494_ = get_cfws(value.clone())?;
            let [t495_, t496_] = p::unpack::<2>(&t494_)?;
            token = t495_;
            value = t496_;
            p::call_method(&obs_route, S::append, Args::from([token.clone()]))?;
        }
        if !p::truthy(&value)? {
            break 'l493_;
        }
        if p::eq_str(&p::at(&value, 0i64)?, "@")? {
            p::call_method(&obs_route, S::append, Args::from([__g(69)?]))?;
            let t497_ = get_domain(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?;
            let [t498_, t499_] = p::unpack::<2>(&t497_)?;
            token = t498_;
            value = t499_;
            p::call_method(&obs_route, S::append, Args::from([token.clone()]))?;
        }
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(160)]))?);
            return Err(e);
        }
    }
    if !p::eq_str(&p::at(&value, 0i64)?, ":")? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(161), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&obs_route, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(162), __k(163)]))?]))?;
    return Ok(Val::tuple([obs_route.clone(), p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_obs_route__v(a: &mut [Val]) -> R {
    get_obs_route(std::mem::take(&mut a[0]))
}
static get_obs_route__D: p::FnDef = p::FnDef {
    name: "get_obs_route",
    qualname: "get_obs_route",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_obs_route__f() -> Val {
    p::cached(&__G, 103, || p::Func::plain(&get_obs_route__D, get_obs_route__v, vec![]))
}
pub fn get_angle_addr(mut value: Val) -> R {
    let mut angle_addr = Val::Unbound;
    let mut token = Val::Unbound;
    angle_addr = p::call(&__g(33)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t500_ = get_cfws(value.clone())?;
        let [t501_, t502_] = p::unpack::<2>(&t500_)?;
        token = t501_;
        value = t502_;
        p::call_method(&angle_addr, S::append, Args::from([token.clone()]))?;
    }
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "<")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(164), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&angle_addr, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(165), __k(166)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ">")?) {
        p::call_method(&angle_addr, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(167), __k(168)]))?]))?;
        p::call_method(
            &p::attr(&angle_addr, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(169)]))?]),
        )?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        return Ok(Val::tuple([angle_addr.clone(), value.clone()]));
    }
    let r504_: R<()> = 'try503_: {
        let t506_ = p::t!('try503_, get_addr_spec(value.clone()));
        let [t507_, t508_] = p::t!('try503_, p::unpack::<2>(&t506_));
        token = t507_;
        value = t508_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r504_ {
        Ok(()) => {}
        Err(e505_) => {
            if e505_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r510_: R<()> = 'try509_: {
                    let t512_ = p::t!('try509_, get_obs_route(value.clone()));
                    let [t513_, t514_] = p::t!('try509_, p::unpack::<2>(&t512_));
                    token = t513_;
                    value = t514_;
                    p::t!('try509_, p::call_method(&p::t!('try509_, p::attr(&angle_addr, S::defects)), S::append, Args::from([p::t!('try509_, p::call(&p::t!('try509_, crate::email::errors::g__ObsoleteHeaderDefect()), Args::from([__k(170)])))])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r510_ {
                    Ok(()) => {}
                    Err(e511_) => {
                        if e511_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            {
                                let e = p::raised(p::call(
                                    &crate::email::errors::g__HeaderParseError()?,
                                    Args::from([p::call_method(&__k(171), S::format, Args::from([value.clone()]))?]),
                                )?)
                                .during(&e511_);
                                return Err(e);
                            }
                        } else {
                            return Err(e511_);
                        }
                    }
                }
                p::call_method(&angle_addr, S::append, Args::from([token.clone()]))?;
                let t515_ = get_addr_spec(value.clone())?;
                let [t516_, t517_] = p::unpack::<2>(&t515_)?;
                token = t516_;
                value = t517_;
            } else {
                return Err(e505_);
            }
        }
    }
    p::call_method(&angle_addr, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ">")?) {
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    } else {
        p::call_method(
            &p::attr(&angle_addr, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(172)]))?]),
        )?;
    }
    p::call_method(&angle_addr, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(167), __k(168)]))?]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t518_ = get_cfws(value.clone())?;
        let [t519_, t520_] = p::unpack::<2>(&t518_)?;
        token = t519_;
        value = t520_;
        p::call_method(&angle_addr, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([angle_addr.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_angle_addr__v(a: &mut [Val]) -> R {
    get_angle_addr(std::mem::take(&mut a[0]))
}
static get_angle_addr__D: p::FnDef = p::FnDef {
    name: "get_angle_addr",
    qualname: "get_angle_addr",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_angle_addr__f() -> Val {
    p::cached(&__G, 104, || p::Func::plain(&get_angle_addr__D, get_angle_addr__v, vec![]))
}
pub fn get_display_name(mut value: Val) -> R {
    let mut display_name = Val::Unbound;
    let mut token = Val::Unbound;
    display_name = p::call(&__g(43)?, Args::default())?;
    let t521_ = get_phrase(value.clone())?;
    let [t522_, t523_] = p::unpack::<2>(&t521_)?;
    token = t522_;
    value = t523_;
    p::call_method(&display_name, S::extend, Args::from([p::slice(&token, &Val::None, &Val::None, &Val::None)?]))?;
    let t524_ = p::slice(&p::attr(&token, S::defects)?, &Val::None, &Val::None, &Val::None)?;
    p::set_attr(&display_name, S::defects, t524_)?;
    return Ok(Val::tuple([display_name.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_display_name__v(a: &mut [Val]) -> R {
    get_display_name(std::mem::take(&mut a[0]))
}
static get_display_name__D: p::FnDef = p::FnDef {
    name: "get_display_name",
    qualname: "get_display_name",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_display_name__f() -> Val {
    p::cached(&__G, 105, || p::Func::plain(&get_display_name__D, get_display_name__v, vec![]))
}
pub fn get_name_addr(mut value: Val) -> R {
    let mut name_addr = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    name_addr = p::call(&__g(32)?, Args::default())?;
    leader = Val::None;
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(173), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t525_ = get_cfws(value.clone())?;
        let [t526_, t527_] = p::unpack::<2>(&t525_)?;
        leader = t526_;
        value = t527_;
        if !p::truthy(&value)? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(173), S::format, Args::from([leader.clone()]))?]),
                )?);
                return Err(e);
            }
        }
    }
    if !p::eq_str(&p::at(&value, 0i64)?, "<")? {
        if p::contains(&__g(6)?, &p::at(&value, 0i64)?)? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(173), S::format, Args::from([value.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        let t528_ = get_display_name(value.clone())?;
        let [t529_, t530_] = p::unpack::<2>(&t528_)?;
        token = t529_;
        value = t530_;
        if !p::truthy(&value)? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(173), S::format, Args::from([token.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if !leader.is_none() {
            if p::isinstance(&p::at(&token, 0i64)?, &__g(15)?)? {
                let t531_ = Val::list(vec![leader.clone()]);
                p::setitem(
                    &p::at(&token, 0i64)?,
                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                    t531_,
                )?;
            } else {
                let t532_ = Val::list(vec![leader.clone()]);
                p::setitem(
                    &token,
                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                    t532_,
                )?;
            }
            leader = Val::None;
        }
        p::call_method(&name_addr, S::append, Args::from([token.clone()]))?;
    }
    let t533_ = get_angle_addr(value.clone())?;
    let [t534_, t535_] = p::unpack::<2>(&t533_)?;
    token = t534_;
    value = t535_;
    if !leader.is_none() {
        let t536_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t536_)?;
    }
    p::call_method(&name_addr, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([name_addr.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_name_addr__v(a: &mut [Val]) -> R {
    get_name_addr(std::mem::take(&mut a[0]))
}
static get_name_addr__D: p::FnDef = p::FnDef {
    name: "get_name_addr",
    qualname: "get_name_addr",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_name_addr__f() -> Val {
    p::cached(&__G, 106, || p::Func::plain(&get_name_addr__D, get_name_addr__v, vec![]))
}
pub fn get_mailbox(mut value: Val) -> R {
    let mut mailbox = Val::Unbound;
    let mut token = Val::Unbound;
    mailbox = p::call(&__g(35)?, Args::default())?;
    let r538_: R<()> = 'try537_: {
        let t540_ = p::t!('try537_, get_name_addr(value.clone()));
        let [t541_, t542_] = p::t!('try537_, p::unpack::<2>(&t540_));
        token = t541_;
        value = t542_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r538_ {
        Ok(()) => {}
        Err(e539_) => {
            if e539_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r544_: R<()> = 'try543_: {
                    let t546_ = p::t!('try543_, get_addr_spec(value.clone()));
                    let [t547_, t548_] = p::t!('try543_, p::unpack::<2>(&t546_));
                    token = t547_;
                    value = t548_;
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r544_ {
                    Ok(()) => {}
                    Err(e545_) => {
                        if e545_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            {
                                let e = p::raised(p::call(
                                    &crate::email::errors::g__HeaderParseError()?,
                                    Args::from([p::call_method(&__k(174), S::format, Args::from([value.clone()]))?]),
                                )?)
                                .during(&e545_);
                                return Err(e);
                            }
                        } else {
                            return Err(e545_);
                        }
                    }
                }
            } else {
                return Err(e539_);
            }
        }
    }
    if 'any550_: {
        let mut it551_ = p::iter(&p::attr(&token, S::all_defects)?)?;
        while let Some(t552_) = it551_.next()? {
            let mut x = Val::Unbound;
            x = t552_;
            if p::isinstance(&x, &crate::email::errors::g__InvalidHeaderDefect()?)? {
                break 'any550_ true;
            }
        }
        false
    } {
        let t553_ = __k(52);
        p::set_attr(&mailbox, S::token_type, t553_)?;
    }
    p::call_method(&mailbox, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([mailbox.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_mailbox__v(a: &mut [Val]) -> R {
    get_mailbox(std::mem::take(&mut a[0]))
}
static get_mailbox__D: p::FnDef =
    p::FnDef { name: "get_mailbox", qualname: "get_mailbox", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_mailbox__f() -> Val {
    p::cached(&__G, 107, || p::Func::plain(&get_mailbox__D, get_mailbox__v, vec![]))
}
pub fn get_invalid_mailbox(mut value: Val, mut endchars: Val) -> R {
    let mut invalid_mailbox = Val::Unbound;
    let mut token = Val::Unbound;
    invalid_mailbox = p::call(&__g(36)?, Args::default())?;
    'l554_: while (p::truthy(&value)? && !p::contains(&endchars, &p::at(&value, 0i64)?)?) {
        if p::contains(&__g(6)?, &p::at(&value, 0i64)?)? {
            p::call_method(
                &invalid_mailbox,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([p::at(&value, 0i64)?, __k(137)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        } else {
            let t555_ = get_phrase(value.clone())?;
            let [t556_, t557_] = p::unpack::<2>(&t555_)?;
            token = t556_;
            value = t557_;
            p::call_method(&invalid_mailbox, S::append, Args::from([token.clone()]))?;
        }
    }
    return Ok(Val::tuple([invalid_mailbox.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_invalid_mailbox__v(a: &mut [Val]) -> R {
    get_invalid_mailbox(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static get_invalid_mailbox__D: p::FnDef = p::FnDef {
    name: "get_invalid_mailbox",
    qualname: "get_invalid_mailbox",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal), (S::endchars, p::Kind::Normal)],
};
pub fn get_invalid_mailbox__f() -> Val {
    p::cached(&__G, 108, || p::Func::plain(&get_invalid_mailbox__D, get_invalid_mailbox__v, vec![]))
}
pub fn get_mailbox_list(mut value: Val) -> R {
    let mut mailbox_list = Val::Unbound;
    let mut token = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut mailbox = Val::Unbound;
    mailbox_list = p::call(&__g(29)?, Args::default())?;
    'l558_: while (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ";")?) {
        let r560_: R<()> = 'try559_: {
            let t562_ = p::t!('try559_, get_mailbox(value.clone()));
            let [t563_, t564_] = p::t!('try559_, p::unpack::<2>(&t562_));
            token = t563_;
            value = t564_;
            p::t!('try559_, p::call_method(&mailbox_list, S::append, Args::from([token.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r560_ {
            Ok(()) => {}
            Err(e561_) => {
                if e561_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    leader = Val::None;
                    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
                        let t565_ = get_cfws(value.clone())?;
                        let [t566_, t567_] = p::unpack::<2>(&t565_)?;
                        leader = t566_;
                        value = t567_;
                        if (!p::truthy(&value)? || p::contains(&__k(175), &p::at(&value, 0i64)?)?) {
                            p::call_method(&mailbox_list, S::append, Args::from([leader.clone()]))?;
                            p::call_method(
                                &p::attr(&mailbox_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__ObsoleteHeaderDefect()?,
                                    Args::from([__k(176)]),
                                )?]),
                            )?;
                        } else {
                            let t568_ = get_invalid_mailbox(value.clone(), __k(175))?;
                            let [t569_, t570_] = p::unpack::<2>(&t568_)?;
                            token = t569_;
                            value = t570_;
                            if !leader.is_none() {
                                let t571_ = Val::list(vec![leader.clone()]);
                                p::setitem(
                                    &token,
                                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                                    t571_,
                                )?;
                            }
                            p::call_method(&mailbox_list, S::append, Args::from([token.clone()]))?;
                            p::call_method(
                                &p::attr(&mailbox_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__InvalidHeaderDefect()?,
                                    Args::from([__k(177)]),
                                )?]),
                            )?;
                        }
                    } else {
                        if p::eq_str(&p::at(&value, 0i64)?, ",")? {
                            p::call_method(
                                &p::attr(&mailbox_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__ObsoleteHeaderDefect()?,
                                    Args::from([__k(176)]),
                                )?]),
                            )?;
                        } else {
                            let t572_ = get_invalid_mailbox(value.clone(), __k(175))?;
                            let [t573_, t574_] = p::unpack::<2>(&t572_)?;
                            token = t573_;
                            value = t574_;
                            if !leader.is_none() {
                                let t575_ = Val::list(vec![leader.clone()]);
                                p::setitem(
                                    &token,
                                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                                    t575_,
                                )?;
                            }
                            p::call_method(&mailbox_list, S::append, Args::from([token.clone()]))?;
                            p::call_method(
                                &p::attr(&mailbox_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__InvalidHeaderDefect()?,
                                    Args::from([__k(177)]),
                                )?]),
                            )?;
                        }
                    }
                } else {
                    return Err(e561_);
                }
            }
        }
        if (p::truthy(&value)? && !p::contains(&__k(175), &p::at(&value, 0i64)?)?) {
            mailbox = p::at(&mailbox_list, (-1i64))?;
            let t576_ = __k(52);
            p::set_attr(&mailbox, S::token_type, t576_)?;
            let t577_ = get_invalid_mailbox(value.clone(), __k(175))?;
            let [t578_, t579_] = p::unpack::<2>(&t577_)?;
            token = t578_;
            value = t579_;
            p::call_method(&mailbox, S::extend, Args::from([token.clone()]))?;
            p::call_method(
                &p::attr(&mailbox_list, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(177)]))?]),
            )?;
        }
        if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ",")?) {
            p::call_method(&mailbox_list, S::append, Args::from([__g(68)?]))?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        }
    }
    return Ok(Val::tuple([mailbox_list.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_mailbox_list__v(a: &mut [Val]) -> R {
    get_mailbox_list(std::mem::take(&mut a[0]))
}
static get_mailbox_list__D: p::FnDef = p::FnDef {
    name: "get_mailbox_list",
    qualname: "get_mailbox_list",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_mailbox_list__f() -> Val {
    p::cached(&__G, 109, || p::Func::plain(&get_mailbox_list__D, get_mailbox_list__v, vec![]))
}
pub fn get_group_list(mut value: Val) -> R {
    let mut group_list = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    group_list = p::call(&__g(30)?, Args::default())?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&group_list, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(178)]))?]),
        )?;
        return Ok(Val::tuple([group_list.clone(), value.clone()]));
    }
    leader = Val::None;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t580_ = get_cfws(value.clone())?;
        let [t581_, t582_] = p::unpack::<2>(&t580_)?;
        leader = t581_;
        value = t582_;
        if !p::truthy(&value)? {
            p::call_method(
                &p::attr(&group_list, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(179)]))?]),
            )?;
            p::call_method(&group_list, S::append, Args::from([leader.clone()]))?;
            return Ok(Val::tuple([group_list.clone(), value.clone()]));
        }
        if p::eq_str(&p::at(&value, 0i64)?, ";")? {
            p::call_method(&group_list, S::append, Args::from([leader.clone()]))?;
            return Ok(Val::tuple([group_list.clone(), value.clone()]));
        }
    }
    let t583_ = get_mailbox_list(value.clone())?;
    let [t584_, t585_] = p::unpack::<2>(&t583_)?;
    token = t584_;
    value = t585_;
    if p::eq(p::len(&p::attr(&token, S::all_mailboxes)?)?, 0i64)? {
        if !leader.is_none() {
            p::call_method(&group_list, S::append, Args::from([leader.clone()]))?;
        }
        p::call_method(&group_list, S::extend, Args::from([token.clone()]))?;
        p::call_method(
            &p::attr(&group_list, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__ObsoleteHeaderDefect()?, Args::from([__k(180)]))?]),
        )?;
        return Ok(Val::tuple([group_list.clone(), value.clone()]));
    }
    if !leader.is_none() {
        let t586_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t586_)?;
    }
    p::call_method(&group_list, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([group_list.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_group_list__v(a: &mut [Val]) -> R {
    get_group_list(std::mem::take(&mut a[0]))
}
static get_group_list__D: p::FnDef = p::FnDef {
    name: "get_group_list",
    qualname: "get_group_list",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_group_list__f() -> Val {
    p::cached(&__G, 110, || p::Func::plain(&get_group_list__D, get_group_list__v, vec![]))
}
pub fn get_group(mut value: Val) -> R {
    let mut group = Val::Unbound;
    let mut token = Val::Unbound;
    group = p::call(&__g(31)?, Args::default())?;
    let t587_ = get_display_name(value.clone())?;
    let [t588_, t589_] = p::unpack::<2>(&t587_)?;
    token = t588_;
    value = t589_;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, ":")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(181), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&group, S::append, Args::from([token.clone()]))?;
    p::call_method(&group, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(162), __k(182)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ";")?) {
        p::call_method(&group, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(184)]))?]))?;
        return Ok(Val::tuple([group.clone(), p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?]));
    }
    let t590_ = get_group_list(value.clone())?;
    let [t591_, t592_] = p::unpack::<2>(&t590_)?;
    token = t591_;
    value = t592_;
    p::call_method(&group, S::append, Args::from([token.clone()]))?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&group, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(185)]))?]),
        )?;
    } else {
        if !p::eq_str(&p::at(&value, 0i64)?, ";")? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(186), S::format, Args::from([value.clone()]))?]),
                )?);
                return Err(e);
            }
        }
    }
    p::call_method(&group, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(184)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t593_ = get_cfws(value.clone())?;
        let [t594_, t595_] = p::unpack::<2>(&t593_)?;
        token = t594_;
        value = t595_;
        p::call_method(&group, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([group.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_group__v(a: &mut [Val]) -> R {
    get_group(std::mem::take(&mut a[0]))
}
static get_group__D: p::FnDef =
    p::FnDef { name: "get_group", qualname: "get_group", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_group__f() -> Val {
    p::cached(&__G, 111, || p::Func::plain(&get_group__D, get_group__v, vec![]))
}
pub fn get_address(mut value: Val) -> R {
    let mut address = Val::Unbound;
    let mut token = Val::Unbound;
    address = p::call(&__g(28)?, Args::default())?;
    let r597_: R<()> = 'try596_: {
        let t599_ = p::t!('try596_, get_group(value.clone()));
        let [t600_, t601_] = p::t!('try596_, p::unpack::<2>(&t599_));
        token = t600_;
        value = t601_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r597_ {
        Ok(()) => {}
        Err(e598_) => {
            if e598_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r603_: R<()> = 'try602_: {
                    let t605_ = p::t!('try602_, get_mailbox(value.clone()));
                    let [t606_, t607_] = p::t!('try602_, p::unpack::<2>(&t605_));
                    token = t606_;
                    value = t607_;
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r603_ {
                    Ok(()) => {}
                    Err(e604_) => {
                        if e604_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            {
                                let e = p::raised(p::call(
                                    &crate::email::errors::g__HeaderParseError()?,
                                    Args::from([p::call_method(&__k(187), S::format, Args::from([value.clone()]))?]),
                                )?)
                                .during(&e604_);
                                return Err(e);
                            }
                        } else {
                            return Err(e604_);
                        }
                    }
                }
            } else {
                return Err(e598_);
            }
        }
    }
    p::call_method(&address, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([address.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_address__v(a: &mut [Val]) -> R {
    get_address(std::mem::take(&mut a[0]))
}
static get_address__D: p::FnDef =
    p::FnDef { name: "get_address", qualname: "get_address", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_address__f() -> Val {
    p::cached(&__G, 112, || p::Func::plain(&get_address__D, get_address__v, vec![]))
}
pub fn get_address_list(mut value: Val) -> R {
    let mut address_list = Val::Unbound;
    let mut token = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut mailbox = Val::Unbound;
    address_list = p::call(&__g(27)?, Args::default())?;
    'l608_: while p::truthy(&value)? {
        let r610_: R<()> = 'try609_: {
            let t612_ = p::t!('try609_, get_address(value.clone()));
            let [t613_, t614_] = p::t!('try609_, p::unpack::<2>(&t612_));
            token = t613_;
            value = t614_;
            p::t!('try609_, p::call_method(&address_list, S::append, Args::from([token.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r610_ {
            Ok(()) => {}
            Err(e611_) => {
                if e611_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    leader = Val::None;
                    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
                        let t615_ = get_cfws(value.clone())?;
                        let [t616_, t617_] = p::unpack::<2>(&t615_)?;
                        leader = t616_;
                        value = t617_;
                        if (!p::truthy(&value)? || p::eq_str(&p::at(&value, 0i64)?, ",")?) {
                            p::call_method(&address_list, S::append, Args::from([leader.clone()]))?;
                            p::call_method(
                                &p::attr(&address_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__ObsoleteHeaderDefect()?,
                                    Args::from([__k(188)]),
                                )?]),
                            )?;
                        } else {
                            let t618_ = get_invalid_mailbox(value.clone(), __k(96))?;
                            let [t619_, t620_] = p::unpack::<2>(&t618_)?;
                            token = t619_;
                            value = t620_;
                            if !leader.is_none() {
                                let t621_ = Val::list(vec![leader.clone()]);
                                p::setitem(
                                    &token,
                                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                                    t621_,
                                )?;
                            }
                            p::call_method(
                                &address_list,
                                S::append,
                                Args::from([p::call(&__g(28)?, Args::from([Val::list(vec![token.clone()])]))?]),
                            )?;
                            p::call_method(
                                &p::attr(&address_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__InvalidHeaderDefect()?,
                                    Args::from([__k(189)]),
                                )?]),
                            )?;
                        }
                    } else {
                        if p::eq_str(&p::at(&value, 0i64)?, ",")? {
                            p::call_method(
                                &p::attr(&address_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__ObsoleteHeaderDefect()?,
                                    Args::from([__k(190)]),
                                )?]),
                            )?;
                        } else {
                            let t622_ = get_invalid_mailbox(value.clone(), __k(96))?;
                            let [t623_, t624_] = p::unpack::<2>(&t622_)?;
                            token = t623_;
                            value = t624_;
                            if !leader.is_none() {
                                let t625_ = Val::list(vec![leader.clone()]);
                                p::setitem(
                                    &token,
                                    &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                                    t625_,
                                )?;
                            }
                            p::call_method(
                                &address_list,
                                S::append,
                                Args::from([p::call(&__g(28)?, Args::from([Val::list(vec![token.clone()])]))?]),
                            )?;
                            p::call_method(
                                &p::attr(&address_list, S::defects)?,
                                S::append,
                                Args::from([p::call(
                                    &crate::email::errors::g__InvalidHeaderDefect()?,
                                    Args::from([__k(189)]),
                                )?]),
                            )?;
                        }
                    }
                } else {
                    return Err(e611_);
                }
            }
        }
        if (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ",")?) {
            mailbox = p::at(&p::at(&address_list, (-1i64))?, 0i64)?;
            let t626_ = __k(52);
            p::set_attr(&mailbox, S::token_type, t626_)?;
            let t627_ = get_invalid_mailbox(value.clone(), __k(96))?;
            let [t628_, t629_] = p::unpack::<2>(&t627_)?;
            token = t628_;
            value = t629_;
            p::call_method(&mailbox, S::extend, Args::from([token.clone()]))?;
            p::call_method(
                &p::attr(&address_list, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(189)]))?]),
            )?;
        }
        if p::truthy(&value)? {
            p::call_method(&address_list, S::append, Args::from([__g(68)?]))?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        }
    }
    return Ok(Val::tuple([address_list.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_address_list__v(a: &mut [Val]) -> R {
    get_address_list(std::mem::take(&mut a[0]))
}
static get_address_list__D: p::FnDef = p::FnDef {
    name: "get_address_list",
    qualname: "get_address_list",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_address_list__f() -> Val {
    p::cached(&__G, 113, || p::Func::plain(&get_address_list__D, get_address_list__v, vec![]))
}
pub fn get_no_fold_literal(mut value: Val) -> R {
    let mut no_fold_literal = Val::Unbound;
    let mut token = Val::Unbound;
    no_fold_literal = p::call(&__g(40)?, Args::default())?;
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(191), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if !p::eq_str(&p::at(&value, 0i64)?, "[")? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(192), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&no_fold_literal, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(151), __k(193)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    let t630_ = get_dtext(value.clone())?;
    let [t631_, t632_] = p::unpack::<2>(&t630_)?;
    token = t631_;
    value = t632_;
    p::call_method(&no_fold_literal, S::append, Args::from([token.clone()]))?;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "]")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(194), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&no_fold_literal, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(147), __k(195)]))?]))?;
    return Ok(Val::tuple([no_fold_literal.clone(), p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_no_fold_literal__v(a: &mut [Val]) -> R {
    get_no_fold_literal(std::mem::take(&mut a[0]))
}
static get_no_fold_literal__D: p::FnDef = p::FnDef {
    name: "get_no_fold_literal",
    qualname: "get_no_fold_literal",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_no_fold_literal__f() -> Val {
    p::cached(&__G, 114, || p::Func::plain(&get_no_fold_literal__D, get_no_fold_literal__v, vec![]))
}
pub fn get_msg_id(mut value: Val) -> R {
    let mut msg_id = Val::Unbound;
    let mut token = Val::Unbound;
    msg_id = p::call(&__g(58)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t633_ = get_cfws(value.clone())?;
        let [t634_, t635_] = p::unpack::<2>(&t633_)?;
        token = t634_;
        value = t635_;
        p::call_method(&msg_id, S::append, Args::from([token.clone()]))?;
    }
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "<")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(196), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&msg_id, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(165), __k(197)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    let r637_: R<()> = 'try636_: {
        let t639_ = p::t!('try636_, get_dot_atom_text(value.clone()));
        let [t640_, t641_] = p::t!('try636_, p::unpack::<2>(&t639_));
        token = t640_;
        value = t641_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r637_ {
        Ok(()) => {}
        Err(e638_) => {
            if e638_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r643_: R<()> = 'try642_: {
                    let t645_ = p::t!('try642_, get_obs_local_part(value.clone()));
                    let [t646_, t647_] = p::t!('try642_, p::unpack::<2>(&t645_));
                    token = t646_;
                    value = t647_;
                    p::t!('try642_, p::call_method(&p::t!('try642_, p::attr(&msg_id, S::defects)), S::append, Args::from([p::t!('try642_, p::call(&p::t!('try642_, crate::email::errors::g__ObsoleteHeaderDefect()), Args::from([__k(198)])))])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r643_ {
                    Ok(()) => {}
                    Err(e644_) => {
                        if e644_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            {
                                let e = p::raised(p::call(
                                    &crate::email::errors::g__HeaderParseError()?,
                                    Args::from([p::call_method(&__k(199), S::format, Args::from([value.clone()]))?]),
                                )?)
                                .during(&e644_);
                                return Err(e);
                            }
                        } else {
                            return Err(e644_);
                        }
                    }
                }
            } else {
                return Err(e638_);
            }
        }
    }
    p::call_method(&msg_id, S::append, Args::from([token.clone()]))?;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "@")?) {
        p::call_method(
            &p::attr(&msg_id, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(200)]))?]),
        )?;
        if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ">")?) {
            p::call_method(&msg_id, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(167), __k(201)]))?]))?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        }
        return Ok(Val::tuple([msg_id.clone(), value.clone()]));
    }
    p::call_method(&msg_id, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(58), __k(158)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    let r649_: R<()> = 'try648_: {
        let t651_ = p::t!('try648_, get_dot_atom_text(value.clone()));
        let [t652_, t653_] = p::t!('try648_, p::unpack::<2>(&t651_));
        token = t652_;
        value = t653_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r649_ {
        Ok(()) => {}
        Err(e650_) => {
            if e650_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                let r655_: R<()> = 'try654_: {
                    let t657_ = p::t!('try654_, get_no_fold_literal(value.clone()));
                    let [t658_, t659_] = p::t!('try654_, p::unpack::<2>(&t657_));
                    token = t658_;
                    value = t659_;
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r655_ {
                    Ok(()) => {}
                    Err(e656_) => {
                        if e656_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                            let r661_: R<()> = 'try660_: {
                                let t663_ = p::t!('try660_, get_domain(value.clone()));
                                let [t664_, t665_] = p::t!('try660_, p::unpack::<2>(&t663_));
                                token = t664_;
                                value = t665_;
                                p::t!('try660_, p::call_method(&p::t!('try660_, p::attr(&msg_id, S::defects)), S::append, Args::from([p::t!('try660_, p::call(&p::t!('try660_, crate::email::errors::g__ObsoleteHeaderDefect()), Args::from([__k(202)])))])));
                                #[allow(unreachable_code)]
                                Ok(())
                            };
                            match r661_ {
                                Ok(()) => {}
                                Err(e662_) => {
                                    if e662_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                                        {
                                            let e = p::raised(p::call(
                                                &crate::email::errors::g__HeaderParseError()?,
                                                Args::from([p::call_method(
                                                    &__k(203),
                                                    S::format,
                                                    Args::from([value.clone()]),
                                                )?]),
                                            )?)
                                            .during(&e662_);
                                            return Err(e);
                                        }
                                    } else {
                                        return Err(e662_);
                                    }
                                }
                            }
                        } else {
                            return Err(e656_);
                        }
                    }
                }
            } else {
                return Err(e650_);
            }
        }
    }
    p::call_method(&msg_id, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, ">")?) {
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    } else {
        p::call_method(
            &p::attr(&msg_id, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(204)]))?]),
        )?;
    }
    p::call_method(&msg_id, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(167), __k(201)]))?]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t666_ = get_cfws(value.clone())?;
        let [t667_, t668_] = p::unpack::<2>(&t666_)?;
        token = t667_;
        value = t668_;
        p::call_method(&msg_id, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([msg_id.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_msg_id__v(a: &mut [Val]) -> R {
    get_msg_id(std::mem::take(&mut a[0]))
}
static get_msg_id__D: p::FnDef =
    p::FnDef { name: "get_msg_id", qualname: "get_msg_id", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_msg_id__f() -> Val {
    p::cached(&__G, 115, || p::Func::plain(&get_msg_id__D, get_msg_id__v, vec![]))
}
pub fn parse_message_id(mut value: Val) -> R {
    let mut message_id = Val::Unbound;
    let mut token = Val::Unbound;
    let mut ex = Val::Unbound;
    message_id = p::call(&__g(59)?, Args::default())?;
    let r670_: R<()> = 'try669_: {
        let t672_ = p::t!('try669_, get_msg_id(value.clone()));
        let [t673_, t674_] = p::t!('try669_, p::unpack::<2>(&t672_));
        token = t673_;
        value = t674_;
        p::t!('try669_, p::call_method(&message_id, S::append, Args::from([token.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r670_ {
        Ok(()) => {
            if p::truthy(&value)? {
                p::call_method(
                    &p::attr(&message_id, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(205), S::format, Args::from([value.clone()]))?]),
                    )?]),
                )?;
            }
        }
        Err(e671_) => {
            if e671_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                ex = e671_.val();
                token = get_unstructured(value.clone())?;
                message_id = p::call(&__g(60)?, Args::from([token.clone()]))?;
                p::call_method(
                    &p::attr(&message_id, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(206), S::format, Args::from([ex.clone()]))?]),
                    )?]),
                )?;
                ex = Val::Unbound;
            } else {
                return Err(e671_);
            }
        }
    }
    return Ok(message_id.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_message_id__v(a: &mut [Val]) -> R {
    parse_message_id(std::mem::take(&mut a[0]))
}
static parse_message_id__D: p::FnDef = p::FnDef {
    name: "parse_message_id",
    qualname: "parse_message_id",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_message_id__f() -> Val {
    p::cached(&__G, 116, || p::Func::plain(&parse_message_id__D, parse_message_id__v, vec![]))
}
pub fn parse_mime_version(mut value: Val) -> R {
    let mut mime_version = Val::Unbound;
    let mut token = Val::Unbound;
    let mut digits = Val::Unbound;
    mime_version = p::call(&__g(46)?, Args::default())?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&mime_version, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::from([__k(207)]))?]),
        )?;
        return Ok(mime_version.clone());
    }
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t675_ = get_cfws(value.clone())?;
        let [t676_, t677_] = p::unpack::<2>(&t675_)?;
        token = t676_;
        value = t677_;
        p::call_method(&mime_version, S::append, Args::from([token.clone()]))?;
        if !p::truthy(&value)? {
            p::call_method(
                &p::attr(&mime_version, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::from([__k(208)]))?]),
            )?;
        }
    }
    digits = __k(21);
    'l678_: while (p::truthy(&value)?
        && !p::eq_str(&p::at(&value, 0i64)?, ".")?
        && !p::contains(&__g(2)?, &p::at(&value, 0i64)?)?)
    {
        p::augment(p::Op::Add, p::at(&value, 0i64)?, &mut digits)?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    }
    if !p::truthy(&p::call_method(&digits, S::isdigit, Args::default())?)? {
        p::call_method(
            &p::attr(&mime_version, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__InvalidHeaderDefect()?,
                Args::from([p::call_method(&__k(209), S::format, Args::from([digits.clone()]))?]),
            )?]),
        )?;
        p::call_method(
            &mime_version,
            S::append,
            Args::from([p::call(&__g(64)?, Args::from([digits.clone(), __k(210)]))?]),
        )?;
    } else {
        let t679_ = p::builtins::to_int(&digits)?;
        p::set_attr(&mime_version, S::major, t679_)?;
        p::call_method(
            &mime_version,
            S::append,
            Args::from([p::call(&__g(64)?, Args::from([digits.clone(), __k(211)]))?]),
        )?;
    }
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t680_ = get_cfws(value.clone())?;
        let [t681_, t682_] = p::unpack::<2>(&t680_)?;
        token = t681_;
        value = t682_;
        p::call_method(&mime_version, S::append, Args::from([token.clone()]))?;
    }
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, ".")?) {
        if !p::attr(&mime_version, S::major)?.is_none() {
            p::call_method(
                &p::attr(&mime_version, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(212)]))?]),
            )?;
        }
        if p::truthy(&value)? {
            p::call_method(
                &mime_version,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([value.clone(), __k(210)]))?]),
            )?;
        }
        return Ok(mime_version.clone());
    }
    p::call_method(&mime_version, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(3), __k(213)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t683_ = get_cfws(value.clone())?;
        let [t684_, t685_] = p::unpack::<2>(&t683_)?;
        token = t684_;
        value = t685_;
        p::call_method(&mime_version, S::append, Args::from([token.clone()]))?;
    }
    if !p::truthy(&value)? {
        if !p::attr(&mime_version, S::major)?.is_none() {
            p::call_method(
                &p::attr(&mime_version, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(212)]))?]),
            )?;
        }
        return Ok(mime_version.clone());
    }
    digits = __k(21);
    'l686_: while (p::truthy(&value)? && !p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        p::augment(p::Op::Add, p::at(&value, 0i64)?, &mut digits)?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    }
    if !p::truthy(&p::call_method(&digits, S::isdigit, Args::default())?)? {
        p::call_method(
            &p::attr(&mime_version, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__InvalidHeaderDefect()?,
                Args::from([p::call_method(&__k(214), S::format, Args::from([digits.clone()]))?]),
            )?]),
        )?;
        p::call_method(
            &mime_version,
            S::append,
            Args::from([p::call(&__g(64)?, Args::from([digits.clone(), __k(210)]))?]),
        )?;
    } else {
        let t687_ = p::builtins::to_int(&digits)?;
        p::set_attr(&mime_version, S::minor, t687_)?;
        p::call_method(
            &mime_version,
            S::append,
            Args::from([p::call(&__g(64)?, Args::from([digits.clone(), __k(211)]))?]),
        )?;
    }
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t688_ = get_cfws(value.clone())?;
        let [t689_, t690_] = p::unpack::<2>(&t688_)?;
        token = t689_;
        value = t690_;
        p::call_method(&mime_version, S::append, Args::from([token.clone()]))?;
    }
    if p::truthy(&value)? {
        p::call_method(
            &p::attr(&mime_version, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(215)]))?]),
        )?;
        p::call_method(
            &mime_version,
            S::append,
            Args::from([p::call(&__g(64)?, Args::from([value.clone(), __k(210)]))?]),
        )?;
    }
    return Ok(mime_version.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_mime_version__v(a: &mut [Val]) -> R {
    parse_mime_version(std::mem::take(&mut a[0]))
}
static parse_mime_version__D: p::FnDef = p::FnDef {
    name: "parse_mime_version",
    qualname: "parse_mime_version",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_mime_version__f() -> Val {
    p::cached(&__G, 117, || p::Func::plain(&parse_mime_version__D, parse_mime_version__v, vec![]))
}
pub fn get_invalid_parameter(mut value: Val) -> R {
    let mut invalid_parameter = Val::Unbound;
    let mut token = Val::Unbound;
    invalid_parameter = p::call(&__g(48)?, Args::default())?;
    'l691_: while (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ";")?) {
        if p::contains(&__g(6)?, &p::at(&value, 0i64)?)? {
            p::call_method(
                &invalid_parameter,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([p::at(&value, 0i64)?, __k(137)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        } else {
            let t692_ = get_phrase(value.clone())?;
            let [t693_, t694_] = p::unpack::<2>(&t692_)?;
            token = t693_;
            value = t694_;
            p::call_method(&invalid_parameter, S::append, Args::from([token.clone()]))?;
        }
    }
    return Ok(Val::tuple([invalid_parameter.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_invalid_parameter__v(a: &mut [Val]) -> R {
    get_invalid_parameter(std::mem::take(&mut a[0]))
}
static get_invalid_parameter__D: p::FnDef = p::FnDef {
    name: "get_invalid_parameter",
    qualname: "get_invalid_parameter",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_invalid_parameter__f() -> Val {
    p::cached(&__G, 118, || p::Func::plain(&get_invalid_parameter__D, get_invalid_parameter__v, vec![]))
}
pub fn get_ttext(mut value: Val) -> R {
    let mut m = Val::Unbound;
    let mut ttext = Val::Unbound;
    m = p::call(&__g(73)?, Args::from([value.clone()]))?;
    if !p::truthy(&m)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(216), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    ttext = p::call_method(&m, S::group, Args::default())?;
    value = p::slice(&value, &Val::Int(p::len(&ttext)?), &Val::None, &Val::None)?;
    ttext = p::call(&__g(64)?, Args::from([ttext.clone(), __k(217)]))?;
    _validate_xtext(ttext.clone())?;
    return Ok(Val::tuple([ttext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_ttext__v(a: &mut [Val]) -> R {
    get_ttext(std::mem::take(&mut a[0]))
}
static get_ttext__D: p::FnDef =
    p::FnDef { name: "get_ttext", qualname: "get_ttext", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_ttext__f() -> Val {
    p::cached(&__G, 119, || p::Func::plain(&get_ttext__D, get_ttext__v, vec![]))
}
pub fn get_token(mut value: Val) -> R {
    let mut mtoken = Val::Unbound;
    let mut token = Val::Unbound;
    mtoken = p::call(&__g(22)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t695_ = get_cfws(value.clone())?;
        let [t696_, t697_] = p::unpack::<2>(&t695_)?;
        token = t696_;
        value = t697_;
        p::call_method(&mtoken, S::append, Args::from([token.clone()]))?;
    }
    if (p::truthy(&value)? && p::contains(&__g(8)?, &p::at(&value, 0i64)?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(218), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    let t698_ = get_ttext(value.clone())?;
    let [t699_, t700_] = p::unpack::<2>(&t698_)?;
    token = t699_;
    value = t700_;
    p::call_method(&mtoken, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t701_ = get_cfws(value.clone())?;
        let [t702_, t703_] = p::unpack::<2>(&t701_)?;
        token = t702_;
        value = t703_;
        p::call_method(&mtoken, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([mtoken.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_token__v(a: &mut [Val]) -> R {
    get_token(std::mem::take(&mut a[0]))
}
static get_token__D: p::FnDef =
    p::FnDef { name: "get_token", qualname: "get_token", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_token__f() -> Val {
    p::cached(&__G, 120, || p::Func::plain(&get_token__D, get_token__v, vec![]))
}
pub fn get_attrtext(mut value: Val) -> R {
    let mut m = Val::Unbound;
    let mut attrtext = Val::Unbound;
    m = p::call(&__g(74)?, Args::from([value.clone()]))?;
    if !p::truthy(&m)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(219), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    attrtext = p::call_method(&m, S::group, Args::default())?;
    value = p::slice(&value, &Val::Int(p::len(&attrtext)?), &Val::None, &Val::None)?;
    attrtext = p::call(&__g(64)?, Args::from([attrtext.clone(), __k(68)]))?;
    _validate_xtext(attrtext.clone())?;
    return Ok(Val::tuple([attrtext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_attrtext__v(a: &mut [Val]) -> R {
    get_attrtext(std::mem::take(&mut a[0]))
}
static get_attrtext__D: p::FnDef =
    p::FnDef { name: "get_attrtext", qualname: "get_attrtext", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_attrtext__f() -> Val {
    p::cached(&__G, 121, || p::Func::plain(&get_attrtext__D, get_attrtext__v, vec![]))
}
pub fn get_attribute(mut value: Val) -> R {
    let mut attribute = Val::Unbound;
    let mut token = Val::Unbound;
    attribute = p::call(&__g(49)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t704_ = get_cfws(value.clone())?;
        let [t705_, t706_] = p::unpack::<2>(&t704_)?;
        token = t705_;
        value = t706_;
        p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    }
    if (p::truthy(&value)? && p::contains(&__g(10)?, &p::at(&value, 0i64)?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(218), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    let t707_ = get_attrtext(value.clone())?;
    let [t708_, t709_] = p::unpack::<2>(&t707_)?;
    token = t708_;
    value = t709_;
    p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t710_ = get_cfws(value.clone())?;
        let [t711_, t712_] = p::unpack::<2>(&t710_)?;
        token = t711_;
        value = t712_;
        p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([attribute.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_attribute__v(a: &mut [Val]) -> R {
    get_attribute(std::mem::take(&mut a[0]))
}
static get_attribute__D: p::FnDef = p::FnDef {
    name: "get_attribute",
    qualname: "get_attribute",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_attribute__f() -> Val {
    p::cached(&__G, 122, || p::Func::plain(&get_attribute__D, get_attribute__v, vec![]))
}
pub fn get_extended_attrtext(mut value: Val) -> R {
    let mut m = Val::Unbound;
    let mut attrtext = Val::Unbound;
    m = p::call(&__g(75)?, Args::from([value.clone()]))?;
    if !p::truthy(&m)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(220), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    attrtext = p::call_method(&m, S::group, Args::default())?;
    value = p::slice(&value, &Val::Int(p::len(&attrtext)?), &Val::None, &Val::None)?;
    attrtext = p::call(&__g(64)?, Args::from([attrtext.clone(), __k(221)]))?;
    _validate_xtext(attrtext.clone())?;
    return Ok(Val::tuple([attrtext.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_extended_attrtext__v(a: &mut [Val]) -> R {
    get_extended_attrtext(std::mem::take(&mut a[0]))
}
static get_extended_attrtext__D: p::FnDef = p::FnDef {
    name: "get_extended_attrtext",
    qualname: "get_extended_attrtext",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_extended_attrtext__f() -> Val {
    p::cached(&__G, 123, || p::Func::plain(&get_extended_attrtext__D, get_extended_attrtext__v, vec![]))
}
pub fn get_extended_attribute(mut value: Val) -> R {
    let mut attribute = Val::Unbound;
    let mut token = Val::Unbound;
    attribute = p::call(&__g(49)?, Args::default())?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t713_ = get_cfws(value.clone())?;
        let [t714_, t715_] = p::unpack::<2>(&t713_)?;
        token = t714_;
        value = t715_;
        p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    }
    if (p::truthy(&value)? && p::contains(&__g(11)?, &p::at(&value, 0i64)?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(218), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    let t716_ = get_extended_attrtext(value.clone())?;
    let [t717_, t718_] = p::unpack::<2>(&t716_)?;
    token = t717_;
    value = t718_;
    p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t719_ = get_cfws(value.clone())?;
        let [t720_, t721_] = p::unpack::<2>(&t719_)?;
        token = t720_;
        value = t721_;
        p::call_method(&attribute, S::append, Args::from([token.clone()]))?;
    }
    return Ok(Val::tuple([attribute.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_extended_attribute__v(a: &mut [Val]) -> R {
    get_extended_attribute(std::mem::take(&mut a[0]))
}
static get_extended_attribute__D: p::FnDef = p::FnDef {
    name: "get_extended_attribute",
    qualname: "get_extended_attribute",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_extended_attribute__f() -> Val {
    p::cached(&__G, 124, || p::Func::plain(&get_extended_attribute__D, get_extended_attribute__v, vec![]))
}
pub fn get_section(mut value: Val) -> R {
    let mut section = Val::Unbound;
    let mut digits = Val::Unbound;
    section = p::call(&__g(50)?, Args::default())?;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "*")?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(222), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    p::call_method(&section, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(223), __k(224)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (!p::truthy(&value)? || !p::truthy(&p::call_method(&p::at(&value, 0i64)?, S::isdigit, Args::default())?)?) {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(225), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    digits = __k(21);
    'l722_: while (p::truthy(&value)?
        && p::truthy(&p::call_method(&p::at(&value, 0i64)?, S::isdigit, Args::default())?)?)
    {
        p::augment(p::Op::Add, p::at(&value, 0i64)?, &mut digits)?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    }
    if (p::eq_str(&p::at(&digits, 0i64)?, "0")? && !p::eq_str(&digits, "0")?) {
        p::call_method(
            &p::attr(&section, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(226)]))?]),
        )?;
    }
    let t723_ = p::builtins::to_int(&digits)?;
    p::set_attr(&section, S::number, t723_)?;
    p::call_method(&section, S::append, Args::from([p::call(&__g(64)?, Args::from([digits.clone(), __k(211)]))?]))?;
    return Ok(Val::tuple([section.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_section__v(a: &mut [Val]) -> R {
    get_section(std::mem::take(&mut a[0]))
}
static get_section__D: p::FnDef =
    p::FnDef { name: "get_section", qualname: "get_section", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_section__f() -> Val {
    p::cached(&__G, 125, || p::Func::plain(&get_section__D, get_section__v, vec![]))
}
pub fn get_value(mut value: Val) -> R {
    let mut v = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut token = Val::Unbound;
    v = p::call(&__g(51)?, Args::default())?;
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(227)]))?);
            return Err(e);
        }
    }
    leader = Val::None;
    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
        let t724_ = get_cfws(value.clone())?;
        let [t725_, t726_] = p::unpack::<2>(&t724_)?;
        leader = t725_;
        value = t726_;
    }
    if !p::truthy(&value)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(228), S::format, Args::from([leader.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::eq_str(&p::at(&value, 0i64)?, "\"")? {
        let t727_ = get_quoted_string(value.clone())?;
        let [t728_, t729_] = p::unpack::<2>(&t727_)?;
        token = t728_;
        value = t729_;
    } else {
        let t730_ = get_extended_attribute(value.clone())?;
        let [t731_, t732_] = p::unpack::<2>(&t730_)?;
        token = t731_;
        value = t732_;
    }
    if !leader.is_none() {
        let t733_ = Val::list(vec![leader.clone()]);
        p::setitem(&token, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t733_)?;
    }
    p::call_method(&v, S::append, Args::from([token.clone()]))?;
    return Ok(Val::tuple([v.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_value__v(a: &mut [Val]) -> R {
    get_value(std::mem::take(&mut a[0]))
}
static get_value__D: p::FnDef =
    p::FnDef { name: "get_value", qualname: "get_value", module: __NAME, params: &[(S::value, p::Kind::Normal)] };
pub fn get_value__f() -> Val {
    p::cached(&__G, 126, || p::Func::plain(&get_value__D, get_value__v, vec![]))
}
pub fn get_parameter(mut value: Val) -> R {
    let mut param = Val::Unbound;
    let mut token = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut appendto = Val::Unbound;
    let mut qstring = Val::Unbound;
    let mut inner_value = Val::Unbound;
    let mut semi_valid = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut t = Val::Unbound;
    let mut v = Val::Unbound;
    param = p::call(&__g(47)?, Args::default())?;
    let t734_ = get_attribute(value.clone())?;
    let [t735_, t736_] = p::unpack::<2>(&t734_)?;
    token = t735_;
    value = t736_;
    p::call_method(&param, S::append, Args::from([token.clone()]))?;
    if (!p::truthy(&value)? || p::eq_str(&p::at(&value, 0i64)?, ";")?) {
        p::call_method(
            &p::attr(&param, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__InvalidHeaderDefect()?,
                Args::from([p::call_method(&__k(229), S::format, Args::from([token.clone()]))?]),
            )?]),
        )?;
        return Ok(Val::tuple([param.clone(), value.clone()]));
    }
    if p::eq_str(&p::at(&value, 0i64)?, "*")? {
        let r738_: R<()> = 'try737_: {
            let t740_ = p::t!('try737_, get_section(value.clone()));
            let [t741_, t742_] = p::t!('try737_, p::unpack::<2>(&t740_));
            token = t741_;
            value = t742_;
            let t743_ = Val::Bool(true);
            p::t!('try737_, p::set_attr(&param, S::sectioned, t743_));
            p::t!('try737_, p::call_method(&param, S::append, Args::from([token.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r738_ {
            Ok(()) => {}
            Err(e739_) => {
                if e739_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                } else {
                    return Err(e739_);
                }
            }
        }
        if !p::truthy(&value)? {
            {
                let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(230)]))?);
                return Err(e);
            }
        }
        if p::eq_str(&p::at(&value, 0i64)?, "*")? {
            p::call_method(&param, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(223), __k(231)]))?]))?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
            let t744_ = Val::Bool(true);
            p::set_attr(&param, S::extended, t744_)?;
        }
    }
    if !p::eq_str(&p::at(&value, 0i64)?, "=")? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(232)]))?);
            return Err(e);
        }
    }
    p::call_method(&param, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(233), __k(234)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    if (p::truthy(&value)? && p::contains(&__g(2)?, &p::at(&value, 0i64)?)?) {
        let t745_ = get_cfws(value.clone())?;
        let [t746_, t747_] = p::unpack::<2>(&t745_)?;
        token = t746_;
        value = t747_;
        p::call_method(&param, S::append, Args::from([token.clone()]))?;
    }
    remainder = Val::None;
    appendto = param.clone();
    if (p::truthy(&p::attr(&param, S::extended)?)? && p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, "\"")?) {
        let t748_ = get_quoted_string(value.clone())?;
        let [t749_, t750_] = p::unpack::<2>(&t748_)?;
        qstring = t749_;
        remainder = t750_;
        inner_value = p::attr(&qstring, S::stripped_value)?;
        semi_valid = Val::Bool(false);
        if p::eq(&p::attr(&param, S::section_number)?, 0i64)? {
            if (p::truthy(&inner_value)? && p::eq_str(&p::at(&inner_value, 0i64)?, "'")?) {
                semi_valid = Val::Bool(true);
            } else {
                let t751_ = get_attrtext(inner_value.clone())?;
                let [t752_, t753_] = p::unpack::<2>(&t751_)?;
                token = t752_;
                rest = t753_;
                if (p::truthy(&rest)? && p::eq_str(&p::at(&rest, 0i64)?, "'")?) {
                    semi_valid = Val::Bool(true);
                }
            }
        } else {
            let r755_: R<()> = 'try754_: {
                let t757_ = p::t!('try754_, get_extended_attrtext(inner_value.clone()));
                let [t758_, t759_] = p::t!('try754_, p::unpack::<2>(&t757_));
                token = t758_;
                rest = t759_;
                #[allow(unreachable_code)]
                Ok(())
            };
            match r755_ {
                Ok(()) => {
                    if !p::truthy(&rest)? {
                        semi_valid = Val::Bool(true);
                    }
                }
                Err(e756_) => {}
            }
        }
        if p::truthy(&semi_valid)? {
            p::call_method(
                &p::attr(&param, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(235)]))?]),
            )?;
            p::call_method(&param, S::append, Args::from([qstring.clone()]))?;
            let mut it760_ = p::iter(&qstring)?;
            'l762_: while let Some(t761_) = it760_.next()? {
                t = t761_;
                if p::eq_str(&p::attr(&t, S::token_type)?, "bare-quoted-string")? {
                    let t763_ = Val::list(vec![]);
                    p::setitem(&t, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t763_)?;
                    appendto = t.clone();
                    break 'l762_;
                }
            }
            value = inner_value.clone();
        } else {
            remainder = Val::None;
            p::call_method(
                &p::attr(&param, S::defects)?,
                S::append,
                Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(236)]))?]),
            )?;
        }
    }
    if (p::truthy(&value)? && p::eq_str(&p::at(&value, 0i64)?, "'")?) {
        token = Val::None;
    } else {
        let t764_ = get_value(value.clone())?;
        let [t765_, t766_] = p::unpack::<2>(&t764_)?;
        token = t765_;
        value = t766_;
    }
    if (!p::truthy(&p::attr(&param, S::extended)?)? || p::gt(&p::attr(&param, S::section_number)?, 0i64)?) {
        if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "'")?) {
            p::call_method(&appendto, S::append, Args::from([token.clone()]))?;
            if !remainder.is_none() {
                if !!p::truthy(&value)? {
                    return Err(p::raised(
                        p::construct(T::AssertionError, Args::from([value.clone()])).unwrap_or_else(|e| e.val()),
                    ));
                }
                value = remainder.clone();
            }
            return Ok(Val::tuple([param.clone(), value.clone()]));
        }
        p::call_method(
            &p::attr(&param, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(237)]))?]),
        )?;
    }
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&param, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(238)]))?]),
        )?;
        p::call_method(&appendto, S::append, Args::from([token.clone()]))?;
        if remainder.is_none() {
            return Ok(Val::tuple([param.clone(), value.clone()]));
        }
    } else {
        if !token.is_none() {
            let mut it767_ = p::iter(&token)?;
            'l769_: while let Some(t768_) = it767_.next()? {
                t = t768_;
                if p::eq_str(&p::attr(&t, S::token_type)?, "extended-attrtext")? {
                    break 'l769_;
                }
            }
            p::eq_v(&p::attr(&(*p::bound(&t, "t")?), S::token_type)?, &__k(68))?;
            p::call_method(&appendto, S::append, Args::from([(*p::bound(&t, "t")?).clone()]))?;
            let t770_ = p::attr(&(*p::bound(&t, "t")?), S::value)?;
            p::set_attr(&param, S::charset, t770_)?;
        }
        if !p::eq_str(&p::at(&value, 0i64)?, "'")? {
            {
                let e = p::raised(p::call(
                    &crate::email::errors::g__HeaderParseError()?,
                    Args::from([p::call_method(&__k(239), S::format, Args::from([value.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        p::call_method(&appendto, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(240), __k(241)]))?]))?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        if (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, "'")?) {
            let t771_ = get_attrtext(value.clone())?;
            let [t772_, t773_] = p::unpack::<2>(&t771_)?;
            token = t772_;
            value = t773_;
            p::call_method(&appendto, S::append, Args::from([token.clone()]))?;
            let t774_ = p::attr(&token, S::value)?;
            p::set_attr(&param, S::lang, t774_)?;
            if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "'")?) {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__HeaderParseError()?,
                        Args::from([p::call_method(&__k(242), S::format, Args::from([value.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
        }
        p::call_method(&appendto, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(240), __k(241)]))?]))?;
        value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    }
    if !remainder.is_none() {
        v = p::call(&__g(51)?, Args::default())?;
        'l775_: while p::truthy(&value)? {
            if p::contains(&__g(1)?, &p::at(&value, 0i64)?)? {
                let t776_ = get_fws(value.clone())?;
                let [t777_, t778_] = p::unpack::<2>(&t776_)?;
                token = t777_;
                value = t778_;
            } else {
                if p::eq_str(&p::at(&value, 0i64)?, "\"")? {
                    token = p::call(&__g(64)?, Args::from([__k(12), __k(243)]))?;
                    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
                } else {
                    let t779_ = get_qcontent(value.clone())?;
                    let [t780_, t781_] = p::unpack::<2>(&t779_)?;
                    token = t780_;
                    value = t781_;
                }
            }
            p::call_method(&v, S::append, Args::from([token.clone()]))?;
        }
        token = v.clone();
    } else {
        let t782_ = get_value(value.clone())?;
        let [t783_, t784_] = p::unpack::<2>(&t782_)?;
        token = t783_;
        value = t784_;
    }
    p::call_method(&appendto, S::append, Args::from([token.clone()]))?;
    if !remainder.is_none() {
        if !!p::truthy(&value)? {
            return Err(p::raised(
                p::construct(T::AssertionError, Args::from([value.clone()])).unwrap_or_else(|e| e.val()),
            ));
        }
        value = remainder.clone();
    }
    return Ok(Val::tuple([param.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_parameter__v(a: &mut [Val]) -> R {
    get_parameter(std::mem::take(&mut a[0]))
}
static get_parameter__D: p::FnDef = p::FnDef {
    name: "get_parameter",
    qualname: "get_parameter",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn get_parameter__f() -> Val {
    p::cached(&__G, 127, || p::Func::plain(&get_parameter__D, get_parameter__v, vec![]))
}
pub fn parse_mime_parameters(mut value: Val) -> R {
    let mut mime_parameters = Val::Unbound;
    let mut token = Val::Unbound;
    let mut leader = Val::Unbound;
    let mut param = Val::Unbound;
    mime_parameters = p::call(&__g(52)?, Args::default())?;
    'l785_: while p::truthy(&value)? {
        let r787_: R<()> = 'try786_: {
            let t789_ = p::t!('try786_, get_parameter(value.clone()));
            let [t790_, t791_] = p::t!('try786_, p::unpack::<2>(&t789_));
            token = t790_;
            value = t791_;
            p::t!('try786_, p::call_method(&mime_parameters, S::append, Args::from([token.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r787_ {
            Ok(()) => {}
            Err(e788_) => {
                if e788_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                    leader = Val::None;
                    if p::contains(&__g(2)?, &p::at(&value, 0i64)?)? {
                        let t792_ = get_cfws(value.clone())?;
                        let [t793_, t794_] = p::unpack::<2>(&t792_)?;
                        leader = t793_;
                        value = t794_;
                    }
                    if !p::truthy(&value)? {
                        p::call_method(&mime_parameters, S::append, Args::from([leader.clone()]))?;
                        return Ok(mime_parameters.clone());
                    }
                    if p::eq_str(&p::at(&value, 0i64)?, ";")? {
                        if !leader.is_none() {
                            p::call_method(&mime_parameters, S::append, Args::from([leader.clone()]))?;
                        }
                        p::call_method(
                            &p::attr(&mime_parameters, S::defects)?,
                            S::append,
                            Args::from([p::call(
                                &crate::email::errors::g__InvalidHeaderDefect()?,
                                Args::from([__k(244)]),
                            )?]),
                        )?;
                    } else {
                        let t795_ = get_invalid_parameter(value.clone())?;
                        let [t796_, t797_] = p::unpack::<2>(&t795_)?;
                        token = t796_;
                        value = t797_;
                        if p::truthy(&leader)? {
                            let t798_ = Val::list(vec![leader.clone()]);
                            p::setitem(
                                &token,
                                &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?,
                                t798_,
                            )?;
                        }
                        p::call_method(&mime_parameters, S::append, Args::from([token.clone()]))?;
                        p::call_method(
                            &p::attr(&mime_parameters, S::defects)?,
                            S::append,
                            Args::from([p::call(
                                &crate::email::errors::g__InvalidHeaderDefect()?,
                                Args::from([p::call_method(&__k(245), S::format, Args::from([token.clone()]))?]),
                            )?]),
                        )?;
                    }
                } else {
                    return Err(e788_);
                }
            }
        }
        if (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ";")?) {
            param = p::at(&mime_parameters, (-1i64))?;
            let t799_ = __k(66);
            p::set_attr(&param, S::token_type, t799_)?;
            let t800_ = get_invalid_parameter(value.clone())?;
            let [t801_, t802_] = p::unpack::<2>(&t800_)?;
            token = t801_;
            value = t802_;
            p::call_method(&param, S::extend, Args::from([token.clone()]))?;
            p::call_method(
                &p::attr(&mime_parameters, S::defects)?,
                S::append,
                Args::from([p::call(
                    &crate::email::errors::g__InvalidHeaderDefect()?,
                    Args::from([p::call_method(&__k(246), S::format, Args::from([token.clone()]))?]),
                )?]),
            )?;
        }
        if p::truthy(&value)? {
            p::call_method(
                &mime_parameters,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(234)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        }
    }
    return Ok(mime_parameters.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_mime_parameters__v(a: &mut [Val]) -> R {
    parse_mime_parameters(std::mem::take(&mut a[0]))
}
static parse_mime_parameters__D: p::FnDef = p::FnDef {
    name: "parse_mime_parameters",
    qualname: "parse_mime_parameters",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_mime_parameters__f() -> Val {
    p::cached(&__G, 128, || p::Func::plain(&parse_mime_parameters__D, parse_mime_parameters__v, vec![]))
}
pub fn _find_mime_parameters(mut tokenlist: Val, mut value: Val) -> R {
    let mut token = Val::Unbound;
    'l803_: while (p::truthy(&value)? && !p::eq_str(&p::at(&value, 0i64)?, ";")?) {
        if p::contains(&__g(6)?, &p::at(&value, 0i64)?)? {
            p::call_method(
                &tokenlist,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([p::at(&value, 0i64)?, __k(137)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        } else {
            let t804_ = get_phrase(value.clone())?;
            let [t805_, t806_] = p::unpack::<2>(&t804_)?;
            token = t805_;
            value = t806_;
            p::call_method(&tokenlist, S::append, Args::from([token.clone()]))?;
        }
    }
    if !p::truthy(&value)? {
        return Ok(Val::None);
    }
    p::call_method(&tokenlist, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(234)]))?]))?;
    p::call_method(
        &tokenlist,
        S::append,
        Args::from([parse_mime_parameters(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _find_mime_parameters__v(a: &mut [Val]) -> R {
    _find_mime_parameters(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _find_mime_parameters__D: p::FnDef = p::FnDef {
    name: "_find_mime_parameters",
    qualname: "_find_mime_parameters",
    module: __NAME,
    params: &[(S::tokenlist, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn _find_mime_parameters__f() -> Val {
    p::cached(&__G, 129, || p::Func::plain(&_find_mime_parameters__D, _find_mime_parameters__v, vec![]))
}
pub fn parse_content_type_header(mut value: Val) -> R {
    let mut ctype = Val::Unbound;
    let mut token = Val::Unbound;
    ctype = p::call(&__g(54)?, Args::default())?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&ctype, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::from([__k(247)]))?]),
        )?;
        return Ok(ctype.clone());
    }
    let r808_: R<()> = 'try807_: {
        let t810_ = p::t!('try807_, get_token(value.clone()));
        let [t811_, t812_] = p::t!('try807_, p::unpack::<2>(&t810_));
        token = t811_;
        value = t812_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r808_ {
        Ok(()) => {}
        Err(e809_) => {
            if e809_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                p::call_method(
                    &p::attr(&ctype, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(248), S::format, Args::from([value.clone()]))?]),
                    )?]),
                )?;
                _find_mime_parameters(ctype.clone(), value.clone())?;
                return Ok(ctype.clone());
            } else {
                return Err(e809_);
            }
        }
    }
    p::call_method(&ctype, S::append, Args::from([token.clone()]))?;
    if (!p::truthy(&value)? || !p::eq_str(&p::at(&value, 0i64)?, "/")?) {
        p::call_method(
            &p::attr(&ctype, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(249)]))?]),
        )?;
        if p::truthy(&value)? {
            _find_mime_parameters(ctype.clone(), value.clone())?;
        }
        return Ok(ctype.clone());
    }
    let t813_ = p::call_method(
        &p::call_method(&p::attr(&token, S::value)?, S::strip, Args::default())?,
        S::lower,
        Args::default(),
    )?;
    p::set_attr(&ctype, S::maintype, t813_)?;
    p::call_method(&ctype, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(92), __k(250)]))?]))?;
    value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
    let r815_: R<()> = 'try814_: {
        let t817_ = p::t!('try814_, get_token(value.clone()));
        let [t818_, t819_] = p::t!('try814_, p::unpack::<2>(&t817_));
        token = t818_;
        value = t819_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r815_ {
        Ok(()) => {}
        Err(e816_) => {
            if e816_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                p::call_method(
                    &p::attr(&ctype, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(251), S::format, Args::from([value.clone()]))?]),
                    )?]),
                )?;
                _find_mime_parameters(ctype.clone(), value.clone())?;
                return Ok(ctype.clone());
            } else {
                return Err(e816_);
            }
        }
    }
    p::call_method(&ctype, S::append, Args::from([token.clone()]))?;
    let t820_ = p::call_method(
        &p::call_method(&p::attr(&token, S::value)?, S::strip, Args::default())?,
        S::lower,
        Args::default(),
    )?;
    p::set_attr(&ctype, S::subtype, t820_)?;
    if !p::truthy(&value)? {
        return Ok(ctype.clone());
    }
    if !p::eq_str(&p::at(&value, 0i64)?, ";")? {
        p::call_method(
            &p::attr(&ctype, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__InvalidHeaderDefect()?,
                Args::from([p::call_method(&__k(252), S::format, Args::from([value.clone()]))?]),
            )?]),
        )?;
        p::del_attr(&ctype, S::maintype)?;
        p::del_attr(&ctype, S::subtype)?;
        _find_mime_parameters(ctype.clone(), value.clone())?;
        return Ok(ctype.clone());
    }
    p::call_method(&ctype, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(234)]))?]))?;
    p::call_method(
        &ctype,
        S::append,
        Args::from([parse_mime_parameters(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?]),
    )?;
    return Ok(ctype.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_content_type_header__v(a: &mut [Val]) -> R {
    parse_content_type_header(std::mem::take(&mut a[0]))
}
static parse_content_type_header__D: p::FnDef = p::FnDef {
    name: "parse_content_type_header",
    qualname: "parse_content_type_header",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_content_type_header__f() -> Val {
    p::cached(&__G, 130, || p::Func::plain(&parse_content_type_header__D, parse_content_type_header__v, vec![]))
}
pub fn parse_content_disposition_header(mut value: Val) -> R {
    let mut disp_header = Val::Unbound;
    let mut token = Val::Unbound;
    disp_header = p::call(&__g(55)?, Args::default())?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&disp_header, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::from([__k(253)]))?]),
        )?;
        return Ok(disp_header.clone());
    }
    let r822_: R<()> = 'try821_: {
        let t824_ = p::t!('try821_, get_token(value.clone()));
        let [t825_, t826_] = p::t!('try821_, p::unpack::<2>(&t824_));
        token = t825_;
        value = t826_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r822_ {
        Ok(()) => {}
        Err(e823_) => {
            if e823_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                p::call_method(
                    &p::attr(&disp_header, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(254), S::format, Args::from([value.clone()]))?]),
                    )?]),
                )?;
                _find_mime_parameters(disp_header.clone(), value.clone())?;
                return Ok(disp_header.clone());
            } else {
                return Err(e823_);
            }
        }
    }
    p::call_method(&disp_header, S::append, Args::from([token.clone()]))?;
    let t827_ = p::call_method(
        &p::call_method(&p::attr(&token, S::value)?, S::strip, Args::default())?,
        S::lower,
        Args::default(),
    )?;
    p::set_attr(&disp_header, S::content_disposition, t827_)?;
    if !p::truthy(&value)? {
        return Ok(disp_header.clone());
    }
    if !p::eq_str(&p::at(&value, 0i64)?, ";")? {
        p::call_method(
            &p::attr(&disp_header, S::defects)?,
            S::append,
            Args::from([p::call(
                &crate::email::errors::g__InvalidHeaderDefect()?,
                Args::from([p::call_method(&__k(255), S::format, Args::from([value.clone()]))?]),
            )?]),
        )?;
        _find_mime_parameters(disp_header.clone(), value.clone())?;
        return Ok(disp_header.clone());
    }
    p::call_method(&disp_header, S::append, Args::from([p::call(&__g(64)?, Args::from([__k(183), __k(234)]))?]))?;
    p::call_method(
        &disp_header,
        S::append,
        Args::from([parse_mime_parameters(p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?)?]),
    )?;
    return Ok(disp_header.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_content_disposition_header__v(a: &mut [Val]) -> R {
    parse_content_disposition_header(std::mem::take(&mut a[0]))
}
static parse_content_disposition_header__D: p::FnDef = p::FnDef {
    name: "parse_content_disposition_header",
    qualname: "parse_content_disposition_header",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_content_disposition_header__f() -> Val {
    p::cached(&__G, 131, || {
        p::Func::plain(&parse_content_disposition_header__D, parse_content_disposition_header__v, vec![])
    })
}
pub fn parse_content_transfer_encoding_header(mut value: Val) -> R {
    let mut cte_header = Val::Unbound;
    let mut token = Val::Unbound;
    cte_header = p::call(&__g(56)?, Args::default())?;
    if !p::truthy(&value)? {
        p::call_method(
            &p::attr(&cte_header, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::from([__k(256)]))?]),
        )?;
        return Ok(cte_header.clone());
    }
    let r829_: R<()> = 'try828_: {
        let t831_ = p::t!('try828_, get_token(value.clone()));
        let [t832_, t833_] = p::t!('try828_, p::unpack::<2>(&t831_));
        token = t832_;
        value = t833_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r829_ {
        Ok(()) => {
            p::call_method(&cte_header, S::append, Args::from([token.clone()]))?;
            let t834_ = p::call_method(
                &p::call_method(&p::attr(&token, S::value)?, S::strip, Args::default())?,
                S::lower,
                Args::default(),
            )?;
            p::set_attr(&cte_header, S::cte, t834_)?;
        }
        Err(e830_) => {
            if e830_.matches(&crate::email::errors::g__HeaderParseError()?)? {
                p::call_method(
                    &p::attr(&cte_header, S::defects)?,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__InvalidHeaderDefect()?,
                        Args::from([p::call_method(&__k(257), S::format, Args::from([value.clone()]))?]),
                    )?]),
                )?;
            } else {
                return Err(e830_);
            }
        }
    }
    if !p::truthy(&value)? {
        return Ok(cte_header.clone());
    }
    'l835_: while p::truthy(&value)? {
        p::call_method(
            &p::attr(&cte_header, S::defects)?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(258)]))?]),
        )?;
        if p::contains(&__g(6)?, &p::at(&value, 0i64)?)? {
            p::call_method(
                &cte_header,
                S::append,
                Args::from([p::call(&__g(64)?, Args::from([p::at(&value, 0i64)?, __k(137)]))?]),
            )?;
            value = p::slice(&value, &Val::Int(1i64), &Val::None, &Val::None)?;
        } else {
            let t836_ = get_phrase(value.clone())?;
            let [t837_, t838_] = p::unpack::<2>(&t836_)?;
            token = t837_;
            value = t838_;
            p::call_method(&cte_header, S::append, Args::from([token.clone()]))?;
        }
    }
    return Ok(cte_header.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_content_transfer_encoding_header__v(a: &mut [Val]) -> R {
    parse_content_transfer_encoding_header(std::mem::take(&mut a[0]))
}
static parse_content_transfer_encoding_header__D: p::FnDef = p::FnDef {
    name: "parse_content_transfer_encoding_header",
    qualname: "parse_content_transfer_encoding_header",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn parse_content_transfer_encoding_header__f() -> Val {
    p::cached(&__G, 132, || {
        p::Func::plain(&parse_content_transfer_encoding_header__D, parse_content_transfer_encoding_header__v, vec![])
    })
}
pub fn _steal_trailing_WSP_if_exists(mut lines: Val) -> R {
    let mut wsp = Val::Unbound;
    wsp = __k(21);
    if (p::truthy(&lines)?
        && p::truthy(&p::at(&lines, (-1i64))?)?
        && p::contains(&__g(1)?, &p::at(&p::at(&lines, (-1i64))?, (-1i64))?)?)
    {
        wsp = p::at(&p::at(&lines, (-1i64))?, (-1i64))?;
        let t839_ = p::slice(&p::at(&lines, (-1i64))?, &Val::None, &Val::Int((-1i64)), &Val::None)?;
        p::setitem(&lines, &Val::Int((-1i64)), t839_)?;
    }
    return Ok(wsp.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _steal_trailing_WSP_if_exists__v(a: &mut [Val]) -> R {
    _steal_trailing_WSP_if_exists(std::mem::take(&mut a[0]))
}
static _steal_trailing_WSP_if_exists__D: p::FnDef = p::FnDef {
    name: "_steal_trailing_WSP_if_exists",
    qualname: "_steal_trailing_WSP_if_exists",
    module: __NAME,
    params: &[(S::lines, p::Kind::Normal)],
};
pub fn _steal_trailing_WSP_if_exists__f() -> Val {
    p::cached(&__G, 133, || p::Func::plain(&_steal_trailing_WSP_if_exists__D, _steal_trailing_WSP_if_exists__v, vec![]))
}
pub fn _refold_parse_tree(mut parse_tree: Val, mut policy: Val) -> R {
    let mut maxlen = Val::Unbound;
    let mut encoding = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut leading_whitespace = Val::Unbound;
    let mut last_ew = Val::Unbound;
    let mut last_charset = Val::Unbound;
    let mut wrap_as_ew_blocked = Val::Unbound;
    let mut want_encoding = Val::Unbound;
    let mut end_ew_not_allowed = Val::Unbound;
    let mut parts = Val::Unbound;
    let mut part = Val::Unbound;
    let mut tstr = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut encoded_part = Val::Unbound;
    let mut newline = Val::Unbound;
    let mut whitespace_accumulator = Val::Unbound;
    let mut char = Val::Unbound;
    let mut newparts = Val::Unbound;
    maxlen = {
        let t840_ = p::attr(&policy, S::max_line_length)?;
        if !p::truthy(&t840_)? { __k(259) } else { t840_ }
    };
    encoding = (if p::truthy(&p::attr(&policy, S::utf8)?)? { __k(260) } else { __k(65) });
    lines = Val::list(vec![__k(21)]);
    leading_whitespace = __k(21);
    last_ew = Val::None;
    last_charset = Val::None;
    wrap_as_ew_blocked = Val::Int(0i64);
    want_encoding = Val::Bool(false);
    end_ew_not_allowed = p::call(&__g(62)?, Args::from([__k(21), __k(261)]))?;
    parts = Val::list(p::to_vec(&parse_tree)?);
    'l841_: while p::truthy(&parts)? {
        part = p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?;
        if p::same(&part, &end_ew_not_allowed) {
            p::augment(p::Op::Sub, Val::Int(1i64), &mut wrap_as_ew_blocked)?;
            continue 'l841_;
        }
        tstr = Val::Str(p::str(&part)?);
        if !p::truthy(&want_encoding)? {
            if (p::eq_str(&p::attr(&part, S::token_type)?, "ptext")?
                || p::truthy(&p::call_method(&part, S::contains_token_type, Args::from([__k(118)]))?)?)
            {
                want_encoding =
                    Val::Bool(!p::truthy(&p::call_method(&__g(13)?, S::isdisjoint, Args::from([tstr.clone()]))?)?);
            } else {
                want_encoding =
                    Val::Bool(!p::truthy(&p::call_method(&__g(12)?, S::isdisjoint, Args::from([tstr.clone()]))?)?);
            }
        }
        let r843_: R<()> = 'try842_: {
            p::t!('try842_, p::call_method(&tstr, S::encode, Args::from([encoding.clone()])));
            charset = encoding.clone();
            #[allow(unreachable_code)]
            Ok(())
        };
        match r843_ {
            Ok(()) => {}
            Err(e844_) => {
                if e844_.is(T::UnicodeEncodeError) {
                    if 'any846_: {
                        let mut it847_ = p::iter(&p::attr(&part, S::all_defects)?)?;
                        while let Some(t848_) = it847_.next()? {
                            let mut x = Val::Unbound;
                            x = t848_;
                            if p::isinstance(&x, &crate::email::errors::g__UndecodableBytesDefect()?)? {
                                break 'any846_ true;
                            }
                        }
                        false
                    } {
                        charset = __k(262);
                    } else {
                        charset = __k(260);
                    }
                    want_encoding = Val::Bool(true);
                } else {
                    return Err(e844_);
                }
            }
        }
        if p::eq_str(&p::attr(&part, S::token_type)?, "mime-parameters")? {
            _fold_mime_parameters(part.clone(), lines.clone(), maxlen.clone(), encoding.clone())?;
            continue 'l841_;
        }
        if (p::truthy(&want_encoding)? && !p::truthy(&wrap_as_ew_blocked)?) {
            if !p::truthy(&p::attr(&part, S::as_ew_allowed)?)? {
                want_encoding = Val::Bool(false);
                last_ew = Val::None;
                if p::truthy(&p::attr(&part, S::syntactic_break)?)? {
                    encoded_part = p::slice(
                        &p::call_method(&part, S::fold, Args::default().with(S::policy, policy.clone()))?,
                        &Val::None,
                        &p::neg(p::len(&p::attr(&policy, S::linesep)?)?)?,
                        &Val::None,
                    )?;
                    if !p::contains(&encoded_part, &p::attr(&policy, S::linesep)?)? {
                        if p::gt(p::len(&encoded_part)?, &p::sub(&maxlen, p::len(&p::at(&lines, (-1i64))?)?)?)? {
                            newline = _steal_trailing_WSP_if_exists(lines.clone())?;
                            p::call_method(&lines, S::append, Args::from([newline.clone()]))?;
                        }
                        let t849_ = lines.clone();
                        let t850_ = Val::Int((-1i64));
                        let t851_ = p::getitem(&t849_, &t850_)?;
                        let t851_ = p::inplace(p::Op::Add, &t851_, &encoded_part)?;
                        p::setitem(&t849_, &t850_, t851_)?;
                        continue 'l841_;
                    }
                }
            }
            if !p::has_attr(&part, S::encode)? {
                parts = p::add(&Val::list(p::to_vec(&part)?), &parts)?;
                want_encoding = Val::Bool(false);
                continue 'l841_;
            } else {
                if p::truthy(&p::attr(&part, S::as_ew_allowed)?)? {
                    if (!last_ew.is_none()
                        && p::ne(&charset, &last_charset)?
                        && (p::eq_str(&last_charset, "unknown-8bit")?
                            || (p::eq_str(&last_charset, "utf-8")? && !p::eq_str(&charset, "us-ascii")?)))
                    {
                        last_ew = Val::None;
                    }
                    last_ew = _fold_as_ew(
                        tstr.clone(),
                        lines.clone(),
                        maxlen.clone(),
                        last_ew.clone(),
                        p::attr(&part, S::ew_combine_allowed)?,
                        charset.clone(),
                        leading_whitespace.clone(),
                    )?;
                    leading_whitespace = __k(21);
                    last_charset = charset.clone();
                    want_encoding = Val::Bool(false);
                    continue 'l841_;
                } else {
                    last_ew = Val::None;
                    want_encoding = Val::Bool(false);
                }
            }
        }
        if p::le(p::len(&tstr)?, &p::sub(&maxlen, p::len(&p::at(&lines, (-1i64))?)?)?)? {
            let t852_ = lines.clone();
            let t853_ = Val::Int((-1i64));
            let t854_ = p::getitem(&t852_, &t853_)?;
            let t854_ = p::inplace(p::Op::Add, &t854_, &tstr)?;
            p::setitem(&t852_, &t853_, t854_)?;
            continue 'l841_;
        }
        leading_whitespace = __k(21);
        if (p::truthy(&p::attr(&part, S::syntactic_break)?)? && p::le(&p::add(p::len(&tstr)?, 1i64)?, &maxlen)?) {
            newline = _steal_trailing_WSP_if_exists(lines.clone())?;
            if (p::truthy(&newline)? || p::truthy(&p::call_method(&part, S::startswith_fws, Args::default())?)?) {
                p::call_method(&lines, S::append, Args::from([p::add(&newline, &tstr)?]))?;
                whitespace_accumulator = Val::list(vec![]);
                let mut it855_ = p::iter(&p::at(&lines, (-1i64))?)?;
                'l857_: while let Some(t856_) = it855_.next()? {
                    char = t856_;
                    if !p::contains(&__g(1)?, &char)? {
                        break 'l857_;
                    }
                    p::call_method(&whitespace_accumulator, S::append, Args::from([char.clone()]))?;
                }
                leading_whitespace = p::strs::join("", &whitespace_accumulator)?;
                last_ew = Val::None;
                continue 'l841_;
            }
        }
        if !p::has_attr(&part, S::encode)? {
            newparts = Val::list(p::to_vec(&part)?);
            if p::eq_str(&p::attr(&part, S::token_type)?, "bare-quoted-string")? {
                newparts = p::add(
                    &p::add(&Val::list(vec![p::call(&__g(64)?, Args::from([__k(12), __k(114)]))?]), &{
                        let mut v858_: Vec<Val> = vec![];
                        let mut it859_ = p::iter(&newparts)?;
                        while let Some(t860_) = it859_.next()? {
                            let mut p_ = Val::Unbound;
                            p_ = t860_;
                            v858_.push(p::call(&__g(64)?, Args::from([make_quoted_pairs(p_.clone())?, __k(114)]))?);
                        }
                        Val::list(v858_)
                    })?,
                    &Val::list(vec![p::call(&__g(64)?, Args::from([__k(12), __k(114)]))?]),
                )?;
            }
            if p::eq_str(&p::attr(&part, S::token_type)?, "comment")? {
                newparts = p::add(
                    &p::add(&Val::list(vec![p::call(&__g(64)?, Args::from([__k(1), __k(114)]))?]), &{
                        let mut v861_: Vec<Val> = vec![];
                        let mut it862_ = p::iter(&newparts)?;
                        while let Some(t863_) = it862_.next()? {
                            let mut p_ = Val::Unbound;
                            p_ = t863_;
                            v861_.push(
                                (if p::eq_str(&p::attr(&p_, S::token_type)?, "ptext")? {
                                    p::call(&__g(64)?, Args::from([make_parenthesis_pairs(p_.clone())?, __k(114)]))?
                                } else {
                                    p_.clone()
                                }),
                            );
                        }
                        Val::list(v861_)
                    })?,
                    &Val::list(vec![p::call(&__g(64)?, Args::from([__k(15), __k(114)]))?]),
                )?;
            }
            if !p::truthy(&p::attr(&part, S::as_ew_allowed)?)? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut wrap_as_ew_blocked)?;
                p::call_method(&newparts, S::append, Args::from([end_ew_not_allowed.clone()]))?;
            }
            parts = p::add(&newparts, &parts)?;
            continue 'l841_;
        }
        if (p::truthy(&p::attr(&part, S::as_ew_allowed)?)? && !p::truthy(&wrap_as_ew_blocked)?) {
            p::call_method(&parts, S::insert, Args::from([Val::Int(0i64), part.clone()]))?;
            want_encoding = Val::Bool(true);
            continue 'l841_;
        }
        newline = _steal_trailing_WSP_if_exists(lines.clone())?;
        if (p::truthy(&newline)? || p::truthy(&p::call_method(&part, S::startswith_fws, Args::default())?)?) {
            p::call_method(&lines, S::append, Args::from([p::add(&newline, &tstr)?]))?;
        } else {
            let t864_ = lines.clone();
            let t865_ = Val::Int((-1i64));
            let t866_ = p::getitem(&t864_, &t865_)?;
            let t866_ = p::inplace(p::Op::Add, &t866_, &tstr)?;
            p::setitem(&t864_, &t865_, t866_)?;
        }
    }
    return Ok(p::add(
        &p::call_method(&p::attr(&policy, S::linesep)?, S::join, Args::from([lines.clone()]))?,
        &p::attr(&policy, S::linesep)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _refold_parse_tree__v(a: &mut [Val]) -> R {
    _refold_parse_tree(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _refold_parse_tree__D: p::FnDef = p::FnDef {
    name: "_refold_parse_tree",
    qualname: "_refold_parse_tree",
    module: __NAME,
    params: &[(S::parse_tree, p::Kind::Normal), (S::policy, p::Kind::KeywordOnly)],
};
pub fn _refold_parse_tree__f() -> Val {
    p::cached(&__G, 134, || p::Func::plain(&_refold_parse_tree__D, _refold_parse_tree__v, vec![]))
}
pub fn _fold_as_ew(
    mut to_encode: Val,
    mut lines: Val,
    mut maxlen: Val,
    mut last_ew: Val,
    mut ew_combine_allowed: Val,
    mut charset: Val,
    mut leading_whitespace: Val,
) -> R {
    let mut leading_wsp = Val::Unbound;
    let mut trailing_wsp = Val::Unbound;
    let mut new_last_ew = Val::Unbound;
    let mut encode_as = Val::Unbound;
    let mut chrome_len = Val::Unbound;
    let mut remaining_space = Val::Unbound;
    let mut text_space = Val::Unbound;
    let mut encoded_word = Val::Unbound;
    let mut to_encode_word = Val::Unbound;
    let mut excess = Val::Unbound;
    if (!last_ew.is_none() && p::truthy(&ew_combine_allowed)?) {
        to_encode = Val::Str(p::str(&get_unstructured(p::add(
            &p::slice(&p::at(&lines, (-1i64))?, &last_ew, &Val::None, &Val::None)?,
            &to_encode,
        )?)?)?);
        let t867_ = p::slice(&p::at(&lines, (-1i64))?, &Val::None, &last_ew, &Val::None)?;
        p::setitem(&lines, &Val::Int((-1i64)), t867_)?;
    } else {
        if p::contains(&__g(1)?, &p::at(&to_encode, 0i64)?)? {
            leading_wsp = p::at(&to_encode, 0i64)?;
            to_encode = p::slice(&to_encode, &Val::Int(1i64), &Val::None, &Val::None)?;
            if p::eq(p::len(&p::at(&lines, (-1i64))?)?, &maxlen)? {
                p::call_method(&lines, S::append, Args::from([_steal_trailing_WSP_if_exists(lines.clone())?]))?;
            }
            let t868_ = lines.clone();
            let t869_ = Val::Int((-1i64));
            let t870_ = p::getitem(&t868_, &t869_)?;
            let t870_ = p::inplace(p::Op::Add, &t870_, &leading_wsp)?;
            p::setitem(&t868_, &t869_, t870_)?;
        }
    }
    trailing_wsp = __k(21);
    if p::contains(&__g(1)?, &p::at(&to_encode, (-1i64))?)? {
        trailing_wsp = p::at(&to_encode, (-1i64))?;
        to_encode = p::slice(&to_encode, &Val::None, &Val::Int((-1i64)), &Val::None)?;
    }
    new_last_ew = (if last_ew.is_none() { Val::Int(p::len(&p::at(&lines, (-1i64))?)?) } else { last_ew.clone() });
    encode_as = (if p::eq_str(&charset, "us-ascii")? { __k(260) } else { charset.clone() });
    chrome_len = p::add(p::len(&encode_as)?, 7i64)?;
    if p::ge(&p::add(&chrome_len, 1i64)?, &maxlen)? {
        {
            let e = p::raised(p::call(&crate::email::errors::g__HeaderParseError()?, Args::from([__k(263)]))?);
            return Err(e);
        }
    }
    'l871_: while p::truthy(&to_encode)? {
        remaining_space = p::sub(&maxlen, p::len(&p::at(&lines, (-1i64))?)?)?;
        text_space = p::sub(&p::sub(&remaining_space, &chrome_len)?, p::len(&leading_whitespace)?)?;
        if p::le(&text_space, 0i64)? {
            p::call_method(&lines, S::append, Args::from([__k(30)]))?;
            continue 'l871_;
        }
        if (p::gt(p::len(&lines)?, 1i64)?
            && p::eq(p::len(&p::at(&lines, (-1i64))?)?, 1i64)?
            && p::truthy(&leading_whitespace)?)
        {
            encoded_word = crate::email::_encoded_words::encode(
                leading_whitespace.clone(),
                encode_as.clone(),
                Val::None,
                __k(21),
            )?;
            let t872_ = lines.clone();
            let t873_ = Val::Int((-1i64));
            let t874_ = p::getitem(&t872_, &t873_)?;
            let t874_ = p::inplace(p::Op::Add, &t874_, &encoded_word)?;
            p::setitem(&t872_, &t873_, t874_)?;
            leading_whitespace = __k(21);
        }
        to_encode_word = p::slice(&to_encode, &Val::None, &text_space, &Val::None)?;
        encoded_word =
            crate::email::_encoded_words::encode(to_encode_word.clone(), encode_as.clone(), Val::None, __k(21))?;
        excess = p::sub(p::len(&encoded_word)?, &remaining_space)?;
        'l875_: while p::gt(&excess, 0i64)? {
            to_encode_word = p::slice(&to_encode_word, &Val::None, &Val::Int((-1i64)), &Val::None)?;
            encoded_word =
                crate::email::_encoded_words::encode(to_encode_word.clone(), encode_as.clone(), Val::None, __k(21))?;
            excess = p::sub(p::len(&encoded_word)?, &remaining_space)?;
        }
        let t876_ = lines.clone();
        let t877_ = Val::Int((-1i64));
        let t878_ = p::getitem(&t876_, &t877_)?;
        let t878_ = p::inplace(p::Op::Add, &t878_, &encoded_word)?;
        p::setitem(&t876_, &t877_, t878_)?;
        to_encode = p::slice(&to_encode, &Val::Int(p::len(&to_encode_word)?), &Val::None, &Val::None)?;
        leading_whitespace = __k(21);
        if p::truthy(&to_encode)? {
            p::call_method(&lines, S::append, Args::from([__k(30)]))?;
            new_last_ew = Val::Int(p::len(&p::at(&lines, (-1i64))?)?);
        }
    }
    let t879_ = lines.clone();
    let t880_ = Val::Int((-1i64));
    let t881_ = p::getitem(&t879_, &t880_)?;
    let t881_ = p::inplace(p::Op::Add, &t881_, &trailing_wsp)?;
    p::setitem(&t879_, &t880_, t881_)?;
    return Ok((if p::truthy(&ew_combine_allowed)? { new_last_ew.clone() } else { Val::None }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _fold_as_ew__v(a: &mut [Val]) -> R {
    _fold_as_ew(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static _fold_as_ew__D: p::FnDef = p::FnDef {
    name: "_fold_as_ew",
    qualname: "_fold_as_ew",
    module: __NAME,
    params: &[
        (S::to_encode, p::Kind::Normal),
        (S::lines, p::Kind::Normal),
        (S::maxlen, p::Kind::Normal),
        (S::last_ew, p::Kind::Normal),
        (S::ew_combine_allowed, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::leading_whitespace, p::Kind::Normal),
    ],
};
pub fn _fold_as_ew__f() -> Val {
    p::cached(&__G, 135, || p::Func::plain(&_fold_as_ew__D, _fold_as_ew__v, vec![]))
}
pub fn _fold_mime_parameters(mut part: Val, mut lines: Val, mut maxlen: Val, mut encoding: Val) -> R {
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut error_handler = Val::Unbound;
    let mut encoding_required = Val::Unbound;
    let mut encoded_value = Val::Unbound;
    let mut tstr = Val::Unbound;
    let mut section = Val::Unbound;
    let mut extra_chrome = Val::Unbound;
    let mut chrome_len = Val::Unbound;
    let mut splitpoint = Val::Unbound;
    let mut maxchars = Val::Unbound;
    let mut partial = Val::Unbound;
    let mut it882_ = p::iter(&p::attr(&part, S::params)?)?;
    'l884_: while let Some(t883_) = it882_.next()? {
        let [t885_, t886_] = p::unpack::<2>(&t883_)?;
        name = t885_;
        value = t886_;
        if !p::truthy(&p::call_method(
            &p::call_method(&p::at(&lines, (-1i64))?, S::rstrip, Args::default())?,
            S::endswith,
            Args::from([__k(183)]),
        )?)? {
            let t887_ = lines.clone();
            let t888_ = Val::Int((-1i64));
            let t889_ = p::getitem(&t887_, &t888_)?;
            let t889_ = p::inplace(p::Op::Add, &t889_, &__k(183))?;
            p::setitem(&t887_, &t888_, t889_)?;
        }
        charset = encoding.clone();
        error_handler = __k(264);
        let r891_: R<()> = 'try890_: {
            p::t!('try890_, p::call_method(&value, S::encode, Args::from([encoding.clone()])));
            encoding_required = Val::Bool(false);
            #[allow(unreachable_code)]
            Ok(())
        };
        match r891_ {
            Ok(()) => {}
            Err(e892_) => {
                if e892_.is(T::UnicodeEncodeError) {
                    encoding_required = Val::Bool(true);
                    if p::truthy(&crate::email::utils::_has_surrogates(value.clone())?)? {
                        charset = __k(262);
                        error_handler = __k(76);
                    } else {
                        charset = __k(260);
                    }
                } else {
                    return Err(e892_);
                }
            }
        }
        if p::truthy(&encoding_required)? {
            encoded_value = crate::urllib::parse::quote(value.clone(), __k(21), Val::None, error_handler.clone())?;
            tstr = p::call_method(
                &__k(265),
                S::format,
                Args::from([name.clone(), charset.clone(), encoded_value.clone()]),
            )?;
        } else {
            tstr = p::call_method(&__k(79), S::format, Args::from([name.clone(), quote_string(value.clone())?]))?;
        }
        if p::lt(&p::add(&p::add(p::len(&p::at(&lines, (-1i64))?)?, p::len(&tstr)?)?, 1i64)?, &maxlen)? {
            let t893_ = p::add(&p::add(&p::at(&lines, (-1i64))?, &__k(30))?, &tstr)?;
            p::setitem(&lines, &Val::Int((-1i64)), t893_)?;
            continue 'l884_;
        } else {
            if p::le(&p::add(p::len(&tstr)?, 2i64)?, &maxlen)? {
                p::call_method(&lines, S::append, Args::from([p::add(&__k(30), &tstr)?]))?;
                continue 'l884_;
            }
        }
        section = Val::Int(0i64);
        extra_chrome = p::add(&charset, &__k(266))?;
        'l894_: while p::truthy(&value)? {
            chrome_len = p::add(
                &p::add(&p::add(p::len(&name)?, p::len(&Val::Str(p::str(&section)?))?)?, 3i64)?,
                p::len(&extra_chrome)?,
            )?;
            if p::le(&maxlen, &p::add(&chrome_len, 3i64)?)? {
                maxlen = Val::Int(78i64);
            }
            let t895_ = p::sub(&p::sub(&maxlen, &chrome_len)?, 2i64)?;
            splitpoint = t895_.clone();
            maxchars = t895_;
            'l896_: loop {
                partial = p::slice(&value, &Val::None, &splitpoint, &Val::None)?;
                encoded_value =
                    crate::urllib::parse::quote(partial.clone(), __k(21), Val::None, error_handler.clone())?;
                if p::le(p::len(&encoded_value)?, &maxchars)? {
                    break 'l896_;
                }
                p::augment(p::Op::Sub, Val::Int(1i64), &mut splitpoint)?;
            }
            p::call_method(
                &lines,
                S::append,
                Args::from([p::call_method(
                    &__k(267),
                    S::format,
                    Args::from([
                        name.clone(),
                        section.clone(),
                        extra_chrome.clone(),
                        (*p::bound(&encoded_value, "encoded_value")?).clone(),
                    ]),
                )?]),
            )?;
            extra_chrome = __k(21);
            p::augment(p::Op::Add, Val::Int(1i64), &mut section)?;
            value = p::slice(&value, &splitpoint, &Val::None, &Val::None)?;
            if p::truthy(&value)? {
                let t897_ = lines.clone();
                let t898_ = Val::Int((-1i64));
                let t899_ = p::getitem(&t897_, &t898_)?;
                let t899_ = p::inplace(p::Op::Add, &t899_, &__k(183))?;
                p::setitem(&t897_, &t898_, t899_)?;
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _fold_mime_parameters__v(a: &mut [Val]) -> R {
    _fold_mime_parameters(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _fold_mime_parameters__D: p::FnDef = p::FnDef {
    name: "_fold_mime_parameters",
    qualname: "_fold_mime_parameters",
    module: __NAME,
    params: &[
        (S::part, p::Kind::Normal),
        (S::lines, p::Kind::Normal),
        (S::maxlen, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
    ],
};
pub fn _fold_mime_parameters__f() -> Val {
    p::cached(&__G, 136, || p::Func::plain(&_fold_mime_parameters__D, _fold_mime_parameters__v, vec![]))
}
