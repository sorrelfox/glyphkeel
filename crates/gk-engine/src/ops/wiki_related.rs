// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The tasks connected to a wiki page, in three groups:
//!
//! - "link here": tasks whose description or comments link to the page,
//!   found through the link index (`text_links`), the same lookup as the
//!   page's backlinks;
//! - "mentioned": tasks the page's text names by key, from the page's own
//!   rows in the same index;
//! - "from macros": the tasks the page's `{{tasks}}` macros list now, read
//!   as the reader shows them.
//!
//! Every lookup goes through the ordinary readers, so a caller limited to a
//! project sees only the tasks it may see. Closed tasks (done or cancelled)
//! are counted in every group, and listed only on request.

use std::collections::HashSet;

use gk_api::ops::common::Category;
use gk_api::ops::link::ReferenceKind;
use gk_api::ops::wiki::{RelatedGroup, RelatedTask, WikiRelated, WikiRelatedInput};
use gk_markdown::{Macro, MacroSource};
use gk_store::rusqlite::Transaction;

use super::description::{self, Owner};
use super::wiki::PageRow;
use super::{desc, links, lookup, query, wiki};
use crate::failure::Failure;
use crate::registry::Registry;
use crate::time::Zone;

pub(super) fn register(r: &mut Registry) {
    r.query::<WikiRelated, _>(desc::<WikiRelated>(), |q, input: WikiRelatedInput| {
        let page = wiki::find_page(q.tx, input.project.as_deref(), "page", &input.page)?;
        related(q.tx, &q.env.zone, q.now, &page, input.closed)
    });
}

/// The tasks connected to `page`; closed ones listed only with `closed`.
pub(crate) fn related(
    tx: &Transaction<'_>,
    zone: &Zone,
    now: i64,
    page: &PageRow,
    closed: bool,
) -> Result<gk_api::ops::wiki::WikiRelatedTasks, Failure> {
    let mut group = Group::new(closed);
    for link in links::page_backlinks(tx, page)? {
        if let Some(key) = link.task.as_deref() {
            group.add(tx, now, key, link.heading.clone())?;
        }
    }
    let link_here = group.finish();

    let mut group = Group::new(closed);
    for reference in links::page_references(tx, page)? {
        if reference.kind == ReferenceKind::Task
            && reference.found
            && let Some(key) = reference.task.as_deref()
        {
            group.add(tx, now, key, None)?;
        }
    }
    let mentioned = group.finish();

    let mut group = Group::new(closed);
    let (body, _) = description::current_text(tx, Owner::Wiki(page.id))?;
    let source = super::macros::WikiMacros::new(tx, zone, now, page.clone());
    for (_, found) in gk_markdown::macros(&body) {
        if let Macro::Tasks(q) = found
            && let Ok(list) = source.tasks(None, &q)
        {
            for item in list.items {
                group.add(tx, now, &item.key, None)?;
            }
        }
    }
    let from_macros = group.finish();

    Ok(gk_api::ops::wiki::WikiRelatedTasks {
        link_here,
        mentioned,
        from_macros,
    })
}

/// One group as it is gathered: each task once, in the order found.
struct Group {
    closed: bool,
    seen: HashSet<gk_core::Id>,
    out: RelatedGroup,
}

impl Group {
    fn new(closed: bool) -> Self {
        Self {
            closed,
            seen: HashSet::new(),
            out: RelatedGroup::default(),
        }
    }

    /// Adds the task `key` names, if the caller sees it and it isn't in the
    /// group yet.
    fn add(
        &mut self,
        tx: &Transaction<'_>,
        now: i64,
        key: &str,
        heading: Option<String>,
    ) -> Result<(), Failure> {
        let Ok(row) = lookup::task(tx, "task", key) else {
            return Ok(());
        };
        if !crate::scope::sees(row.project) || !self.seen.insert(row.id) {
            return Ok(());
        }
        let task = query::listed(tx, row.id, now)?;
        let is_closed = matches!(task.status.category, Category::Done | Category::Cancelled);
        self.out.total += 1;
        if is_closed {
            self.out.closed += 1;
            if !self.closed {
                return Ok(());
            }
        }
        self.out.items.push(RelatedTask {
            key: task.key,
            title: task.title,
            project: task.project,
            status: task.status,
            priority: task.priority,
            due_date: task.due_date,
            closed: is_closed,
            heading,
        });
        Ok(())
    }

    fn finish(self) -> RelatedGroup {
        self.out
    }
}
