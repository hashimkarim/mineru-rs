//! MathML as LaTeX: the port of `mathml.py`.

use pyext::re;

/// An element of MathML.
#[derive(Clone, Debug, Default)]
pub struct Math {
    /// Without its namespace.
    pub name: String,
    pub attributes: Vec<(String, String)>,
    /// The text before the first element in it.
    pub text: String,
    pub children: Vec<Math>,
}

/// The elements that are understood.
const KNOWN: [&str; 26] = [
    "math",
    "semantics",
    "annotation",
    "annotation-xml",
    "mrow",
    "mstyle",
    "mpadded",
    "mphantom",
    "mi",
    "mn",
    "mo",
    "mtext",
    "mspace",
    "mfrac",
    "msqrt",
    "mroot",
    "msup",
    "msub",
    "msubsup",
    "mover",
    "munder",
    "munderover",
    "mfenced",
    "mtable",
    "mtr",
    "mlabeledtr",
];

fn operator(text: &str) -> Option<&'static str> {
    Some(match text {
        "−" => "-",
        "×" => r"\times ",
        "÷" => r"\div ",
        "·" => r"\cdot ",
        "±" => r"\pm ",
        "∓" => r"\mp ",
        "∞" => r"\infty ",
        "≠" => r"\ne ",
        "≤" => r"\le ",
        "≥" => r"\ge ",
        "≈" => r"\approx ",
        "≡" => r"\equiv ",
        "∈" => r"\in ",
        "∉" => r"\notin ",
        "⊂" => r"\subset ",
        "⊆" => r"\subseteq ",
        "∪" => r"\cup ",
        "∩" => r"\cap ",
        "∑" => r"\sum ",
        "∏" => r"\prod ",
        "∫" => r"\int ",
        "∂" => r"\partial ",
        "√" => r"\sqrt{}",
        "→" => r"\to ",
        "←" => r"\leftarrow ",
        "↔" => r"\leftrightarrow ",
        _ => return None,
    })
}

fn greek(text: &str) -> Option<&'static str> {
    Some(match text {
        "α" => r"\alpha ",
        "β" => r"\beta ",
        "γ" => r"\gamma ",
        "δ" => r"\delta ",
        "ε" => r"\epsilon ",
        "θ" => r"\theta ",
        "λ" => r"\lambda ",
        "μ" => r"\mu ",
        "π" => r"\pi ",
        "σ" => r"\sigma ",
        "φ" => r"\phi ",
        "ω" => r"\omega ",
        "Γ" => r"\Gamma ",
        "Δ" => r"\Delta ",
        "Θ" => r"\Theta ",
        "Λ" => r"\Lambda ",
        "Π" => r"\Pi ",
        "Σ" => r"\Sigma ",
        "Φ" => r"\Phi ",
        "Ω" => r"\Omega ",
        _ => return None,
    })
}

fn escape_token(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str(r"\backslash{}"),
            '#' | '$' | '%' | '&' | '_' | '{' | '}' => out.extend(['\\', c]),
            '^' => out.push_str(r"\^{}"),
            '~' => out.push_str(r"\~{}"),
            _ => out.push(c),
        }
    }
    out
}

/// The content of a `\tag`, without parentheses.
fn tag_content(text: &str) -> String {
    let text = blocks::text::half_width(pyext::strip(text), true);
    let text = text.strip_prefix(['(', '﹙']).map_or(&*text, pyext::strip);
    text.strip_suffix([')', '﹚']).map_or(text, pyext::strip).to_string()
}

/// Word writes the number of a formula as `#(n)` at its end.
fn numbered(latex: &str) -> Option<String> {
    let found = re!(r"\\#\s*\(([^()]*)\)\s*$").captures(latex)?;
    let formula = pyext::rstrip(&latex[..found.get(0)?.start()]);
    let tag = tag_content(&found[1]);
    (!formula.is_empty() && !tag.is_empty()).then(|| format!(r"{formula}\tag{{{tag}}}"))
}

impl Math {
    pub fn from_xml(element: &xml::Element) -> Self {
        let mut text = String::new();
        for node in &element.children {
            match node {
                xml::Node::Text(part) | xml::Node::CData(part) => text.push_str(part),
                _ => break,
            }
        }
        Self {
            name: element.name.to_string(),
            attributes: element.attrs.iter().map(|a| (a.name.to_string(), a.value.clone())).collect(),
            text,
            children: element.elements().map(Self::from_xml).collect(),
        }
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(key, _)| key == name).map(|(_, value)| &**value)
    }

    /// Whether everything in it is understood.
    pub fn is_known(&self) -> bool {
        (KNOWN.contains(&&*self.name) || self.name == "mtd") && self.children.iter().all(Self::is_known)
    }

    fn says_tex(&self) -> bool {
        self.name == "annotation" && self.attribute("encoding").is_some_and(|e| pyext::casefold(e).contains("tex"))
    }

    /// The LaTeX that the program that wrote it put in.
    fn annotation(&self) -> Option<&str> {
        let own = pyext::strip(&self.text);
        if self.says_tex() && !own.is_empty() {
            return Some(own);
        }
        self.children.iter().find_map(Self::annotation)
    }

    fn joined(&self) -> String {
        self.children.iter().map(Self::convert).collect()
    }

    fn convert(&self) -> String {
        let text = pyext::strip(&self.text);
        let part = |i: usize| self.children[i].convert();
        match (&*self.name, self.children.len()) {
            ("semantics", _) => match self.children.first() {
                Some(first) if !matches!(&*first.name, "annotation" | "annotation-xml") => first.convert(),
                _ => String::new(),
            },
            ("math" | "mrow" | "mstyle" | "mpadded" | "mphantom" | "mtd", _) => self.joined(),
            ("mi" | "mn", _) => greek(text).map_or_else(|| escape_token(text), str::to_string),
            ("mo", _) => operator(text).map_or_else(|| escape_token(text), str::to_string),
            ("mtext", _) => format!(r"\text{{{}}}", re!(r"([#$%&_{}])").sub_with(text, |c| format!(r"\{}", &c[1]))),
            ("mspace", _) => r"\,".to_string(),
            ("mfrac", 2..) => format!(r"\frac{{{}}}{{{}}}", part(0), part(1)),
            ("msqrt", _) => format!(r"\sqrt{{{}}}", self.joined()),
            ("mroot", 2..) => format!(r"\sqrt[{}]{{{}}}", part(1), part(0)),
            ("msup", 2..) => format!("{{{}}}^{{{}}}", part(0), part(1)),
            ("msub", 2..) => format!("{{{}}}_{{{}}}", part(0), part(1)),
            ("msubsup", 3..) => format!("{{{}}}_{{{}}}^{{{}}}", part(0), part(1), part(2)),
            ("mover", 2..) => format!(r"\overset{{{}}}{{{}}}", part(1), part(0)),
            ("munder", 2..) => format!(r"\underset{{{}}}{{{}}}", part(1), part(0)),
            ("munderover", 3..) => {
                format!(r"\underset{{{}}}{{\overset{{{}}}{{{}}}}}", part(1), part(2), part(0))
            }
            ("mfenced", _) => {
                let opening = self.attribute("open").unwrap_or("(");
                let closing = self.attribute("close").unwrap_or(")");
                let separator = self.attribute("separators").and_then(|s| s.chars().next()).unwrap_or(',');
                let values: Vec<String> = self.children.iter().map(Self::convert).collect();
                format!(r"\left{opening}{}\right{closing}", values.join(&separator.to_string()))
            }
            ("mtable", _) => {
                let is_row = |child: &&Self| matches!(&*child.name, "mtr" | "mlabeledtr");
                let rows: Vec<String> = self.children.iter().filter(is_row).map(Self::convert).collect();
                if let [row] = &rows[..]
                    && let Some(tagged) = numbered(row)
                {
                    return tagged;
                }
                format!(r"\begin{{matrix}}{}\end{{matrix}}", rows.join(r" \\ "))
            }
            ("mtr" | "mlabeledtr", _) => self.children.iter().map(Self::convert).collect::<Vec<String>>().join(" & "),
            _ if self.says_tex() => text.to_string(),
            _ => Some(self.joined()).filter(|inside| !inside.is_empty()).unwrap_or_else(|| text.to_string()),
        }
    }

    pub fn latex(&self) -> Option<String> {
        if let Some(latex) = self.annotation() {
            return Some(latex.to_string());
        }
        let latex = self.convert();
        let latex = pyext::strip(&latex);
        numbered(latex).or_else(|| Some(latex.to_string()).filter(|latex| !latex.is_empty()))
    }
}

/// A formula without the marks around it that say it is one.
pub fn strip_delimiters(latex: &str) -> &str {
    let mut latex = pyext::strip(latex);
    for _ in 0..4 {
        let pairs = [("$$", "$$"), (r"\[", r"\]"), (r"\(", r"\)"), ("$", "$")];
        let inside = pairs.iter().find_map(|(opening, closing)| {
            let inside = latex.strip_prefix(opening)?.strip_suffix(closing)?;
            (!inside.is_empty()).then(|| pyext::strip(inside))
        });
        let Some(inside) = inside.filter(|inside| *inside != latex) else { break };
        latex = inside;
    }
    latex
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latex(markup: &str) -> Option<String> {
        Math::from_xml(&xml::parse(markup.as_bytes()).unwrap()).latex()
    }

    #[test]
    fn mathml() {
        let fraction = "<math><mfrac><mi>α</mi><msup><mi>x</mi><mn>2</mn></msup></mfrac><mo>≤</mo><mn>1</mn></math>";
        assert_eq!(latex(fraction).unwrap(), r"\frac{\alpha }{{x}^{2}}\le 1");
        let table =
            "<math><mtable><mtr><mtd><mi>x</mi><mo>#</mo><mo>(</mo><mn>3</mn><mo>)</mo></mtd></mtr></mtable></math>";
        assert_eq!(latex(table).unwrap(), r"x\tag{3}");
        let annotated = r#"<math><semantics><mi>x</mi><annotation encoding="application/x-tex"> y </annotation></semantics></math>"#;
        assert_eq!(latex(annotated).unwrap(), "y");
        assert_eq!(strip_delimiters(r"$$ \(a\) $$"), "a");
    }
}
