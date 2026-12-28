//! The formulas of RTF files, which are those of Word in other clothes: the
//! port of `math.py`.

use std::rc::Rc;

use codec::CodePage;
use xml::tree::Tree;
use xml::{Attr, Element, Node};

use super::lexer::{Halves, Lexer, Skip, Token, byte, skipped_after};
use crate::Result;

/// The elements that have a control word: an `m` and the name.
const NAMES: &str = "acc accPr aln alnScr argPr argSz bar barPr baseJc begChr borderBox borderBoxPr box boxPr brk \
    brkBin brkBinSub cGp cGpRule chr count cSp ctrlPr d defJc deg degHide den diff dispDef dPr e endChr eqArr eqArrPr \
    f fName fPr func funcPr groupChr groupChrPr grow hideBot hideLeft hideRight hideTop interSp intLim intraSp jc lim \
    limLoc limLow limLowPr limUpp limUppPr lit lMargin m mathFont mathPr maxDist mc mcJc mcPr mcs mPr mr nary naryLim \
    naryPr noBreak nor num objDist oMath oMathPara oMathParaPr opEmu phant phantPr plcHide pos postSp preSp r rad \
    radPr rMargin rPr rSp rSpRule scr sepChr show shp smallFrac sPre sPrePr sSub sSubPr sSubSup sSubSupPr sSup sSupPr \
    strikeBLTR strikeH strikeTLBR strikeV sty sub subHide sup supHide t transp type vertJc wrapIndent wrapRight \
    zeroAsc zeroDesc zeroWid";

const PROPERTIES: [&str; 17] = [
    "baseJc", "begChr", "chr", "degHide", "endChr", "grow", "jc", "limLoc", "nor", "pos", "scr", "sepChr", "show",
    "sty", "subHide", "supHide", "type",
];

fn element_name(word: &str) -> Option<&'static str> {
    let name = word.strip_prefix('m')?;
    NAMES.split_whitespace().find(|known| known.eq_ignore_ascii_case(name))
}

#[derive(Default)]
struct Group {
    name: Option<&'static str>,
    text: String,
    words: Vec<(&'static str, Option<i32>)>,
    children: Vec<Group>,
}

fn read(data: &[u8], page: CodePage) -> Result<Group> {
    let mut root = Group::default();
    // The groups that are open around the current one.
    let mut around: Vec<Group> = Vec::new();
    let mut group = Group::default();
    std::mem::swap(&mut root, &mut group);
    let mut after_number = 1;
    let mut skip = Skip(0);
    let mut halves = Halves::default();
    for token in Lexer::new(data) {
        match token {
            Token::Open => around.push(std::mem::take(&mut group)),
            Token::Close => {
                if let Some(mut outer) = around.pop() {
                    outer.children.push(std::mem::take(&mut group));
                    group = outer;
                }
            }
            Token::Word(name, number) if name == "uc" => after_number = skipped_after(number),
            Token::Word(name, number) if name == "u" => {
                if let Some(value) = number {
                    group.text += &halves.replace(value);
                }
                skip.0 = after_number;
            }
            Token::Word(name, number) => match (element_name(&name), group.name) {
                (Some(name), None) if !around.is_empty() => group.name = Some(name),
                (Some(name), _) => group.words.push((name, number)),
                (None, _) => {}
            },
            Token::Hex(value) => {
                if !skip.one() {
                    group.text += &page.decode_lossy(&[byte(value)?]);
                }
            }
            Token::Text(data) => group.text += &page.decode_lossy(&skip.text(data)),
            Token::Symbol(_) | Token::Binary(_) => {}
        }
    }
    group.text += halves.finish();
    while let Some(mut outer) = around.pop() {
        outer.children.push(group);
        group = outer;
    }
    Ok(group)
}

/// Whether XML can hold a text.
fn is_xml(text: &str) -> bool {
    !text.contains(|c: char| c < ' ' && !"\t\n\r".contains(c) || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

struct Builder {
    ns: Rc<str>,
}

impl Builder {
    fn element(&self, name: &str) -> Element {
        Element::new(&self.ns, name)
    }

    fn text(&self, name: &str, text: &str) -> Option<Node> {
        let mut out = self.element(name);
        out.children.push(Node::Text(text.to_string()));
        is_xml(text).then_some(Node::Element(out))
    }

    fn set(&self, element: &mut Element, value: String) -> Option<()> {
        let is_good = is_xml(&value);
        element.attrs.push(Attr { ns: Some(self.ns.clone()), name: "val".into(), value });
        is_good.then_some(())
    }

    /// The element of a group. `None` if XML cannot hold it.
    fn build(&self, group: &Group, name: &str) -> Option<Element> {
        let mut out = self.element(name);
        if name == "r" {
            let mut properties = self.element("rPr");
            for (name, number) in &group.words {
                let value = match (*name, *number) {
                    ("scr", Some(number)) => {
                        let scripts = ["roman", "script", "fraktur", "double-struck", "sans-serif", "monospace"];
                        let known = usize::try_from(number).ok().and_then(|i| scripts.get(i));
                        known.map_or_else(|| number.to_string(), ToString::to_string)
                    }
                    ("sty" | "nor", number) => number.unwrap_or(1).to_string(),
                    _ => continue,
                };
                let mut property = self.element(name);
                self.set(&mut property, value)?;
                properties.children.push(Node::Element(property));
            }
            if !properties.children.is_empty() {
                out.children.push(Node::Element(properties));
            }
            if !group.text.is_empty() {
                out.children.push(self.text("t", &group.text)?);
            }
        } else if PROPERTIES.contains(&name) {
            let value = pyext::strip(&group.text);
            let number = || group.words.last().map_or(1, |(_, number)| number.unwrap_or(0)).to_string();
            self.set(&mut out, if value.is_empty() { number() } else { value.to_string() })?;
        } else if !group.text.is_empty() {
            let mut run = self.element("r");
            run.children.push(self.text("t", &group.text)?);
            out.children.push(Node::Element(run));
        }
        for child in &group.children {
            if let Some(name) = child.name {
                out.children.push(Node::Element(self.build(child, name)?));
            }
        }
        Some(out)
    }
}

/// The groups for an element, with those inside others.
fn find<'a>(group: &'a Group, name: &str, out: &mut Vec<&'a Group>) {
    if group.name == Some(name) {
        out.push(group);
    }
    group.children.iter().for_each(|child| find(child, name, out));
}

/// The formulas of a group as LaTeX, and whether they stand by themselves.
/// `None` if one is not understood.
pub fn formulas(data: &[u8], page: CodePage) -> Option<(Vec<String>, bool)> {
    let root = read(data, page).ok()?;
    let mut paragraphs = Vec::new();
    find(&root, "oMathPara", &mut paragraphs);
    let is_display = !paragraphs.is_empty();
    let mut found = Vec::new();
    for group in if is_display { paragraphs } else { vec![&root] } {
        find(group, "oMath", &mut found);
    }
    let builder = Builder { ns: equations::OMML.into() };
    let mut out = Vec::new();
    for group in found {
        let tree = Tree::from(builder.build(group, "oMath")?);
        let latex = equations::checked_omml(tree.root())?;
        if !latex.is_empty() {
            out.push(latex);
        }
    }
    Some((out, is_display))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_fraction() {
        let data = br"{\mmath{\*\moMath{\mr\mscr0 x=}{\mf{\mnum{\mr a}}{\mden{\mr b\'b1}}}}}";
        let found = formulas(data, CodePage::WESTERN).unwrap();
        assert_eq!(found, (vec![r"x=\frac{a}{b\pm }".to_string()], false));
        assert!(formulas(br"{\mmath{\*\moMath{\mr\u1?}}}", CodePage::WESTERN).is_none());
    }
}
