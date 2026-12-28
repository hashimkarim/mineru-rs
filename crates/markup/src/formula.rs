//! Formulas in HTML: as LaTeX that comes with them, or as MathML.

use mathml::{Math, strip_delimiters};

use crate::tree::{Id, Tree};

/// A formula as LaTeX.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    pub latex: String,
    /// It has a line of its own.
    pub is_block: bool,
}

/// The words of an attribute in lower case.
pub fn words(tree: &Tree, id: Id, name: &str) -> Vec<String> {
    pyext::split_ws(&pyext::casefold(tree.attr(id, name).unwrap_or_default())).map(str::to_string).collect()
}

pub fn is_tex_script(tree: &Tree, id: Id) -> bool {
    let kind = pyext::strip(tree.attr(id, "type").unwrap_or_default());
    tree.name(id) == "script" && pyext::re!(r"(?i)^math/(?:tex|latex)(?:\s*;\s*mode\s*=\s*display)?\Z").is_match(kind)
}

fn is_block(tree: &Tree, id: Id) -> Option<bool> {
    let folded = |name: &str| pyext::casefold(pyext::strip(tree.attr(id, name).unwrap_or_default()));
    let names = ["display", "katex-display", "math-display", "mathjax-display", "docvortex-math--block"];
    match folded("data-formula-display").as_str() {
        "inline" => return Some(false),
        "block" => return Some(true),
        _ => {}
    }
    let is_block = folded("display") == "block" || words(tree, id, "class").iter().any(|w| names.contains(&w.as_str()));
    is_block.then_some(true)
}

/// The LaTeX of a formula, from the first of its sources that has any.
pub fn read(tree: &Tree, id: Id) -> Option<Formula> {
    let block = is_block(tree, id).unwrap_or(false);
    let cleaned = |text: &str| Some(strip_delimiters(text).to_string()).filter(|latex| !latex.is_empty());
    let attr = |id: Id, name: &str| cleaned(tree.attr(id, name)?);
    let formula = |latex: String| Some(Formula { latex, is_block: block });
    let is_annotation = |id: &Id| {
        const TEX: [&str; 5] =
            ["application/tex", "application/x-latex", "application/x-tex", "text/latex", "text/tex"];
        let encoding = pyext::casefold(pyext::strip(tree.attr(*id, "encoding").unwrap_or_default()));
        tree.name(*id) == "annotation" && TEX.contains(&encoding.as_str())
    };
    if let Some(latex) = tree.all(id).find_map(|id| attr(id, "data-docvortex-latex")) {
        return formula(latex);
    }
    if let Some(latex) = tree.all(id).filter(is_annotation).find_map(|id| cleaned(&tree.full_text(id))) {
        return formula(latex);
    }
    let scripts: Vec<Id> = tree.all(id).filter(|id| is_tex_script(tree, *id)).collect();
    if let Some(latex) = scripts.iter().find_map(|id| cleaned(&tree.full_text(*id))) {
        let first = scripts.first().and_then(|id| tree.attr(*id, "type")).unwrap_or_default();
        let is_display = pyext::re!(r"\s+").sub("", &pyext::casefold(first)).contains("mode=display");
        return Some(Formula { latex, is_block: block || is_display });
    }
    if let Some(latex) = tree.all(id).find_map(|id| attr(id, "data-tex").or_else(|| attr(id, "data-expr"))) {
        return formula(latex);
    }
    if words(tree, id, "class").iter().any(|word| word == "docvortex-math")
        && let Some(latex) = cleaned(&tree.full_text(id))
    {
        return formula(latex);
    }
    let formulas: Vec<Id> = tree.all(id).filter(|id| tree.name(*id) == "math").collect();
    if let Some(latex) = formulas.iter().find_map(|id| attr(*id, "alttext")) {
        return formula(latex);
    }
    let math = *formulas.first()?;
    let latex = is_understood(tree, math).then(|| mathml(tree, math).latex())??;
    Some(Formula { latex: cleaned(&latex)?, is_block: is_block(tree, math).unwrap_or(block) })
}

fn mathml(tree: &Tree, id: Id) -> Math {
    Math {
        name: tree.name(id).into(),
        attributes: tree.attrs(id).iter().map(|(name, value)| (name.to_string(), value.clone())).collect(),
        text: tree.text(id).into(),
        children: tree.children(id).map(|child| mathml(tree, child)).collect(),
    }
}

/// Whether all elements are known and have as many parts as they need.
fn is_understood(tree: &Tree, math: Id) -> bool {
    tree.all(math).all(|id| {
        let count = tree.children(id).count();
        match tree.name(id) {
            "mfrac" | "mover" | "mroot" | "msub" | "msup" | "munder" => count == 2,
            "msubsup" | "munderover" => count == 3,
            "mi" | "mn" | "mo" | "mspace" | "mtext" => count == 0,
            "semantics" => {
                let first = tree.children(id).next();
                first.is_some_and(|first| !["annotation", "annotation-xml"].contains(&tree.name(first)))
            }
            "annotation" | "annotation-xml" | "math" | "mfenced" | "mlabeledtr" | "mpadded" | "mphantom" | "mrow"
            | "msqrt" | "mstyle" | "mtable" | "mtd" | "mtr" => true,
            _ => false,
        }
    })
}
