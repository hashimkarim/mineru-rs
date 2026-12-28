//! The tree of an HTML file.

use markup::tree::{Id, Kind, Tree};
use serde_json::{Value, json};

pub fn lines(path: &str) -> Vec<Value> {
    fn add(tree: &Tree, id: Id, depth: usize, out: &mut Vec<Value>) {
        out.push(match tree.kind(id) {
            Kind::Element(tag) => {
                let attrs: Vec<_> = tag.attrs.iter().map(|(name, value)| [&**name, value]).collect();
                json!([depth, &*tag.full, attrs, tree.text(id), tree.tail(id)])
            }
            Kind::Comment(text) => json!([depth, "!", text, tree.tail(id)]),
            _ => unreachable!("not in HTML"),
        });
        tree.nodes(id).for_each(|child| add(tree, child, depth + 1, out));
    }
    let data = std::fs::read(path).expect("a file");
    let Some((tree, root)) = markup::html::parse(&data, None) else { return vec![json!("nothing")] };
    let mut out = Vec::new();
    add(&tree, root, 0, &mut out);
    out
}
