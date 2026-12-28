//! Finds the main text of a page, without what stands around it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::AddAssign;

use blocks::span::Styles;

use crate::Result;
use crate::anchors::{element_id, is_note};
use crate::formula::words;
use crate::project::HEADINGS;
use crate::style::{Look, Stylesheet};
use crate::tree::{Id, Tree, is_name, is_text};

const SEMANTIC: &[&str] = &["figure", "img", "math", "pre", "svg", "table"];
const PARAGRAPHS: &[&str] = &["dd", "dt", "li", "p", "pre"];
const AROUND: &[&str] = &["footer", "form", "nav"];
const GOOD: &[&str] = &["article", "body", "content", "entry", "main", "post", "story", "text"];
const BAD: &[&str] = &[
    "advert",
    "banner",
    "comment",
    "cookie",
    "footer",
    "menu",
    "nav",
    "newsletter",
    "related",
    "share",
    "sidebar",
    "social",
    "widget",
];
const MIN_TEXT: usize = 200;
const MIN_OBJECTS: usize = 2;
const MIN_KEPT: f64 = 1.0 / 7.0;
const MIN_LEAD: f64 = 1.25;

/// The length of a text with single spaces.
fn length(text: &str) -> usize {
    let words = pyext::split_ws(text).map(pyext::len);
    words.fold(0, |sum, len| sum + len + usize::from(sum > 0))
}

fn tokens_of(text: &str) -> BTreeSet<String> {
    let is_part = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    text.split(|c| !is_part(c)).filter(|token| !token.is_empty()).map(str::to_string).collect()
}

fn names(tree: &Tree, id: Id) -> String {
    format!("{} {}", tree.attr(id, "id").unwrap_or_default(), tree.attr(id, "class").unwrap_or_default())
}

fn tokens(tree: &Tree, id: Id) -> BTreeSet<String> {
    tokens_of(&pyext::casefold(&names(tree, id)))
}

fn has_any(tokens: &BTreeSet<String>, known: &[&str]) -> bool {
    known.iter().any(|token| tokens.contains(*token))
}

#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    text: usize,
    link: usize,
    paragraph: usize,
    headings: usize,
    semantic: usize,
    around: usize,
}

impl AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        self.text += other.text;
        self.link += other.link;
        self.paragraph += other.paragraph;
        self.headings += other.headings;
        self.semantic += other.semantic;
        self.around += other.around;
    }
}

fn count(tree: &Tree, id: Id, sheet: &Stylesheet, outer: Look, in_link: bool, out: &mut HashMap<Id, Counts>) -> Counts {
    let look = sheet.look(tree, id, outer);
    if look.is_gone {
        return Counts::default();
    }
    let name = tree.name(id);
    let in_link = in_link || name == "a";
    let of_text = |text: &str| {
        let len = if look.is_hidden { 0 } else { length(text) };
        Counts {
            text: len,
            link: if in_link { len } else { 0 },
            paragraph: if PARAGRAPHS.contains(&name) { len } else { 0 },
            ..Counts::default()
        }
    };
    let mut counts = Counts {
        headings: HEADINGS.contains(&name).into(),
        semantic: SEMANTIC.contains(&name).into(),
        around: (AROUND.contains(&name) || has_any(&tokens(tree, id), BAD)).into(),
        ..of_text(tree.text(id))
    };
    for child in tree.nodes(id) {
        if tree.is_element(child) {
            counts += count(tree, child, sheet, look, in_link, out);
        }
        counts += of_text(tree.tail(child));
    }
    out.insert(id, counts);
    counts
}

struct Candidate {
    id: Id,
    counts: Counts,
    score: f64,
    /// The page itself names it as the main text.
    is_named: bool,
}

fn is_named(tree: &Tree, id: Id) -> bool {
    ["main", "article"].contains(&tree.name(id))
        || words(tree, id, "role").iter().any(|word| word == "main")
        || words(tree, id, "itemprop").iter().any(|word| word == "articlebody")
}

fn score(tree: &Tree, id: Id, counts: &Counts, repeated: usize) -> f64 {
    let tokens = tokens(tree, id);
    let bonus = if has_any(&tokens, GOOD) { 200 } else { 0 };
    let penalty = if has_any(&tokens, BAD) { 240.0 } else { 0.0 };
    let density = counts.link as f64 / counts.text.max(1) as f64;
    let good = counts.text + counts.paragraph + counts.headings * 40 + counts.semantic * 120 + bonus;
    good as f64 - counts.link as f64 * (1.0 + density) - (counts.around * 120) as f64 - (repeated * 80) as f64 - penalty
}

/// For each element how many short elements in it are like others next to them.
fn repeated_short(tree: &Tree, root: Id) -> HashMap<Id, usize> {
    let ids: Vec<Id> = tree.all(root).collect();
    // The length of the text, up to 161, and the count.
    let mut out: HashMap<Id, (usize, usize)> = HashMap::new();
    for id in ids.into_iter().rev() {
        let mut len = length(tree.text(id)).min(161);
        let mut penalty = 0;
        let mut groups: HashMap<(&str, BTreeSet<String>), usize> = HashMap::new();
        let mut add = |more: usize| {
            if more > 0 {
                len = (len + usize::from(len > 0) + more).min(161);
            }
        };
        for child in tree.nodes(id) {
            if let Some((len, inner)) = out.get(&child) {
                add(*len);
                penalty += inner;
                if (1..=160).contains(len) {
                    *groups.entry((tree.name(child), tokens(tree, child))).or_default() += 1;
                }
            }
            add(length(tree.tail(child)));
        }
        penalty += groups.values().filter(|count| **count > 2).map(|count| count - 2).sum::<usize>();
        out.insert(id, (len, penalty));
    }
    out.into_iter().map(|(id, (_, penalty))| (id, penalty)).collect()
}

/// Candidates that are one of several texts next to each other.
fn repeated_items(tree: &Tree, candidates: &[Candidate], counts: &HashMap<Id, Counts>) -> HashSet<Id> {
    const KINDS: &[&str] = &["article", "content", "entry", "post", "section"];
    let parents: HashSet<Id> = candidates.iter().filter_map(|candidate| tree.parent(candidate.id)).collect();
    let mut out = HashSet::new();
    for parent in parents {
        let mut by_name: HashMap<&str, usize> = HashMap::new();
        let mut by_token: HashMap<&str, usize> = HashMap::new();
        let mut children = Vec::new();
        for child in tree.children(parent).filter(|id| counts.get(id).is_some_and(|counts| counts.text >= 100)) {
            let tokens = tokens(tree, child);
            let tokens: Vec<&str> = KINDS.iter().copied().filter(|kind| tokens.contains(*kind)).collect();
            *by_name.entry(tree.name(child)).or_default() += 1;
            for token in &tokens {
                *by_token.entry(token).or_default() += 1;
            }
            children.push((child, tokens));
        }
        let is_repeated = |(id, tokens): &(Id, Vec<&str>)| {
            by_name[tree.name(*id)] >= 2 || tokens.iter().any(|token| by_token[token] >= 2)
        };
        out.extend(children.iter().filter(|child| is_repeated(child)).map(|(id, _)| *id));
    }
    out
}

/// Whether one holds the other and little more.
fn is_nearly_same(tree: &Tree, a: &Candidate, b: &Candidate) -> bool {
    let (small, large) = (a.counts.text.min(b.counts.text), a.counts.text.max(b.counts.text).max(1));
    (tree.is_inside(a.id, b.id) || tree.is_inside(b.id, a.id)) && small as f64 / large as f64 >= 0.8
}

/// An element like another, without what is in it.
fn empty_copy(tree: &mut Tree, id: Id) -> Id {
    let name = tree.tag(id).map_or("div", |tag| &tag.full).to_string();
    let out = tree.element(if is_name(&name) { &name } else { "div" });
    for (name, value) in tree.attrs(id).to_vec() {
        if is_name(&name) && is_text(&value) {
            tree.set(out, &name, value);
        }
    }
    out
}

/// Copies a candidate and the elements around it, but not what else is there.
fn copy_with_ancestors(tree: &mut Tree, id: Id, body: Id) -> Result<Id> {
    let mut root = tree.copy(id);
    tree.set_tail(root, "");
    prune(tree, root)?;
    let ancestors: Vec<Id> = tree.ancestors(id).collect();
    for ancestor in ancestors {
        let around = empty_copy(tree, ancestor);
        tree.append(around, root);
        root = around;
        if ancestor == body {
            break;
        }
    }
    Ok(root)
}

fn is_comments(tree: &Tree, id: Id) -> bool {
    let names = names(tree, id);
    let names = pyext::re!(r"([a-z0-9])([A-Z])").sub_with(&names, |found| format!("{} {}", &found[1], &found[2]));
    has_any(&tokens_of(&pyext::casefold(&names)), &["comment", "comments"])
}

/// Takes the comments away if there is one article; in a forum they are the
/// text.
fn prune_comments(tree: &mut Tree, root: Id) -> Result<()> {
    let is_article = |id: Id| {
        (tree.name(id) == "article" || words(tree, id, "itemprop").iter().any(|word| word == "articlebody"))
            && !std::iter::once(id).chain(tree.ancestors(id)).any(|id| is_comments(tree, id))
            && length(&tree.texts(id).join(" ")) >= MIN_TEXT
    };
    let articles: Vec<Id> = tree.all(root).filter(|id| is_article(*id)).collect();
    let mut outer = articles.iter().filter(|id| !tree.ancestors(**id).any(|parent| articles.contains(&parent)));
    let (Some(article), None) = (outer.next().copied(), outer.next()) else { return Ok(()) };
    let ids: Vec<Id> = tree.inner(root).collect();
    for id in ids {
        if is_comments(tree, id) && id != article && !tree.is_inside(article, id) {
            tree.remove(id)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct Parts {
    text: usize,
    texts: usize,
    link: usize,
    links: usize,
    semantic: usize,
}

/// Takes away navigation, forms and the like.
fn prune(tree: &mut Tree, root: Id) -> Result<()> {
    prune_comments(tree, root)?;
    let ids: Vec<Id> = tree.all(root).collect();
    let mut found: HashMap<Id, Parts> = HashMap::new();
    for id in ids.iter().rev() {
        let mut parts = Parts { semantic: SEMANTIC.contains(&tree.name(*id)).into(), ..Parts::default() };
        let add = |parts: &mut Parts, text: &str| {
            let len = length(text);
            parts.text += len;
            parts.texts += usize::from(len > 0);
        };
        add(&mut parts, tree.text(*id));
        for child in tree.nodes(*id) {
            if let Some(inner) = found.get(&child) {
                parts.text += inner.text;
                parts.texts += inner.texts;
                parts.link += inner.link;
                parts.links += inner.links;
                parts.semantic += inner.semantic;
                let len = inner.text + inner.texts.saturating_sub(1);
                if tree.name(child) == "a" && len > 0 {
                    parts.link += len;
                    parts.links += 1;
                }
            }
            add(&mut parts, tree.tail(child));
        }
        found.insert(*id, parts);
    }
    for id in ids.into_iter().skip(1) {
        let name = tree.name(id);
        let parts = found[&id];
        let is_valuable = parts.semantic > SEMANTIC.contains(&name).into();
        let text = parts.text + parts.texts.saturating_sub(1);
        let link = parts.link + parts.links.saturating_sub(1);
        let is_link = || link as f64 / text.max(1) as f64 > 0.5;
        if AROUND.contains(&name) || !is_valuable && (text < MIN_TEXT || is_link()) && has_any(&tokens(tree, id), BAD) {
            tree.remove(id)?;
        }
    }
    Ok(())
}

/// The main text of a page in elements of its own, if it is clear which part
/// that is, else `body`.
pub fn main_text(tree: &mut Tree, body: Id, sheet: &Stylesheet) -> Result<Id> {
    let mut counts = HashMap::new();
    let all = count(tree, body, sheet, Look::default(), false, &mut counts);
    let repeated = repeated_short(tree, body);
    let mut candidates = Vec::new();
    for id in tree.inner(body) {
        let is_named = is_named(tree, id);
        if !is_named && !["article", "div", "main", "section"].contains(&tree.name(id)) {
            continue;
        }
        let counts = counts.get(&id).copied().unwrap_or_default();
        if is_named || counts.text >= MIN_TEXT || counts.semantic >= MIN_OBJECTS {
            let score = score(tree, id, &counts, repeated.get(&id).copied().unwrap_or(0));
            candidates.push(Candidate { id, counts, score, is_named });
        }
    }
    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let items = repeated_items(tree, &candidates, &counts);
    for candidate in candidates.iter().take_while(|candidate| candidate.score > 0.0) {
        if items.contains(&candidate.id) {
            continue;
        }
        let is_rival = |other: &&Candidate| {
            other.id != candidate.id && other.score > 0.0 && !is_nearly_same(tree, candidate, other)
        };
        if !candidate.is_named
            && candidates.iter().find(is_rival).is_some_and(|rival| candidate.score < rival.score * MIN_LEAD)
        {
            continue;
        }
        let len = tree.len();
        let copy = copy_with_ancestors(tree, candidate.id, body)?;
        let kept = count(tree, copy, sheet, Look::default(), false, &mut HashMap::new());
        let is_small = kept.text < MIN_TEXT && kept.semantic < MIN_OBJECTS;
        let is_little = all.text >= MIN_TEXT && (kept.text as f64 / all.text as f64) < MIN_KEPT;
        if !is_small && !is_little && (candidate.counts.semantic == 0 || kept.semantic > 0) {
            return Ok(copy);
        }
        tree.truncate(len);
    }
    Ok(body)
}

/// Adds the notes of a page that the main text refers to but does not hold.
/// `fragment` gives the place in this page that a link leads to.
pub fn with_notes(
    tree: &mut Tree,
    root: Id,
    body: Id,
    sheet: &Stylesheet,
    fragment: impl Fn(&str) -> Option<String>,
) -> Id {
    if root == body {
        return root;
    }
    let mut notes: Vec<(String, Id)> = Vec::new();
    for id in tree.all(body).filter(|id| is_note(tree, *id)) {
        if let Some(name) = element_id(tree, id) {
            match notes.iter_mut().find(|(known, _)| known == name) {
                Some((_, last)) => *last = id,
                None => notes.push((name.into(), id)),
            }
        }
    }
    if notes.is_empty() {
        return root;
    }
    let links = tree.all(root).filter(|id| tree.name(*id) == "a");
    let wanted: HashSet<String> = links.filter_map(|id| fragment(tree.attr(id, "href").unwrap_or_default())).collect();
    let present: HashSet<String> = tree.all(root).filter_map(|id| element_id(tree, id)).map(str::to_string).collect();
    notes.retain(|(name, _)| wanted.contains(name) && !present.contains(name));
    let notes: Vec<Id> = notes.into_iter().filter_map(|(_, id)| copy_note(tree, id, sheet)).collect();
    if notes.is_empty() {
        return root;
    }
    let around = tree.element("div");
    tree.append(around, root);
    for note in notes {
        tree.append(around, note);
    }
    around
}

/// A note that looks as it did where it stood. `None` if it is hidden there.
fn copy_note(tree: &mut Tree, id: Id, sheet: &Stylesheet) -> Option<Id> {
    let mut chain: Vec<Id> = tree.ancestors(id).collect();
    chain.reverse();
    let look = sheet.look_in(tree, &chain)?;
    if sheet.look(tree, id, look).is_gone {
        return None;
    }
    let copy = tree.copy(id);
    let has = |style| look.styles.has(style);
    let mut css = Vec::new();
    css.extend(has(Styles::BOLD).then_some("font-weight:bold"));
    css.extend(has(Styles::ITALIC).then_some("font-style:italic"));
    css.extend(match (has(Styles::UNDERLINE), has(Styles::STRIKETHROUGH)) {
        (true, true) => Some("text-decoration:underline line-through"),
        (true, false) => Some("text-decoration:underline"),
        (false, true) => Some("text-decoration:line-through"),
        (false, false) => None,
    });
    let (is_high, is_low) = (has(Styles::SUPERSCRIPT), has(Styles::SUBSCRIPT));
    css.extend(if is_high { Some("vertical-align:super") } else { is_low.then_some("vertical-align:sub") });
    css.extend(look.is_hidden.then_some("visibility:hidden"));
    if css.is_empty() {
        return Some(copy);
    }
    let around = tree.element("div");
    tree.set(around, "style", css.join(";"));
    let inner = if is_high && is_low {
        let inner = tree.element("sub");
        tree.append(around, inner);
        inner
    } else {
        around
    };
    tree.append(inner, copy);
    Some(around)
}
