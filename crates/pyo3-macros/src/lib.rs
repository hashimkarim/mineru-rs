//! `#[pyfunction]`, `#[pyclass]`, `#[pymethods]` and `#[pymodule]` for
//! functions and classes that the translated modules call.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{
    Expr, FnArg, Ident, ImplItem, ItemFn, ItemImpl, ItemStruct, Meta, Pat, Signature, Token, Type, parse_macro_input,
};

/// The defaults of parameters, from `signature = (a, b=1, *, c=2)`.
type Defaults = Vec<(String, Expr)>;

fn signature_in(tokens: Tokens) -> Defaults {
    let mut out = vec![];
    let mut rest = tokens.into_iter();
    // `signature` `=` `( ... )`
    let group = rest.find_map(|t| match t {
        proc_macro2::TokenTree::Group(g) => Some(g.stream()),
        _ => None,
    });
    let Some(inner) = group else { return out };
    let mut part = Tokens::new();
    let mut parts = vec![];
    for t in inner {
        match &t {
            proc_macro2::TokenTree::Punct(p) if p.as_char() == ',' => parts.push(std::mem::take(&mut part)),
            _ => part.extend([t]),
        }
    }
    parts.push(part);
    for p in parts {
        let all: Vec<_> = p.into_iter().collect();
        if all.len() > 2 {
            let value: Tokens = all[2..].iter().cloned().collect();
            out.push((all[0].to_string(), syn::parse2(value).expect("a default")));
        }
    }
    out
}

fn take_signature(attrs: &mut Vec<syn::Attribute>) -> Defaults {
    let mut found = vec![];
    attrs.retain(|a| {
        if a.path().is_ident("pyo3") {
            if let Meta::List(l) = &a.meta {
                found = signature_in(l.tokens.clone());
            }
            return false;
        }
        true
    });
    found
}

fn last_name(t: &Type) -> String {
    match t {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

fn first_generic(t: &Type) -> Option<Type> {
    let Type::Path(p) = t else { return None };
    let syn::PathArguments::AngleBracketed(a) = &p.path.segments.last()?.arguments else { return None };
    a.args.iter().rev().find_map(|a| match a {
        syn::GenericArgument::Type(t) => Some(t.clone()),
        _ => None,
    })
}

/// The tokens with every lifetime left to the compiler.
fn erased(t: impl quote::ToTokens) -> Tokens {
    let mut out = vec![];
    let mut all = t.into_token_stream().into_iter();
    while let Some(t) = all.next() {
        match t {
            proc_macro2::TokenTree::Punct(p) if p.as_char() == '\'' => {
                all.next();
                out.extend(quote!('_));
            }
            proc_macro2::TokenTree::Group(g) => {
                out.push(proc_macro2::Group::new(g.delimiter(), erased(g.stream())).into())
            }
            t => out.push(t),
        }
    }
    out.into_iter().collect()
}

/// `&T` as what is extracted and how the parameter borrows from it.
fn holder(t: &Type, held: &Ident) -> (Tokens, Tokens) {
    let (held, value) = holder_of(t, held);
    (erased(held), value)
}

fn holder_of(t: &Type, held: &Ident) -> (Tokens, Tokens) {
    match t {
        Type::Reference(r) => {
            let inner = &*r.elem;
            if r.mutability.is_some() {
                return (quote!(::pyo3::PyRefMut<'_, #inner>), quote!(&mut *#held));
            }
            match last_name(inner).as_str() {
                "Bound" => (quote!(#inner), quote!(&#held)),
                "str" => (quote!(::std::string::String), quote!(&*#held)),
                _ if matches!(inner, Type::Slice(_)) => (quote!(::pyo3::impl_::ByteSlice), quote!(&*#held)),
                _ => (quote!(::pyo3::PyRef<'_, #inner>), quote!(&*#held)),
            }
        }
        t => (quote!(#t), quote!(#held)),
    }
}

/// Statements that bind the parameters, and the arguments of the call.
fn arguments(sig: &Signature, defaults: &Defaults, shown: &str) -> (Tokens, Vec<Tokens>) {
    let mut names = vec![];
    let mut required = 0;
    let mut reads = Tokens::new();
    let mut call = vec![];
    for a in &sig.inputs {
        let FnArg::Typed(a) = a else { continue };
        let Pat::Ident(p) = &*a.pat else { panic!("a plain parameter") };
        let name = p.ident.to_string();
        let ty = &*a.ty;
        if last_name(ty) == "Python" {
            call.push(quote!(::pyo3::Python::assume_attached()));
            continue;
        }
        if name == "slf" {
            continue;
        }
        let i = names.len();
        let shown_name = name.trim_start_matches("r#").to_string();
        names.push(shown_name.clone());
        let default = defaults.iter().find(|d| d.0 == shown_name).map(|d| &d.1);
        if default.is_none() {
            required = names.len();
        }
        let var = format_ident!("arg{i}", span = Span::mixed_site());
        let option = if last_name(ty) == "Option" {
            first_generic(ty).filter(|t| matches!(t, Type::Reference(_)))
        } else {
            None
        };
        let (held_type, value) = match &option {
            Some(inner) => {
                let (h, _) = holder(inner, &var);
                let Type::Reference(r) = inner else { unreachable!() };
                let value = if last_name(&r.elem) == "Bound" { quote!(#var.as_ref()) } else { quote!(#var.as_deref()) };
                (quote!(::std::option::Option<#h>), value)
            }
            None => holder(ty, &var),
        };
        let fallback = match default {
            Some(d) => quote!(#d),
            None => quote!(unreachable!()),
        };
        let filled = match default {
            Some(_) if option.is_some() => {
                quote!(let mut #var: #held_type = if matches!(taken[#i], ::pyo3::py::Val::Unbound) { ::std::option::Option::None } else { ::pyo3::impl_::argument(&taken[#i], #shown_name)? };)
            }
            Some(_) => {
                quote!(let mut #var: #held_type = if matches!(taken[#i], ::pyo3::py::Val::Unbound) { #fallback } else { ::pyo3::impl_::argument(&taken[#i], #shown_name)? };)
            }
            None => quote!(let mut #var: #held_type = ::pyo3::impl_::argument(&taken[#i], #shown_name)?;),
        };
        reads.extend(filled);
        call.push(value);
    }
    let n = names.len();
    (quote!(let taken = args.bind::<#n>(#shown, [#(#names),*], #required)?; #reads), call)
}

/// The value that a function returns, as the runtime has it.
fn returned(call: Tokens) -> Tokens {
    quote!(::pyo3::impl_::Output::output(#call))
}

#[proc_macro_attribute]
pub fn pyfunction(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut f = parse_macro_input!(item as ItemFn);
    let mut defaults = take_signature(&mut f.attrs);
    let attr: Tokens = attr.into();
    if !attr.is_empty() {
        defaults = signature_in(attr);
    }
    let (name, vis) = (f.sig.ident.clone(), f.vis.clone());
    let shown = name.to_string();
    let (reads, call) = arguments(&f.sig, &defaults, &shown);
    let out = returned(quote!(#name(#(#call),*)));
    quote! {
        #f
        #[doc(hidden)]
        #vis mod #name {
            pub struct Definition;
        }
        #[allow(unused_mut, unreachable_code, unused_variables)]
        impl #name::Definition {
            pub const NAME: &'static str = #shown;
            pub fn call(args: ::pyo3::py::Args) -> ::pyo3::py::R {
                #reads
                #out
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn pyclass(attr: TokenStream, item: TokenStream) -> TokenStream {
    let s = parse_macro_input!(item as ItemStruct);
    let metas = Punctuated::<Meta, Token![,]>::parse_terminated.parse(attr).expect("attributes of a class");
    let mut module = quote!("builtins");
    for m in metas {
        if let Meta::NameValue(nv) = m
            && nv.path.is_ident("module")
        {
            let v = nv.value;
            module = quote!(#v);
        }
    }
    let name = &s.ident;
    let shown = name.to_string();
    quote! {
        #s
        impl ::pyo3::PyClass for #name {
            fn class() -> ::std::rc::Rc<::pyo3::py::Class> {
                thread_local! {
                    static CLASS: ::std::rc::Rc<::pyo3::py::Class> = ::pyo3::impl_::class_with::<#name>(#shown, #module);
                }
                CLASS.with(::std::rc::Rc::clone)
            }
        }
        impl<'py> ::pyo3::IntoPyObject<'py> for #name {
            type Target = #name;
            fn into_val(self) -> ::pyo3::PyResult<::pyo3::py::Val> {
                Ok(::pyo3::impl_::instance(self))
            }
        }
    }
    .into()
}

fn has(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

#[proc_macro_attribute]
pub fn pymethods(_: TokenStream, item: TokenStream) -> TokenStream {
    let mut block = parse_macro_input!(item as ItemImpl);
    let ty = block.self_ty.clone();
    let class = last_name(&ty);
    let (mut arms, mut names, mut getters, mut statics) = (Tokens::new(), vec![], Tokens::new(), Tokens::new());
    let (mut new, mut len, mut iterates) = (quote!(None), quote!(None), false);
    for i in &mut block.items {
        let ImplItem::Fn(f) = i else { continue };
        let defaults = take_signature(&mut f.attrs);
        let kind = ["new", "staticmethod", "getter"].into_iter().find(|k| has(&f.attrs, k));
        f.attrs.retain(|a| !["new", "staticmethod", "getter"].iter().any(|k| a.path().is_ident(k)));
        let name = f.sig.ident.clone();
        let shown = name.to_string();
        let full = if kind == Some("new") { format!("{class}.__new__") } else { format!("{class}.{shown}") };
        let (reads, call) = arguments(&f.sig, &defaults, &full);
        // How the method takes the object.
        let this = match f.sig.inputs.first() {
            Some(FnArg::Receiver(r)) if r.mutability.is_some() => {
                Some(quote!(let mut own = ::pyo3::PyRefMut::<#ty>::of(this)?; let own = &mut *own;))
            }
            Some(FnArg::Receiver(_)) => Some(quote!(let own = ::pyo3::PyRef::<#ty>::of(this)?; let own = &*own;)),
            Some(FnArg::Typed(a)) if matches!(&*a.pat, Pat::Ident(p) if p.ident == "slf") => {
                let t = erased(&a.ty);
                Some(quote!(let own: #t = ::pyo3::impl_::argument(this, "self")?;))
            }
            _ => None,
        };
        let plain = match kind {
            Some("new") => {
                let out = quote!(::pyo3::impl_::IntoResult::into_result(#ty::#name(#(#call),*)));
                new = quote!(Some(|args: ::pyo3::py::Args| -> ::pyo3::py::R<#ty> { #reads #out.map_err(|e| e.0) }));
                continue;
            }
            Some("staticmethod") => {
                let out = returned(quote!(#ty::#name(#(#call),*)));
                statics.extend(quote!((#shown, (|args: ::pyo3::py::Args| -> ::pyo3::py::R { #reads #out }) as fn(::pyo3::py::Args) -> ::pyo3::py::R),));
                continue;
            }
            _ => {
                let out = returned(quote!(#ty::#name(own, #(#call),*)));
                quote!(#this #reads #out)
            }
        };
        match (kind, shown.as_str()) {
            (Some("getter"), _) => {
                getters.extend(quote!(#shown => { let args = ::pyo3::py::Args::default(); Some({ #plain }?) }))
            }
            (_, "__len__") => {
                len = quote!(Some((|| { let own = ::pyo3::PyRef::<#ty>::of(this)?; Ok(own.__len__()) })()))
            }
            _ => {
                iterates |= shown == "__next__";
                names.push(shown.clone());
                arms.extend(quote!(#shown => Some({ #plain }?),));
            }
        }
    }
    quote! {
        #block
        #[allow(unused_mut, unreachable_code, unused_variables)]
        impl ::pyo3::impl_::PyMethods for #ty {
            const METHODS: &'static [&'static str] = &[#(#names),*];
            const ITERATES: bool = #iterates;
            const NEW: Option<fn(::pyo3::py::Args) -> ::pyo3::py::R<#ty>> = #new;
            const STATICS: &'static [(&'static str, fn(::pyo3::py::Args) -> ::pyo3::py::R)] = &[#statics];
            fn call(this: &::pyo3::py::Val, name: &str, args: ::pyo3::py::Args) -> ::pyo3::py::R<Option<::pyo3::py::Val>> {
                Ok(match name { #arms _ => None })
            }
            fn get(this: &::pyo3::py::Val, name: &str) -> ::pyo3::py::R<Option<::pyo3::py::Val>> {
                Ok(match name { #getters _ => None })
            }
            fn len(this: &::pyo3::py::Val) -> Option<::pyo3::py::R<usize>> { #len }
        }
    }
    .into()
}

/// The function fills the module; `module()` gives it to the runtime.
#[proc_macro_attribute]
pub fn pymodule(_: TokenStream, item: TokenStream) -> TokenStream {
    let f = parse_macro_input!(item as ItemFn);
    let name: &Ident = &f.sig.ident;
    let shown = name.to_string();
    quote! {
        #f
        pub fn module() -> ::pyo3::py::Val {
            thread_local! {
                static MODULE: ::pyo3::py::Val = ::pyo3::impl_::module_with(#shown, #name);
            }
            MODULE.with(::pyo3::py::Val::clone)
        }
    }
    .into()
}
