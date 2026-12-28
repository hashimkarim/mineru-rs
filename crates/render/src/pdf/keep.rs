//! What stays together on a page: the port of `pdf/pagination.py`.

use typeset::{Body, Flow, Group, wrap_all};

use super::Failed;

/// The part of a page that a paragraph, or a table with its texts, may take
/// to stay in one piece.
const PARAGRAPH: f64 = 0.25;
const TABLE: f64 = 0.5;

/// The room on a page.
#[derive(Clone, Copy)]
pub struct Room {
    pub width: f64,
    pub height: f64,
}

type Flows = Result<Vec<Flow>, Failed>;

/// The height of flows with the room above and below them.
fn height(flows: &mut [Flow], room: Room) -> Result<f64, Failed> {
    if flows.is_empty() {
        return Ok(0.0);
    }
    let (_, height) = wrap_all(flows, room.width)?;
    Ok(height + flows[0].space_before() + flows[flows.len() - 1].space_after())
}

fn is_short(flows: &mut [Flow], room: Room) -> Result<bool, Failed> {
    Ok(height(flows, room)? <= room.height * PARAGRAPH)
}

pub fn paragraphs(flows: Vec<Flow>, room: Room) -> Flows {
    let keep = |mut flow: Flow| {
        let is_kept = flow.as_paragraph().is_some() && is_short(std::slice::from_mut(&mut flow), room)?;
        Ok(if is_kept { Group::together(vec![flow]).into() } else { flow })
    };
    flows.into_iter().map(keep).collect()
}

fn is_image(flow: &Flow) -> bool {
    matches!(flow.body, Body::Image(_))
}

pub fn images(mut flows: Vec<Flow>, room: Room) -> Flows {
    if flows.is_empty() {
        return Ok(flows);
    }
    let count = flows.iter().filter(|flow| is_image(flow)).count();
    let mut notes: Vec<Flow> = flows.iter().filter(|flow| !is_image(flow)).cloned().collect();
    let has_short_notes = is_short(&mut notes, room)?;
    if count == 1 && has_short_notes {
        let all = height(&mut flows, room)?;
        if let Some(Body::Image(image)) =
            flows.iter_mut().map(|flow| &mut flow.body).find(|b| matches!(b, Body::Image(_)))
        {
            let most = (room.height - (all - image.height)).max(1.0);
            if image.height > most {
                image.width *= most / image.height;
                image.height = most;
            }
        }
    }
    if has_short_notes && height(&mut flows, room)? <= room.height + 1e-6 {
        return Ok(vec![Group::together(flows).into()]);
    }
    if count > 1 {
        let mut out = Vec::new();
        let mut group = Vec::new();
        for flow in flows {
            if is_image(&flow) && group.iter().any(is_image) {
                out.extend(images(std::mem::take(&mut group), room)?);
            }
            group.push(flow);
        }
        out.extend(images(group, room)?);
        return Ok(out);
    }
    let Some(at) = flows.iter().position(is_image) else { return paragraphs(flows, room) };
    // As many notes before and after it as are short together.
    let (mut start, mut end) = (at, at + 1);
    let mut chosen: Vec<Flow> = Vec::new();
    while start > 0 {
        chosen.insert(0, flows[start - 1].clone());
        if !is_short(&mut chosen, room)? {
            chosen.remove(0);
            break;
        }
        start -= 1;
    }
    while end < flows.len() {
        chosen.push(flows[end].clone());
        if !is_short(&mut chosen, room)? {
            break;
        }
        end += 1;
    }
    let after = flows.split_off(end);
    let middle = flows.split_off(start);
    let mut out = paragraphs(flows, room)?;
    out.extend(images(middle, room)?);
    out.extend(paragraphs(after, room)?);
    Ok(out)
}

/// A table with the texts around it, which may be split.
fn with_texts(table: Flow, mut before: Vec<Flow>, after: Vec<Flow>) -> Flow {
    if before.is_empty() && after.is_empty() {
        return table;
    }
    let place = before.len();
    before.push(table);
    before.extend(after);
    Group::table(before, place).into()
}

pub fn tables(mut flows: Vec<Flow>, room: Room) -> Flows {
    if flows.is_empty() {
        return Ok(flows);
    }
    if height(&mut flows, room)? <= room.height * TABLE {
        return Ok(vec![Group::together(flows).into()]);
    }
    let mut out = Vec::new();
    let mut table: Option<Flow> = None;
    let (mut before, mut pending): (Vec<Flow>, Vec<Flow>) = Default::default();
    for flow in flows.into_iter().map(Some).chain([None]) {
        if let Some(flow) = flow.as_ref().filter(|flow| !flow.is_table()) {
            pending.push(flow.clone());
            continue;
        }
        let is_kept = is_short(&mut pending, room)?;
        let texts = std::mem::take(&mut pending);
        match table.take() {
            Some(table) if is_kept => out.push(with_texts(table, std::mem::take(&mut before), texts)),
            Some(table) => {
                out.push(with_texts(table, std::mem::take(&mut before), Vec::new()));
                out.extend(paragraphs(texts, room)?);
            }
            None if is_kept => before = texts,
            None => out.extend(paragraphs(texts, room)?),
        }
        table = flow;
    }
    out.extend(paragraphs(before, room)?);
    Ok(out)
}
