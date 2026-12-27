//! The structure tree of a PDF: the port of `structure.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use pdfdoc::marks::Stream;
use pdfobj::{Dict, File, Id, Object};
use pyext::re;

const MAX_DEPTH: usize = 128;
const MOST_NODES: usize = 100_000;
const MOST_MATHML: usize = 4 * 1024 * 1024;
const UA: &str = "http://www.aiim.org/pdfua/ns/id/";

/// Its place in [`Tree::nodes`].
pub type NodeId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decoration {
    Underline,
    LineThrough,
    Other,
}

/// The attributes that change what is written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attributes {
    pub decoration: Option<Decoration>,
    pub baseline_shift: Option<f64>,
    pub start_indent: Option<f64>,
    pub text_indent: Option<f64>,
    /// 0 for a value that is no whole number.
    pub row_span: Option<i64>,
    pub column_span: Option<i64>,
    /// `col` or `row`.
    pub scope: Option<&'static str>,
    pub language: Option<String>,
}

/// What stands in an element.
#[derive(Clone, Debug, PartialEq)]
pub enum Child {
    Node(NodeId),
    /// Marked content of a page.
    Content {
        page: Option<usize>,
        stream: Stream,
        mcid: i64,
    },
    /// An object of its own, such as an annotation.
    Object {
        page: Option<usize>,
        id: Option<Id>,
    },
}

#[derive(Clone, Debug)]
pub struct Node {
    /// The number of its object, or the way to it.
    pub name: String,
    /// What it is, by the standard names.
    pub role: String,
    /// What it is called in the file.
    pub raw_role: String,
    pub page: Option<usize>,
    pub children: Vec<Child>,
    pub alt: Option<String>,
    pub actual_text: Option<String>,
    pub attributes: Attributes,
    pub mathml: Vec<Vec<u8>>,
    /// How many sections it stands in.
    pub depth: i64,
    pub is_valid: bool,
    /// The elements that it refers to, `None` for what is no element.
    pub references: Vec<Option<NodeId>>,
}

impl Node {
    pub fn child_nodes(&self) -> impl DoubleEndedIterator<Item = NodeId> + '_ {
        self.children.iter().filter_map(|child| if let Child::Node(id) = child { Some(*id) } else { None })
    }

    /// The number of a heading with a number.
    pub fn heading(&self) -> Option<i64> {
        heading(&self.role)
    }
}

/// `H1`, `H2` and so on.
pub fn heading(role: &str) -> Option<i64> {
    let number = role.strip_prefix('H')?;
    let is_number = !number.starts_with('0') && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    is_number.then(|| number.parse().unwrap_or(i64::MAX))
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    /// Each before those inside it, in the order of the file.
    pub nodes: Vec<Node>,
    pub roots: Vec<NodeId>,
    /// The file claims to follow PDF/UA.
    pub declares_ua: bool,
    /// The pages that each node has content on.
    pub pages: Vec<BTreeSet<usize>>,
}

fn name_of(object: &Object) -> String {
    match object {
        Object::Name(name) => String::from_utf8_lossy(name).into_owned(),
        Object::Str(text) => pdfobj::text(text),
        _ => String::new(),
    }
}

fn id_name(id: Id) -> String {
    format!("{}:{}", id.0, id.1)
}

fn reference(object: Option<&Object>) -> Option<Id> {
    if let Some(Object::Ref(id)) = object { Some(*id) } else { None }
}

/// The parts of a list; anything else is a list of one.
fn listed(file: &File, object: Option<&Object>) -> Vec<Object> {
    match object.map(|object| (object, file.resolve(object))) {
        None => Vec::new(),
        Some((_, Object::Array(items))) => items,
        Some((object, _)) => vec![object.clone()],
    }
}

struct Reader<'a> {
    file: &'a File,
    pages: HashMap<Id, usize>,
    roles: Option<Dict>,
    classes: Dict,
    parents: BTreeMap<i64, Object>,
    /// The pages whose content names an element as its owner.
    owners: HashMap<Id, BTreeSet<usize>>,
    seen: HashSet<String>,
    nodes: Vec<Node>,
    /// The objects that each node refers to.
    references: Vec<Vec<Option<Id>>>,
}

#[derive(Clone, Copy)]
struct Place {
    page: Option<usize>,
    depth: usize,
    sections: i64,
}

impl Reader<'_> {
    fn listed(&self, dict: &Dict, key: &str) -> Vec<Object> {
        listed(self.file, dict.raw(key))
    }

    fn string(&self, dict: &Dict, key: &str) -> Option<String> {
        self.file.get(dict, key).map(|value| name_of(&value))
    }

    fn number_tree(&mut self, value: Option<&Object>, visited: &mut HashSet<Id>, depth: usize) {
        let Some(value) = value.filter(|_| depth < MAX_DEPTH) else { return };
        if reference(Some(value)).is_some_and(|id| !visited.insert(id)) {
            return;
        }
        let object = self.file.resolve(value);
        let Object::Dict(node) = &object else { return };
        let numbers = self.listed(node, "Nums");
        for pair in numbers.as_chunks::<2>().0.iter().take(MOST_NODES) {
            if let Object::Int(number) = pair[0] {
                self.parents.insert(number, pair[1].clone());
            }
        }
        for child in self.listed(node, "Kids") {
            self.number_tree(Some(&child), visited, depth + 1);
        }
    }

    /// The owners of the marked content of a page or a form.
    fn parents_of(&self, container: &Dict) -> Option<Vec<Object>> {
        let key = container.raw("StructParents")?.int()?;
        match self.file.resolve(self.parents.get(&key)?) {
            Object::Array(owners) => Some(owners),
            _ => None,
        }
    }

    /// The standard name of an element's role; `None` if the names go round
    /// in a circle.
    fn role(&self, element: &Dict) -> (String, bool) {
        let mut role = self.string(element, "S").unwrap_or_default();
        let mut space = element.raw("NS").cloned();
        let mut visited = HashSet::new();
        for _ in 0..MAX_DEPTH {
            let object = space.as_ref().map(|s| self.file.resolve(s));
            let dict = object.as_ref().and_then(Object::dict);
            let space_name = match (reference(space.as_ref()), dict) {
                (_, None) => String::new(),
                (Some(id), _) => id_name(id),
                (None, Some(dict)) => self.string(dict, "NS").unwrap_or_default(),
            };
            if !visited.insert((space_name, role.clone())) {
                return (role, false);
            }
            let map = match dict {
                Some(dict) => self.file.get_dict(dict, "RoleMapNS"),
                None => self.roles.clone(),
            };
            match map.and_then(|map| self.file.get(&map, &role)) {
                None | Some(Object::Null) => return (role, true),
                Some(Object::Array(target)) if target.len() == 2 => {
                    role = name_of(&target[0]);
                    space = Some(target[1].clone());
                }
                Some(target) => role = name_of(&target),
            }
        }
        (role, false)
    }

    fn attributes(&self, element: &Dict) -> Attributes {
        let mut found = Attributes::default();
        let class = |name: Object| self.classes.raw(std::str::from_utf8(name.name()?).ok()?).cloned();
        let mut sources: Vec<Object> = self.listed(element, "C").into_iter().filter_map(class).collect();
        sources.extend(element.raw("A").cloned());
        for source in sources {
            for attribute in listed(self.file, Some(&source)) {
                let Object::Dict(attribute) = self.file.resolve(&attribute) else { continue };
                let owner = attribute.raw("O").map(name_of).unwrap_or_default();
                for (key, value) in &attribute.0 {
                    found.set(&owner, key, value);
                }
            }
        }
        found
    }

    fn mathml(&self, element: &Dict) -> Vec<Vec<u8>> {
        let Some(Object::Array(files)) = self.file.get(element, "AF") else { return Vec::new() };
        let read = |file: &Object| {
            let object = self.file.resolve(file);
            let specification = object.dict()?;
            let embedded = self.file.get_dict(specification, "EF")?;
            let stream = self.file.get(&embedded, "UF").or_else(|| self.file.get(&embedded, "F"))?;
            let data = self.file.decode(stream.stream()?)?;
            let text = |dict: &Dict, key: &str| self.string(dict, key).map(|text| text.to_lowercase());
            let name = text(specification, "UF").or_else(|| text(specification, "F")).unwrap_or_default();
            let kind = text(stream.dict()?, "Subtype").unwrap_or_default();
            let start = data[..data.len().min(4096)].to_ascii_lowercase();
            let is_math = [".xml", ".mml", ".mathml"].iter().any(|end| name.ends_with(end))
                || kind.contains("mathml")
                || start.windows(4).any(|w| w == b"math");
            (data.len() <= MOST_MATHML && is_math).then_some(data)
        };
        files.iter().filter_map(read).collect()
    }

    /// Whether the content names this element as its owner, if it names one.
    fn is_owned(&self, page: Option<usize>, mcid: i64, owner: &str, stream: Option<&Object>) -> bool {
        let object = stream.map(|stream| self.file.resolve(stream));
        let container = match (&object, page) {
            (Some(object), _) => object.dict(),
            (None, Some(page)) => self.file.pages.get(page).map(|page| &page.dict),
            (None, None) => None,
        };
        let Some(container) = container else { return false };
        let Some(parents) = self.parents_of(container) else { return true };
        let expected = usize::try_from(mcid).ok().and_then(|i| parents.get(i)).and_then(|o| reference(Some(o)));
        expected.is_none_or(|id| id_name(id) == owner)
    }

    /// The page that an element names, or else `outer`.
    fn page_of(&self, dict: &Dict, outer: Option<usize>) -> Option<usize> {
        if dict.has("Pg") {
            return self.pages.get(&reference(dict.raw("Pg"))?).copied();
        }
        outer
    }

    /// Reads an element with everything in it.
    fn node(&mut self, value: &Object, path: String, place: Place) -> Option<NodeId> {
        let id = reference(Some(value));
        let name = id.map_or(path, id_name);
        if self.seen.contains(&name) || place.depth >= MAX_DEPTH || self.nodes.len() >= MOST_NODES {
            return None;
        }
        self.seen.insert(name.clone());
        let Object::Dict(element) = self.file.resolve(value) else { return None };
        let mut page = self.page_of(&element, place.page);
        if let (None, Some(owners)) = (page, id.and_then(|id| self.owners.get(&id)))
            && owners.len() == 1
        {
            page = owners.first().copied();
        }
        let (role, mut is_valid) = self.role(&element);
        let inside = Place { page, depth: place.depth + 1, sections: place.sections + i64::from(role == "Sect") };
        let text = |key: &str| self.string(&element, key);
        let at = self.nodes.len();
        self.nodes.push(Node {
            raw_role: text("S").unwrap_or_default(),
            page,
            children: Vec::new(),
            alt: text("Alt"),
            actual_text: text("ActualText"),
            attributes: self.attributes(&element),
            mathml: self.mathml(&element),
            depth: place.sections,
            is_valid,
            references: Vec::new(),
            role,
            name: name.clone(),
        });
        let ids = self.listed(&element, "Ref").iter().map(|r| reference(Some(r))).collect();
        self.references.push(ids);
        let mut children = Vec::new();
        for (index, child) in self.listed(&element, "K").iter().enumerate() {
            let object = self.file.resolve(child);
            let kind = object.dict().and_then(|d| d.raw("Type")).cloned();
            let is_kind = |name: &str| kind.as_ref().is_some_and(|kind| kind.is_name(name));
            let found = if let Object::Int(mcid) = object {
                is_valid &= self.is_owned(page, mcid, &name, None);
                Some(Child::Content { page, stream: Stream::Page(page), mcid })
            } else if is_kind("OBJR") {
                object
                    .dict()
                    .map(|dict| Child::Object { page: self.page_of(dict, page), id: reference(dict.raw("Obj")) })
            } else if is_kind("MCR") {
                object.dict().and_then(|dict| {
                    let mcid = dict.raw("MCID")?.int()?;
                    let page = self.page_of(dict, page);
                    let stream = dict.raw("Stm");
                    is_valid &= self.is_owned(page, mcid, &name, stream);
                    let stream = reference(stream).map_or(Stream::Page(page), Stream::Object);
                    Some(Child::Content { page, stream, mcid })
                })
            } else if matches!(object, Object::Dict(_)) {
                self.node(child, format!("{name}/{index}"), inside).map(Child::Node)
            } else {
                None
            };
            is_valid &= found.is_some();
            children.extend(found);
        }
        self.nodes[at].children = children;
        self.nodes[at].is_valid = is_valid;
        Some(at)
    }
}

impl Attributes {
    fn set(&mut self, owner: &str, key: &[u8], value: &Object) {
        let whole = || Some(value.int().unwrap_or(0));
        match (owner, key) {
            ("Layout", b"TextDecorationType") => {
                self.decoration = match value {
                    Object::Name(name) if name == b"Underline" => Some(Decoration::Underline),
                    Object::Name(name) if name == b"LineThrough" => Some(Decoration::LineThrough),
                    Object::Null => None,
                    _ => Some(Decoration::Other),
                }
            }
            ("Layout", b"BaselineShift") => self.baseline_shift = value.number().filter(|v| *v != 0.0),
            ("Layout", b"StartIndent") => self.start_indent = value.number(),
            ("Layout", b"TextIndent") => self.text_indent = value.number(),
            ("Table", b"RowSpan") => self.row_span = whole(),
            ("Table", b"ColSpan") => self.column_span = whole(),
            ("Table", b"Scope") => {
                self.scope = match value.name() {
                    Some(b"Column") => Some("col"),
                    Some(b"Row") => Some("row"),
                    _ => None,
                }
            }
            ("Code", b"Language") => {
                let name = name_of(value);
                self.language = Some(name.trim_start_matches('/').to_string()).filter(|name| !name.is_empty());
            }
            _ => {}
        }
    }
}

/// Whether the file's metadata names a part of PDF/UA.
fn declares_ua(file: &File, catalog: &Dict) -> bool {
    let Some(Object::Stream(stream)) = file.get(catalog, "Metadata") else { return false };
    let Some(Ok(metadata)) = file.decode(&stream).map(|data| xml::parse(&data)) else { return false };
    let mut pending = vec![&metadata];
    while let Some(element) = pending.pop() {
        let has_text = || element.children.iter().any(|child| matches!(child, xml::Node::Text(_)));
        if element.is(UA, "part") && has_text() || element.attr_ns(UA, "part").is_some_and(|v| !v.is_empty()) {
            return true;
        }
        pending.extend(element.elements());
    }
    false
}

impl Tree {
    /// `None` if the file has no structure.
    pub fn read(file: &File) -> Option<Self> {
        let catalog = file.get_dict(&file.trailer, "Root")?;
        let Some(Object::Dict(root)) = file.get(&catalog, "StructTreeRoot") else { return None };
        let mut reader = Reader {
            file,
            pages: file.pages.iter().enumerate().filter_map(|(i, page)| Some((page.id?, i))).collect(),
            roles: file.get_dict(&root, "RoleMap"),
            classes: file.get_dict(&root, "ClassMap").unwrap_or_default(),
            parents: BTreeMap::new(),
            owners: HashMap::new(),
            seen: HashSet::new(),
            nodes: Vec::new(),
            references: Vec::new(),
        };
        reader.number_tree(root.raw("ParentTree"), &mut HashSet::new(), 0);
        for (index, page) in file.pages.iter().enumerate() {
            for owner in reader.parents_of(&page.dict).unwrap_or_default() {
                if let Object::Ref(id) = owner {
                    reader.owners.entry(id).or_default().insert(index);
                }
            }
        }
        let start = Place { page: None, depth: 0, sections: 0 };
        let sources = reader.listed(&root, "K");
        let read = |(i, source)| reader.node(source, format!("root/{i}"), start);
        let roots = sources.iter().enumerate().filter_map(read).collect();
        let Reader { mut nodes, references, .. } = reader;
        let by_name: HashMap<&str, NodeId> = nodes.iter().enumerate().map(|(i, n)| (&*n.name, i)).collect();
        let find = |id: &Option<Id>| by_name.get(&*id_name((*id)?)).copied();
        let found: Vec<Vec<Option<NodeId>>> = references.iter().map(|ids| ids.iter().map(find).collect()).collect();
        nodes.iter_mut().zip(found).for_each(|(node, ids)| node.references = ids);
        let mut tree = Self { nodes, roots, declares_ua: declares_ua(file, &catalog), pages: Vec::new() };
        tree.pages = tree.membership();
        Some(tree)
    }

    /// The pages of each node: those of its content, else those of the node
    /// around it, else the one it names.
    fn membership(&self) -> Vec<BTreeSet<usize>> {
        let mut pages: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate().rev() {
            let mut own = BTreeSet::new();
            for child in &node.children {
                match child {
                    Child::Node(id) => own.extend(&pages[*id]),
                    Child::Content { page, .. } | Child::Object { page, .. } => own.extend(page),
                }
            }
            pages[i] = own;
        }
        for root in &self.roots {
            if pages[*root].is_empty() {
                pages[*root].extend(self.nodes[*root].page);
            }
        }
        for (i, node) in self.nodes.iter().enumerate() {
            for child in node.child_nodes() {
                if pages[child].is_empty() {
                    pages[child] = if pages[i].is_empty() {
                        self.nodes[child].page.into_iter().collect()
                    } else {
                        pages[i].clone()
                    };
                }
            }
        }
        pages
    }

    /// Whether text of an early page comes after that of much later ones, in a
    /// tree that has no headings and does not claim to be made with care.
    pub fn is_out_of_order(&self) -> bool {
        let is_heading = |node: &Node| matches!(&*node.role, "H" | "Title") || node.heading().is_some();
        if self.declares_ua || self.nodes.iter().any(is_heading) {
            return false;
        }
        let mut furthest = None;
        for (node, pages) in self.nodes.iter().zip(&self.pages) {
            let (Some(page), 1, "P") = (pages.first(), pages.len(), &*node.role) else { continue };
            if furthest.is_some_and(|f| f > page + 1) {
                return true;
            }
            furthest = furthest.max(Some(*page));
        }
        false
    }

    /// The level of a heading that is only called one in the file.
    pub fn mapped_heading(&self, node: NodeId) -> Option<i64> {
        let pattern = re!(r"(?i)^_?(?:section[ _-]*)?(?:([1-9])?[ _-]*heading|heading[ _-]*([1-9]))\z");
        let found = pattern.captures(&self.nodes[node].raw_role)?;
        let number = found.get(1).or_else(|| found.get(2));
        Some(number.and_then(|n| n.as_str().parse().ok()).unwrap_or(1))
    }
}
