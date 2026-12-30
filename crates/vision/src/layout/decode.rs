//! Which of the model's candidates count and in which order they are read:
//! the port of `model/layout/reading_order.py`.

use std::collections::BTreeSet;

use pyext::{exp_f32, mean_f32, median_f32, pairwise_sum_f32};

use super::{Label, Quad};
use crate::Result;

/// The least score for candidates that context can still let in.
const RECOVERY_SCORE: f32 = 0.2;

type BBox = [f32; 4];

pub struct Found {
    pub label: Label,
    pub score: f32,
    pub quad: Quad,
}

impl Found {
    pub fn bbox(&self) -> [f64; 4] {
        around(&self.quad)
    }
}

#[derive(Clone)]
pub struct Candidate {
    pub label: Label,
    pub score: f32,
    pub quad: Quad,
    /// The size over the corners as they are given.
    pub(super) bbox: BBox,
    pub(super) query: usize,
}

fn around(quad: &Quad) -> [f64; 4] {
    let least = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
    let most = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
    [least(0), least(1), most(0), most(1)]
}

impl Candidate {
    /// The same candidate with other corners.
    pub fn moved(&self, quad: Quad) -> Self {
        Self { quad, bbox: around(&quad).map(|v| v as f32), ..self.clone() }
    }

    /// An image that may count although its score is too low by itself.
    pub fn may_be_image(&self) -> bool {
        self.label == Label::Image && self.score >= RECOVERY_SCORE
    }

    pub fn may_count(&self) -> bool {
        self.score >= RECOVERY_SCORE
    }

    fn passes(&self) -> bool {
        self.score >= Label::THRESHOLDS[self.label as usize]
    }

    fn size(&self) -> (f32, f32) {
        (self.bbox[2] - self.bbox[0], self.bbox[3] - self.bbox[1])
    }

    fn area(&self) -> f32 {
        let (w, h) = self.size();
        w * h
    }
}

/// How the queries of a page follow each other: `n` by `n` values.
pub struct Order<'a> {
    pub relative: &'a [f32],
    pub successor: &'a [f32],
    pub n: usize,
}

/// `rows` has ten values per candidate: label, score and four corners.
pub fn candidates(rows: &[f32], queries: &[i64], n: usize) -> Result<Vec<Candidate>> {
    let candidate = |(row, query): (&[f32; 10], &i64)| {
        let label = Label::ALL.get(row[0] as usize).filter(|_| row[0] > -1.0).ok_or("an unknown label of a region")?;
        let query = usize::try_from(*query).ok().filter(|q| *q < n).ok_or("a region of an unknown query")?;
        let quad: Quad = std::array::from_fn(|i| [f64::from(row[2 + 2 * i]), f64::from(row[3 + 2 * i])]);
        Ok(Candidate { label: *label, score: row[1], quad, bbox: around(&quad).map(|v| v as f32), query })
    };
    rows.as_chunks::<10>().0.iter().zip(queries).map(candidate).collect()
}

/// Those that count, in reading order.
pub fn decode(candidates: &[Candidate], order: &Order) -> Vec<Found> {
    let n = order.n;
    let mut keep = select(candidates);
    recover_images(candidates, &mut keep);
    let lowest = Label::THRESHOLDS.iter().copied().fold(f32::INFINITY, f32::min);
    let selected: Vec<usize> = (0..candidates.len()).filter(|&i| candidates[i].score >= lowest || keep[i]).collect();
    let ids: Vec<usize> = selected.iter().map(|&i| candidates[i].query).collect::<BTreeSet<_>>().into_iter().collect();
    let part = |all: &[f32]| ids.iter().flat_map(|&i| ids.iter().map(move |&j| all[i * n + j])).collect::<Vec<f32>>();
    let ranks = ranks(&part(order.relative), &part(order.successor), ids.len(), pairwise_sum_f32);
    let rank = |i: usize| ranks[ids.binary_search(&candidates[i].query).expect("a selected query")];
    let mut selected = selected;
    selected.sort_by_key(|&i| rank(i));
    let found = selected.into_iter().filter(|&i| keep[i]).map(|i| {
        let Candidate { label, score, quad, .. } = candidates[i];
        Found { label, score, quad }
    });
    found.collect()
}

/// Those with a sufficient score. A wide and uncertain image is a formula if
/// the same query says so, too.
fn select(candidates: &[Candidate]) -> Vec<bool> {
    let mut keep: Vec<bool> = candidates.iter().map(Candidate::passes).collect();
    let weak_images: BTreeSet<usize> = candidates
        .iter()
        .zip(&keep)
        .filter(|(c, keep)| **keep && c.label == Label::Image && c.score < 0.7)
        .map(|(c, _)| c.query)
        .collect();
    for (index, formula) in candidates.iter().enumerate() {
        let is_rival = formula.label == Label::DisplayFormula
            && formula.score >= RECOVERY_SCORE
            && weak_images.contains(&formula.query);
        let (w, h) = formula.size();
        if !is_rival || h <= 0.0 || w < 4.0 * h {
            continue;
        }
        let others: Vec<usize> = (0..candidates.len())
            .filter(|&i| {
                keep[i] && candidates[i].query == formula.query && candidates[i].label != Label::DisplayFormula
            })
            .collect();
        let is_certain = |c: &Candidate| !matches!(c.label, Label::Image | Label::Text) || c.score >= 0.7;
        if others.iter().any(|&i| is_certain(&candidates[i])) {
            continue;
        }
        others.into_iter().for_each(|i| keep[i] = false);
        keep[index] = true;
    }
    keep
}

fn overlaps(a: &BBox, b: &BBox) -> bool {
    a[2].min(b[2]) > a[0].max(b[0]) && a[3].min(b[3]) > a[1].max(b[1])
}

/// Where a text has several small images, others of about their size count
/// with a lower score.
fn recover_images(candidates: &[Candidate], keep: &mut [bool]) {
    let images = |test: &dyn Fn(usize) -> bool| -> Vec<usize> {
        (0..candidates.len()).filter(|&i| candidates[i].label == Label::Image && test(i)).collect()
    };
    let anchors = images(&|i| keep[i]);
    let weak = images(&|i| !keep[i] && candidates[i].score >= RECOVERY_SCORE);
    if anchors.len() < 2 || weak.is_empty() {
        return;
    }
    for parent in 0..candidates.len() {
        if !keep[parent] || candidates[parent].label != Label::Text {
            continue;
        }
        let outer = &candidates[parent];
        let is_small = |i: &usize| {
            let (b, p) = (&candidates[*i].bbox, &outer.bbox);
            let area = candidates[*i].area();
            let w = (b[2].min(p[2]) - b[0].max(p[0])).max(0.0);
            let h = (b[3].min(p[3]) - b[1].max(p[1])).max(0.0);
            area > 0.0 && area <= outer.area() / 4.0 && w * h >= 0.7 * area
        };
        let siblings: Vec<usize> = anchors.iter().copied().filter(|i| is_small(i)).collect();
        let is_apart = |(at, a): (usize, &usize)| {
            siblings[at + 1..].iter().all(|b| !overlaps(&candidates[*a].bbox, &candidates[*b].bbox))
        };
        if siblings.len() < 2 || !siblings.iter().enumerate().all(is_apart) {
            continue;
        }
        let typical = median_f32(&siblings.iter().map(|&i| candidates[i].area()).collect::<Vec<_>>());
        let mut wanted: Vec<usize> = weak.iter().copied().filter(|i| is_small(i)).collect();
        wanted.sort_by(|&a, &b| candidates[b].score.total_cmp(&candidates[a].score));
        for index in wanted {
            let area = candidates[index].area();
            if !(typical / 2.0 <= area && area <= typical * 2.0) {
                continue;
            }
            let is_free = |i: usize| !keep[i] || i == parent || !overlaps(&candidates[index].bbox, &candidates[i].bbox);
            if (0..candidates.len()).all(is_free) {
                keep[index] = true;
            }
        }
    }
}

type Graph = Vec<BTreeSet<usize>>;

/// The first cycle that a walk in the order of the queries meets.
fn cycle(graph: &Graph) -> Option<Vec<usize>> {
    fn visit(graph: &Graph, node: usize, visited: &mut [bool], path: &mut Vec<usize>) -> Option<Vec<usize>> {
        if let Some(at) = path.iter().position(|n| *n == node) {
            return Some(path[at..].to_vec());
        }
        if std::mem::replace(&mut visited[node], true) {
            return None;
        }
        path.push(node);
        for &next in &graph[node] {
            if let Some(found) = visit(graph, next, visited, path) {
                return Some(found);
            }
        }
        path.pop();
        None
    }
    let mut visited = vec![false; graph.len()];
    (0..graph.len()).find_map(|node| visit(graph, node, &mut visited, &mut Vec::new()))
}

/// The place of each query in the reading order. Chains of direct successors
/// stay together, and votes on what comes before what put the chains in order.
/// `total` adds votes up, whose last digits depend on how that is done.
pub(super) fn ranks(relative: &[f32], successor: &[f32], n: usize, total: impl Fn(&[f32]) -> f32) -> Vec<usize> {
    let mut graph: Graph = (0..n).map(|i| (0..n).filter(|&j| i != j && successor[i * n + j] > 0.0).collect()).collect();
    while let Some(path) = cycle(&graph) {
        let edges = path.iter().copied().zip(path.iter().copied().cycle().skip(1));
        let weight = |&(a, b): &(usize, usize)| successor[a * n + b];
        let weakest = edges.reduce(|least, edge| if weight(&edge) < weight(&least) { edge } else { least });
        let (from, to) = weakest.expect("a cycle has edges");
        graph[from].remove(&to);
    }
    let sigmoid = |v: f32| {
        let exp = exp_f32(-v.abs());
        if v >= 0.0 { 1.0 / (1.0 + exp) } else { exp / (1.0 + exp) }
    };
    let mut scores: Vec<f32> = relative.iter().map(|v| sigmoid(*v)).collect();
    (0..n).for_each(|i| scores[i * n + i] = 0.0);
    let mut votes = vec![0f32; n];
    for row in scores.chunks_exact(n.max(1)) {
        votes.iter_mut().zip(row).for_each(|(sum, v)| *sum += v);
    }

    let mut chains: Vec<(f32, Vec<usize>)> = Vec::new();
    let mut pending: BTreeSet<usize> = (0..n).collect();
    while let Some(first) = pending.pop_first() {
        let (mut stack, mut chain) = (vec![first], Vec::new());
        while let Some(node) = stack.pop() {
            chain.push(node);
            let linked: Vec<usize> = pending
                .iter()
                .copied()
                .filter(|other| graph[node].contains(other) || graph[*other].contains(&node))
                .collect();
            linked.iter().for_each(|other| {
                pending.remove(other);
            });
            stack.extend(linked);
        }
        chain.sort_unstable();
        let mean = mean_f32(&chain.iter().map(|&i| votes[i]).collect::<Vec<_>>());
        chains.push((mean, chain));
    }
    chains.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut degree = vec![0usize; n];
    graph.iter().flatten().for_each(|&to| degree[to] += 1);
    let mut ranks = vec![0; n];
    let mut position = 0;
    for (_, chain) in chains {
        let mut available: Vec<usize> = chain.into_iter().filter(|&i| degree[i] == 0).collect();
        while !available.is_empty() {
            let lead = |i: usize| total(&available.iter().map(|&j| scores[i * n + j]).collect::<Vec<_>>());
            // With equal votes the first query wins.
            let best = (0..available.len())
                .map(|at| (lead(available[at]), available[at], at))
                .reduce(|best, next| if next.0 > best.0 || next.0 == best.0 && next.1 < best.1 { next } else { best });
            let (_, node, at) = best.expect("something is available");
            available.remove(at);
            ranks[node] = position;
            position += 1;
            for &next in &graph[node] {
                degree[next] -= 1;
                if degree[next] == 0 {
                    available.push(next);
                }
            }
        }
    }
    ranks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_successors_and_breaks_cycles() {
        // 2 → 0 → 1 → 2, where the last is the weakest.
        let mut successor = vec![-1.0; 9];
        (successor[6], successor[1], successor[5]) = (3.0, 2.0, 1.0);
        assert_eq!(ranks(&[0.0; 9], &successor, 3, pairwise_sum_f32), [1, 2, 0]);
    }

    #[test]
    fn votes_put_free_queries_in_order() {
        // 1 comes before 0, and 0 before 2.
        let relative = [0.0, -5.0, 5.0, 5.0, 0.0, 5.0, -5.0, -5.0, 0.0];
        assert_eq!(ranks(&relative, &[-1.0; 9], 3, pairwise_sum_f32), [1, 0, 2]);
    }
}
