use crate::Image;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
    pub area: usize,
}

struct Run {
    start: usize,
    end: usize,
    row: usize,
}

/// `cv2.connectedComponentsWithStats(mask, connectivity)` without the
/// background: labels (0 = background, component `i` has label `i + 1`) and
/// statistics, numbered in OpenCV's order. `eight` selects 8-connectivity.
pub fn connected_components(mask: &Image<bool>, eight: bool) -> (Image<u32>, Vec<Component>) {
    let mut runs: Vec<Run> = Vec::new();
    let mut parent: Vec<usize> = Vec::new();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let reach = usize::from(eight);
    let mut previous = 0..0;
    for y in 0..mask.h {
        let row = mask.row(y);
        let first = runs.len();
        let mut above = previous.start;
        let mut x = 0;
        while x < mask.w {
            let Some(offset) = row[x..].iter().position(|&v| v) else { break };
            let start = x + offset;
            let end = row[start..].iter().position(|&v| !v).map_or(mask.w, |n| start + n);
            let id = runs.len();
            parent.push(id);
            // runs of the row above that touch [start, end)
            while above < previous.end && runs[above].end + reach <= start {
                above += 1;
            }
            let mut k = above;
            while k < previous.end && runs[k].start < end + reach {
                let (a, b) = (find(&mut parent, k), find(&mut parent, id));
                parent[a.max(b)] = a.min(b);
                k += 1;
            }
            runs.push(Run { start, end, row: y });
            x = end;
        }
        previous = first..runs.len();
    }

    // OpenCV numbers components by their first pixel in raster order, or for
    // 8-connectivity by their first 2 x 2 block.
    let mut keys = vec![(usize::MAX, usize::MAX); runs.len()];
    for (i, run) in runs.iter().enumerate() {
        let root = find(&mut parent, i);
        let key = if eight { (run.row / 2, run.start / 2) } else { (run.row, run.start) };
        keys[root] = keys[root].min(key);
    }
    let mut roots: Vec<usize> = (0..runs.len()).filter(|&i| parent[i] == i).collect();
    roots.sort_by_key(|&r| keys[r]);
    let mut number = vec![0; runs.len()];
    for (n, &r) in roots.iter().enumerate() {
        number[r] = n;
    }

    let mut labels = Image::new(mask.w, mask.h, 0u32);
    let mut stats = vec![(usize::MAX, usize::MAX, 0, 0, 0); roots.len()];
    for (i, run) in runs.iter().enumerate() {
        let label = number[find(&mut parent, i)];
        labels.row_mut(run.row)[run.start..run.end].fill(label as u32 + 1);
        let s = &mut stats[label];
        *s = (s.0.min(run.start), s.1.min(run.row), s.2.max(run.end), s.3.max(run.row + 1), s.4 + run.end - run.start);
    }
    let components = stats
        .into_iter()
        .map(|(left, top, right, bottom, area)| Component {
            left,
            top,
            width: right - left,
            height: bottom - top,
            area,
        })
        .collect();
    (labels, components)
}
