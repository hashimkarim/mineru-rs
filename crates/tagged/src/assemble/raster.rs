//! A picture that is a link, together with text beside it.

use std::collections::BTreeSet;
use std::sync::Arc;

use native::geom;
use pdfdoc::links::{self, Allow};

use super::{Assembler, Kept, Members, Tagged};
use crate::page::{self, Kind, Object};
use crate::tree::{Child, NodeId};

impl Assembler<'_> {
    /// The picture that a link is laid over, and the objects that it consists
    /// of. The text in the same element is left out.
    pub(super) fn linked_raster(
        &mut self,
        id: NodeId,
        members: &Members,
    ) -> Kept<Option<(Vec<Tagged>, BTreeSet<usize>)>> {
        let node = self.node(id);
        let nodes: Vec<NodeId> = node.child_nodes().collect();
        let [figure] = nodes[..] else { return Ok(None) };
        if node.role != "Link"
            || node.actual_text.is_some()
            || self.node(figure).role != "Figure"
            || self.node(figure).child_nodes().next().is_some()
        {
            return Ok(None);
        }
        let annotation = |child: &Child| match child {
            Child::Object { id: Some(id), .. } => self.page.annotations.get(id),
            _ => None,
        };
        let annotations: Vec<_> = node.children.iter().filter_map(annotation).collect();
        let [(link, Some(target))] = annotations[..] else { return Ok(None) };
        let Some(target) = links::sanitize(target, Allow::default()) else { return Ok(None) };

        let picture = self.objects(figure)?;
        let mut own: BTreeSet<usize> = picture.iter().map(|object| object.index).collect();
        let rasters: Vec<&Arc<Object>> =
            picture.iter().filter(|o| o.kind == Kind::Image && o.bbox.is_some()).collect();
        let [raster] = rasters[..] else { return Ok(None) };
        let Some(bbox) = page::hull(picture.iter()) else { return Ok(None) };
        if members.len() <= own.len()
            || picture.iter().any(|o| !matches!(o.kind, Kind::Image | Kind::Path))
            || geom::share_in(&bbox, link).min(geom::share_in(link, &bbox)) < 0.9
        {
            return Ok(None);
        }
        let outside: Vec<&Arc<Object>> = members.iter().filter(|o| !own.contains(&o.index)).collect();
        let is_beside = |o: &&Arc<Object>| {
            o.kind == Kind::Text && o.bbox.is_some_and(|bbox| geom::share_in(&bbox, link) <= 0.0)
        };
        if !outside.iter().all(is_beside) || !outside.iter().any(|object| object.has_text()) {
            return Ok(None);
        }
        let mut panels = Vec::new();
        for object in self.page.objects.iter().filter(|o| !own.contains(&o.index) && !o.is_artifact) {
            let Some(other) = object.bbox else { continue };
            let inside = geom::share_in(&other, &bbox);
            match object.kind {
                Kind::Text if object.has_text() && inside > 0.1 => return Ok(None),
                Kind::Path | Kind::Image | Kind::Shading if inside >= 0.5 => {}
                _ => continue,
            }
            let is_panel = object.kind == Kind::Path
                && object.index < raster.index
                && !self.out.claimed.contains(&object.index)
                && object.marks.is_empty()
                && object.mcid < 0
                && inside >= 0.95
                && (0.45..=0.95).contains(&geom::share_in(&bbox, &other));
            if !is_panel {
                return Ok(None);
            }
            panels.push(object.index);
        }
        let mut blocks = self.emit(figure)?;
        own.extend(&panels);
        if let Some(first) = blocks.first_mut() {
            first.link = Some(target);
            first.members = own.iter().copied().collect();
            first.is_on_panel = !panels.is_empty();
        }
        Ok(Some((blocks, own)))
    }
}
