//! What each command of LaTeX is in MathML.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The code of the character that a command stands for.
pub fn symbol(name: &str) -> Option<&'static str> {
    static SYMBOLS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
        let lines = include_str!("data/symbols.txt").lines().filter(|line| !line.starts_with("# "));
        lines.filter_map(|line| line.rsplit_once(' ')).collect()
    });
    SYMBOLS.get(name).copied()
}

pub const MATRICES: &[&str] = &[
    r"\matrix",
    r"\matrix*",
    r"\pmatrix",
    r"\pmatrix*",
    r"\bmatrix",
    r"\bmatrix*",
    r"\Bmatrix",
    r"\Bmatrix*",
    r"\vmatrix",
    r"\vmatrix*",
    r"\Vmatrix",
    r"\Vmatrix*",
    r"\array",
    r"\substack",
    r"\cases",
    r"\displaylines",
    r"\eqalign",
    r"\eqalignno",
    r"\smallmatrix",
    r"\split",
    r"\align",
    r"\align*",
];

/// Commands that start with `\math` and choose no font.
pub const NOT_FONTS: &[&str] = &[
    r"\mathring",
    r"\mathbin",
    r"\mathchoice",
    r"\mathclose",
    r"\mathinner",
    r"\mathop",
    r"\mathopen",
    r"\mathord",
    r"\mathpunct",
    r"\mathrel",
    r"\mathstrut",
];

pub fn has_two_parameters(name: &str) -> bool {
    matches!(
        name,
        r"\binom"
            | r"\cfrac"
            | r"\dbinom"
            | r"\dfrac"
            | r"\frac"
            | r"\overset"
            | r"\stackrel"
            | r"\tbinom"
            | r"\tfrac"
            | r"\underset"
    )
}

pub fn has_one_parameter(name: &str) -> bool {
    let is_font = name.starts_with(r"\math") && !NOT_FONTS.contains(&name);
    is_font
        || accent(name).is_some()
        || matches!(
            name,
            r"\bcancel"
                | r"\Bbb"
                | r"\bm"
                | r"\bold"
                | r"\bra"
                | r"\braket"
                | r"\boldsymbol"
                | r"\boxed"
                | r"\cancel"
                | r"\hphantom"
                | r"\ket"
                | r"\mathbin"
                | r"\mathclose"
                | r"\mathinner"
                | r"\mathop"
                | r"\mathopen"
                | r"\mathord"
                | r"\mathpunct"
                | r"\mathrel"
                | r"\mit"
                | r"\mod"
                | r"\oldstyle"
                | r"\phantom"
                | r"\pmb"
                | r"\unicode"
                | r"\pmod"
                | r"\pod"
                | r"\scr"
                | r"\shoveleft"
                | r"\shoveright"
                | r"\sout"
                | r"\tt"
                | r"\vcenter"
                | r"\vphantom"
                | r"\xcancel"
        )
}

/// Commands whose only argument is text, which is one token.
pub fn has_text(name: &str) -> bool {
    big(name).is_some()
        || matches!(
            name,
            r"\clap"
                | r"\emph"
                | r"\fbox"
                | r"\hbox"
                | r"\llap"
                | r"\mbox"
                | r"\middle"
                | r"\rlap"
                | r"\tag"
                | r"\tag*"
                | r"\text"
                | r"\textbf"
                | r"\textit"
                | r"\textmd"
                | r"\textnormal"
                | r"\textrm"
                | r"\textsf"
                | r"\texttt"
                | r"\textup"
                | r"\verb"
        )
}

/// The arrow of a command that puts text on or under it.
pub fn arrow(name: &str) -> Option<&'static str> {
    Some(match name {
        r"\xleftarrow" => "&#x2190;",
        r"\xleftharpoondown" => "&#x21BD;",
        r"\xleftharpoonup" => "&#x21BC;",
        r"\xleftrightarrow" => "&#x2194;",
        r"\xleftrightharpoons" => "&#x21CB;",
        r"\xlongequal" => "&#x003D;",
        r"\xmapsto" => "&#x21A6;",
        r"\xrightarrow" => "&#x2192;",
        r"\xrightharpoondown" => "&#x21C1;",
        r"\xrightharpoonup" => "&#x21C0;",
        r"\xrightleftharpoons" => "&#x21CC;",
        r"\xtofrom" => "&#x21C4;",
        r"\xtwoheadleftarrow" => "&#x219E;",
        r"\xtwoheadrightarrow" => "&#x21A0;",
        r"\xhookleftarrow" => "&#x21A9;",
        r"\xhookrightarrow" => "&#x21AA;",
        r"\xLeftarrow" => "&#x21D0;",
        r"\xRightarrow" => "&#x21D2;",
        r"\xLeftrightarrow" => "&#x21D4;",
        _ => return None,
    })
}

pub fn is_function(name: &str) -> bool {
    const FUNCTIONS: &str = " arccos arcctg arcsin arctan arctg ch cos cosh cosec cot cotg coth csc ctg cth deg dim exp hom ker ln lg \
        log sec sh sin sinh tan tanh tg th ";
    name.strip_prefix('\\').is_some_and(|name| FUNCTIONS.contains(&format!(" {name} ")))
}

/// Functions that may have limits above and below them.
pub fn is_limit(name: &str) -> bool {
    matches!(name, r"\lim" | r"\sup" | r"\inf" | r"\max" | r"\min")
}

/// The text of functions with limits that is not their name.
pub fn limit_text(name: &str) -> Option<&'static str> {
    Some(match name {
        r"\argmax" => "arg&#x02009;max",
        r"\argmin" => "arg&#x02009;min",
        r"\det" => "det",
        r"\gcd" => "gcd",
        r"\injlim" | r"\varinjlim" => "inj&#x02006;lim",
        r"\intop" => "&#x0222B;",
        r"\liminf" | r"\varliminf" => "lim&#x02006;inf",
        r"\limsup" | r"\varlimsup" => "lim&#x02006;sup",
        r"\plim" => "plim",
        r"\Pr" => "Pr",
        r"\projlim" | r"\varprojlim" => "proj&#x02006;lim",
        _ => return None,
    })
}

pub fn is_operator(token: &str) -> bool {
    matches!(
        token,
        "+" | "-"
            | "*"
            | "/"
            | "("
            | ")"
            | "="
            | ","
            | "?"
            | "["
            | "]"
            | "|"
            | r"\|"
            | "!"
            | r"\{"
            | r"\}"
            | ">"
            | "<"
            | "."
            | r"\ast"
            | r"\bigotimes"
            | r"\cdot"
            | r"\centerdot"
            | r"\div"
            | r"\dots"
            | r"\dotsc"
            | r"\dotso"
            | r"\gt"
            | r"\ldotp"
            | r"\lt"
            | r"\lvert"
            | r"\lVert"
            | r"\lvertneqq"
            | r"\ngeqq"
            | r"\omicron"
            | r"\rvert"
            | r"\rVert"
            | r"\S"
            | r"\smallfrown"
            | r"\smallint"
            | r"\smallsmile"
            | r"\surd"
            | r"\times"
            | r"\varsubsetneqq"
            | r"\varsupsetneqq"
    )
}

/// The `mathvariant` of each kind of element.
#[derive(Clone, Copy)]
pub struct Font {
    pub letters: Option<&'static str>,
    pub text: Option<&'static str>,
    pub fences: Option<&'static str>,
    /// Numbers and operators.
    pub others: Option<&'static str>,
}

impl Font {
    /// For all but fences.
    fn all(name: &'static str) -> Font {
        Font { letters: Some(name), text: Some(name), fences: None, others: Some(name) }
    }

    fn letters(name: &'static str) -> Font {
        Font { letters: Some(name), text: None, fences: None, others: None }
    }
}

/// The font of the argument of a command.
pub fn local_font(name: &str) -> Option<Font> {
    Some(match name {
        r"\Bbb" | r"\mathbb" => Font::all("double-struck"),
        r"\bm" => Font::all("bold-italic"),
        r"\bold" | r"\mathbf" | r"\pmb" => Font::all("bold"),
        r"\boldsymbol" => Font { letters: Some("bold-italic"), text: None, fences: Some("bold"), others: Some("bold") },
        r"\mathcal" | r"\mathscr" | r"\scr" => Font::all("script"),
        r"\mathfrak" => Font::all("fraktur"),
        r"\mathit" => Font::all("italic"),
        r"\mathrm" | r"\mathnormal" => Font::letters("normal"),
        r"\mathsf" => Font::letters("sans-serif"),
        r"\mathsfit" => Font::letters("sans-serif-italic"),
        r"\mathtt" | r"\tt" => Font::all("monospace"),
        r"\mit" => Font { letters: None, ..Font::all("italic") },
        r"\oldstyle" => Font::all("normal"),
        _ => return None,
    })
}

/// The font of all that follows a command.
pub fn global_font(name: &str) -> Option<Font> {
    Some(match name {
        r"\rm" => Font::letters("normal"),
        r"\bf" => Font::letters("bold"),
        r"\it" => Font::letters("italic"),
        r"\sf" => Font::letters("sans-serif"),
        r"\tt" => Font::letters("monospace"),
        r"\cal" => Font::all("script"),
        r"\frak" => Font::all("fraktur"),
        _ => return None,
    })
}

/// An element and its attributes.
type Form = (&'static str, Vec<(&'static str, &'static str)>);

/// The mark that a command puts on or under its argument.
pub fn accent(name: &str) -> Option<Form> {
    let (text, attrs): (_, &[_]) = match name {
        r"\acute" => ("&#x000B4;", &[]),
        r"\bar" => ("&#x000AF;", &[("stretchy", "true")]),
        r"\breve" => ("&#x002D8;", &[]),
        r"\check" => ("&#x002C7;", &[]),
        r"\dot" => ("&#x002D9;", &[]),
        r"\ddot" => ("&#x000A8;", &[]),
        r"\dddot" => ("&#x020DB;", &[]),
        r"\ddddot" => ("&#x020DC;", &[]),
        r"\grave" => ("&#x00060;", &[]),
        r"\hat" | r"\widehat" => ("&#x0005E;", &[]),
        r"\mathring" => ("&#x002DA;", &[]),
        r"\overbrace" => ("&#x23DE;", &[]),
        r"\overbracket" => ("&#x23B4;", &[("stretchy", "true")]),
        r"\overleftarrow" | r"\underleftarrow" => ("&#x02190;", &[]),
        r"\overleftrightarrow" | r"\underleftrightarrow" => ("&#x02194;", &[]),
        r"\overline" | r"\underline" => ("&#x02015;", &[("accent", "true")]),
        r"\overparen" => ("&#x023DC;", &[]),
        r"\overrightarrow" | r"\underrightarrow" => ("&#x02192;", &[]),
        r"\tilde" => ("&#x0007E;", &[("stretchy", "false")]),
        r"\underbar" => ("&#x02015;", &[("stretchy", "true"), ("accent", "true")]),
        r"\underbrace" => ("&#x23DF;", &[]),
        r"\underbracket" => ("&#x23B5;", &[("stretchy", "true")]),
        r"\underparen" => ("&#x023DD;", &[]),
        r"\vec" => ("&#x02192;", &[("stretchy", "true")]),
        r"\widecheck" => ("&#x002C7;", &[("stretchy", "true")]),
        r"\widetilde" => ("&#x0007E;", &[]),
        _ => return None,
    };
    Some((text, attrs.to_vec()))
}

/// The sizes of `\big` and its like, also with `l`, `m` or `r`.
fn big(name: &str) -> Option<Vec<(&'static str, &'static str)>> {
    let size = |name| {
        Some(match name {
            r"\Bigg" => "2.470em",
            r"\bigg" => "2.047em",
            r"\Big" => "1.623em",
            r"\big" => "1.2em",
            _ => return None,
        })
    };
    let sizes = |size| [("minsize", size), ("maxsize", size)];
    if let Some(size) = size(name) {
        return Some(sizes(size).to_vec());
    }
    let size = size(name.strip_suffix(['l', 'm', 'r'])?)?;
    Some([[("stretchy", "true"), ("fence", "true")], sizes(size)].concat())
}

/// Commands that change the size or the style of all that follows.
pub fn style(name: &str) -> Option<Vec<(&'static str, &'static str)>> {
    let size = |size| Some(vec![("mathsize", size)]);
    let style = |is_display, level| Some(vec![("displaystyle", is_display), ("scriptlevel", level)]);
    match name {
        r"\Huge" => size("2.49em"),
        r"\huge" => size("2.07em"),
        r"\LARGE" => size("1.73em"),
        r"\Large" => size("1.44em"),
        r"\large" => size("1.2em"),
        r"\footnotesize" | r"\small" => size("0.85em"),
        r"\normalsize" => size("1em"),
        r"\scriptsize" => size("0.7em"),
        r"\tiny" => size("0.5em"),
        r"\Tiny" => size("0.6em"),
        r"\displaystyle" => style("true", "0"),
        r"\textstyle" => style("false", "0"),
        r"\scriptstyle" => style("false", "1"),
        r"\scriptscriptstyle" => style("false", "2"),
        _ => None,
    }
}

/// The element that a command becomes.
pub fn form(name: &str) -> Option<Form> {
    if let Some(attrs) = big(name) {
        return Some(("mo", attrs));
    }
    if let Some(attrs) = style(name) {
        return Some(("mstyle", attrs));
    }
    if accent(name).is_some() {
        let tag = if name.starts_with(r"\under") { "munder" } else { "mover" };
        return Some((tag, if name == r"\hat" { vec![("accent", "true")] } else { Vec::new() }));
    }
    if arrow(name).is_some() {
        return Some(("mover", Vec::new()));
    }
    if is_limit(name) {
        return Some(("mo", Vec::new()));
    }
    let (tag, attrs): (_, &[_]) = match name {
        r"\displaylines" => ("mtable", &[("rowspacing", "0.5em"), ("columnspacing", "1em"), ("displaystyle", "true")]),
        r"\eqalign" | r"\eqalignno" => ("mtable", &[("displaystyle", "true"), ("columnspacing", "0em")]),
        r"\smallmatrix" => ("mtable", &[("rowspacing", "0.1em"), ("columnspacing", "0.2778em")]),
        r"\split" => ("mtable", &[("displaystyle", "true"), ("columnspacing", "0em"), ("rowspacing", "3pt")]),
        r"\align" | r"\align*" => ("mtable", &[("displaystyle", "true"), ("rowspacing", "3pt")]),
        name if MATRICES.contains(&name) => ("mtable", &[]),
        "_" => ("msub", &[]),
        "^" => ("msup", &[]),
        "_^" => ("msubsup", &[]),
        r"\binom" | r"\dbinom" | r"\tbinom" => ("mfrac", &[("linethickness", "0")]),
        r"\cfrac" | r"\dfrac" | r"\frac" | r"\genfrac" | r"\tfrac" => ("mfrac", &[]),
        r"\limits" => ("munderover", &[]),
        r"\overset" | r"\stackrel" => ("mover", &[]),
        r"\underset" => ("munder", &[]),
        r"\:" | r"\>" => ("mspace", &[("width", "0.222em")]),
        r"\," => ("mspace", &[("width", "0.167em")]),
        r"\\" => ("mspace", &[("linebreak", "newline")]),
        r"\enspace" | r"\Space" => ("mspace", &[("width", "0.5em")]),
        r"\!" | r"\negthinspace" => ("mspace", &[("width", "negativethinmathspace")]),
        r"\hskip" | r"\hspace" | r"\kern" | r"\mkern" | r"\mskip" | r"\mspace" => ("mspace", &[]),
        r"\negmedspace" => ("mspace", &[("width", "negativemediummathspace")]),
        r"\negthickspace" => ("mspace", &[("width", "negativethickmathspace")]),
        r"\thickspace" => ("mspace", &[("width", "thickmathspace")]),
        r"\thinspace" => ("mspace", &[("width", "thinmathspace")]),
        r"\qquad" => ("mspace", &[("width", "2em")]),
        r"\quad" => ("mspace", &[("width", "1em")]),
        r"\;" => ("mspace", &[("width", "0.278em")]),
        r"\clap" | r"\mathclap" => ("mpadded", &[("lspace", "-0.5width"), ("width", "0px")]),
        r"\llap" | r"\mathllap" => ("mpadded", &[("lspace", "-1width"), ("width", "0px")]),
        r"\rlap" | r"\mathrlap" => ("mpadded", &[("width", "0px")]),
        r"\shoveleft" => ("mpadded", &[("lspace", "0")]),
        r"\shoveright" => ("mpadded", &[("lspace", "0"), ("width", "0")]),
        r"\bcancel" => ("menclose", &[("notation", "downdiagonalstrike")]),
        r"\boxed" | r"\fbox" => ("menclose", &[("notation", "box")]),
        r"\cancel" => ("menclose", &[("notation", "updiagonalstrike")]),
        r"\sout" => ("menclose", &[("notation", "horizontalstrike")]),
        r"\xcancel" => ("menclose", &[("notation", "updiagonalstrike downdiagonalstrike")]),
        r"\left" => ("mo", &[("stretchy", "true"), ("fence", "true"), ("form", "prefix")]),
        r"\middle" => ("mo", &[("stretchy", "true"), ("fence", "true"), ("lspace", "0.05em"), ("rspace", "0.05em")]),
        r"\right" => ("mo", &[("stretchy", "true"), ("fence", "true"), ("form", "postfix")]),
        r"\color" => ("mstyle", &[]),
        r"\colorbox" | r"\fcolorbox" | r"\smash" | r"\lower" | r"\mathinner" | r"\moveleft" | r"\moveright"
        | r"\raise" | r"\vcenter" => ("mpadded", &[]),
        r"\sqrt" => ("msqrt", &[]),
        r"\root" => ("mroot", &[]),
        r"\emph" | r"\textit" => ("mtext", &[("mathvariant", "italic")]),
        r"\textbf" => ("mtext", &[("mathvariant", "bold")]),
        r"\textsf" => ("mtext", &[("mathvariant", "sans-serif")]),
        r"\texttt" | r"\verb" => ("mtext", &[("mathvariant", "monospace")]),
        r"\text" | r"\textmd" | r"\textnormal" | r"\textrm" | r"\tag" | r"\tag*" | r"\textup" | r"\hbox" | r"\mbox" => {
            ("mtext", &[])
        }
        r"\hphantom" | r"\phantom" | r"\vphantom" => ("mphantom", &[]),
        r"\mathbin" => ("mo", &[("lspace", "0.22em"), ("rspace", "0.22em")]),
        r"\mathclose" | r"\mathopen" => ("mo", &[("stretchy", "false"), ("lspace", "0em"), ("rspace", "0em")]),
        r"\mathop" | r"\mathrel" | r"\bmod" => ("mo", &[]),
        r"\mathpunct" => ("mo", &[("separator", "true"), ("lspace", "0em"), ("rspace", "0.17em")]),
        r"\mathord" | r"\mod" | r"\pmod" | r"\pod" => ("mi", &[]),
        r"\href" | r"\bra" | r"\braket" | r"\ket" | r"\sideset" | r"\skew" => ("mrow", &[]),
        _ => return None,
    };
    Some((tag, attrs.to_vec()))
}
