// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The schedule behind the Gantt chart (`schedule.get`), and "also move
//! dependents" for `task.update`.
//!
//! `schedule.get` reads everything it needs in a few queries: the tasks of
//! the projects involved (for summary ranges and progress), the `blocks`
//! links of the workspace (for dependencies, "blocked" and how many tasks
//! depend on each), and the tasks at the far end of links into other
//! projects. The rules themselves are `gk_core::schedule`'s.
//!
//! A caller limited to a project sees no links to tasks outside it, and
//! "also move dependents" leaves such tasks alone.

use std::collections::{BTreeMap, HashMap, HashSet};

use gk_api::ops::common::Category;
use gk_api::ops::common::Hue;
use gk_api::ops::query::TaskSearchInput;
use gk_api::ops::schedule::{
    BaselineDates, CriticalPath, DayRange, LeftOutTask, MovedTask, ReadOnlyReason, RemovedTask,
    Schedule, ScheduleBaseline, ScheduleCalendar, ScheduleDependency, ScheduleGet, ScheduleInput,
    SchedulePreview, SchedulePreviewInput, SchedulePreviewMove, ScheduleProblem,
    ScheduleProblemKind, ScheduleProject, ScheduleShape, ScheduledTask, TaskTiming, TimingLeftOut,
    UnscheduledTask,
};
use gk_api::ops::task::{Claim, LabelRef, StatusRef};
use gk_core::critical::{self, Timing, Work};
use gk_core::schedule::{self as rules, Dates, Dependency, Graph, ShiftError};
use gk_core::workdays::Calendar;
use gk_core::{Day, Id, SubtaskProgress};
use gk_store::rusqlite::types::Value as Sql;
use gk_store::rusqlite::{OptionalExtension, Row, Transaction, params_from_iter};

use super::desc;
use super::fields::{self, TASK, text};
use super::lookup::{b, id_at, opt_id_at};
use super::project::parse_enum;
use super::task::live_claim;
use crate::failure::Failure;
use crate::messages;
use crate::registry::{QueryCtx, Registry};
use crate::write::WriteCtx;

/// The most tasks with dates one schedule shows; the tasks without dates
/// don't count.
const MAX_TASKS: usize = 5_000;
/// The most tasks without dates listed in the Unscheduled lane; the rest
/// are only counted.
const MAX_UNSCHEDULED: usize = 200;
/// Values per `IN (…)` list.
const CHUNK: usize = 500;
/// Levels of subtasks followed for progress; subtasks go 5 levels deep,
/// so this only guards against damaged data.
const MAX_DEPTH: usize = 16;
/// The most tasks listed as left out of the critical path, and as removed
/// since a baseline.
const MAX_LISTED: usize = 200;
/// The most holidays a schedule lists.
const MAX_HOLIDAYS: usize = 2_000;

pub(super) fn register(r: &mut Registry) {
    r.query::<ScheduleGet, _>(desc::<ScheduleGet>(), get);
    r.query::<SchedulePreviewMove, _>(desc::<SchedulePreviewMove>(), preview);
}

// ---------------------------------------------------------------------
// Reading

/// What the schedule needs of one task.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub(super) id: Id,
    pub(super) project: Id,
    pub(super) project_key: String,
    pub(super) project_active: bool,
    pub(super) number: i64,
    pub(super) title: String,
    pub(super) status: StatusRef,
    pub(super) milestone: bool,
    pub(super) parent: Option<Id>,
    /// Subtask order, then board order: how siblings are listed.
    pub(super) order: (String, String),
    pub(super) dates: Dates,
    pub(super) estimate: Option<i64>,
    pub(super) progress_override: Option<i64>,
    pub(super) closed: bool,
    pub(super) checklist: (u32, u32),
    pub(super) version: i64,
    /// The claim's session, agent name and end, as stored; it may have run out.
    pub(super) claim: (Option<Id>, Option<String>, Option<i64>),
    /// The open occurrence of a recurring task.
    pub(super) recurring: bool,
    /// Scheduled by hand: automatic scheduling doesn't move it.
    pub(super) pinned: bool,
    /// Its project schedules automatically.
    pub(super) auto_schedule: bool,
}

impl Entry {
    pub(super) fn key(&self) -> String {
        format!("{}-{}", self.project_key, self.number)
    }

    /// Why its dates can't be changed, if they can't.
    fn read_only(&self) -> Option<ReadOnlyReason> {
        (!self.project_active).then_some(ReadOnlyReason::ArchivedProject)
    }

    /// The agent's claim on it, while it lasts at `now`.
    fn claim(&self, now: i64) -> Option<Claim> {
        let (session, name, until) = self.claim.clone();
        live_claim(session, name, until, now)
    }
}

const ROW_SQL: &str = "SELECT t.id, t.project_id, p.key, p.state = 'active', t.number, t.title,
        s.id, s.name, s.category, y.glyph = 'milestone', t.parent_id,
        coalesce(t.subtask_rank, ''), t.rank, t.start_date, t.due_date, t.estimate_min,
        t.progress_override, t.closed_at IS NOT NULL, t.checklist_done, t.checklist_total,
        t.version, t.claim_session, t.claim_name, t.claim_until,
        EXISTS (SELECT 1 FROM task_series rs WHERE rs.id = t.series_id
                   AND rs.current_task = t.id AND rs.ended_at IS NULL),
        t.schedule_pinned, p.auto_schedule
   FROM tasks t JOIN projects p ON p.id = t.project_id
   JOIN statuses s ON s.id = t.status_id JOIN task_types y ON y.id = t.type_id
  WHERE t.deleted_at IS NULL AND p.deleted_at IS NULL";

fn day(text: Option<String>) -> Option<Day> {
    text.and_then(|t| t.parse().ok())
}

fn row(r: &Row<'_>) -> gk_store::rusqlite::Result<Entry> {
    let count = |n: i64| u32::try_from(n.max(0)).unwrap_or(u32::MAX);
    Ok(Entry {
        id: id_at(r, 0)?,
        project: id_at(r, 1)?,
        project_key: r.get(2)?,
        project_active: r.get(3)?,
        number: r.get(4)?,
        title: r.get(5)?,
        status: StatusRef {
            id: id_at(r, 6)?.to_string(),
            name: r.get(7)?,
            category: parse_enum(&r.get::<_, String>(8)?).unwrap_or(Category::Todo),
        },
        milestone: r.get(9)?,
        parent: opt_id_at(r, 10)?,
        order: (r.get(11)?, r.get(12)?),
        dates: Dates::new(day(r.get(13)?), day(r.get(14)?)),
        estimate: r.get(15)?,
        progress_override: r.get(16)?,
        closed: r.get(17)?,
        checklist: (count(r.get(18)?), count(r.get(19)?)),
        version: r.get(20)?,
        claim: (opt_id_at(r, 21)?, r.get(22)?, r.get(23)?),
        recurring: r.get(24)?,
        pinned: r.get(25)?,
        auto_schedule: r.get(26)?,
    })
}

/// The live tasks whose `column` is one of `ids`, into `out`.
pub(super) fn rows_where(
    tx: &Transaction<'_>,
    column: &str,
    ids: &[Id],
    out: &mut HashMap<Id, Entry>,
) -> Result<(), Failure> {
    for chunk in ids.chunks(CHUNK) {
        let marks = vec!["?"; chunk.len()].join(", ");
        let sql = format!("{ROW_SQL} AND {column} IN ({marks})");
        let mut stmt = tx.prepare(&sql)?;
        let found = stmt
            .query_map(
                params_from_iter(chunk.iter().map(|id| Sql::Blob(b(*id)))),
                row,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        for r in found {
            out.insert(r.id, r);
        }
    }
    Ok(())
}

/// The labels of the tasks `ids`, each in its project's label order.
fn labels_of(tx: &Transaction<'_>, ids: &[Id]) -> Result<HashMap<Id, Vec<LabelRef>>, Failure> {
    let mut out: HashMap<Id, Vec<LabelRef>> = HashMap::new();
    for chunk in ids.chunks(CHUNK) {
        let marks = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT tl.task_id, l.id, l.name, l.hue FROM task_labels tl
               JOIN labels l ON l.id = tl.label_id
              WHERE tl.task_id IN ({marks}) ORDER BY l.rank, l.id"
        );
        let mut stmt = tx.prepare(&sql)?;
        let found = stmt
            .query_map(
                params_from_iter(chunk.iter().map(|id| Sql::Blob(b(*id)))),
                |r| {
                    Ok((
                        id_at(r, 0)?,
                        LabelRef {
                            id: id_at(r, 1)?.to_string(),
                            name: r.get(2)?,
                            hue: parse_enum(&r.get::<_, String>(3)?).unwrap_or(Hue::Grey),
                        },
                    ))
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        for (task, label) in found {
            out.entry(task).or_default().push(label);
        }
    }
    Ok(out)
}

/// One `blocks` link between two live tasks the caller may see.
#[derive(Debug, Clone, Copy)]
pub(super) struct Link {
    pub(super) id: Id,
    pub(super) from: Id,
    pub(super) to: Id,
    pub(super) lag_days: Option<i64>,
    pub(super) from_open: bool,
}

/// Every `blocks` link of the workspace between live tasks, leaving out
/// links to tasks a caller limited to a project can't see.
pub(super) fn links(tx: &Transaction<'_>) -> Result<Vec<Link>, Failure> {
    // `CROSS JOIN` keeps SQLite to this order: the few links first, then
    // their tasks by key. Left to choose, it can scan the tasks once per
    // task, which takes most of a minute on a project of 20,000 tasks.
    let mut stmt = tx.prepare_cached(
        "SELECT r.id, r.from_task, r.to_task, r.lag_days, f.closed_at IS NULL,
                f.project_id, t.project_id
           FROM task_relations r
           CROSS JOIN tasks f ON f.id = r.from_task CROSS JOIN projects fp ON fp.id = f.project_id
           CROSS JOIN tasks t ON t.id = r.to_task CROSS JOIN projects tp ON tp.id = t.project_id
          WHERE r.kind = 'blocks' AND f.deleted_at IS NULL AND t.deleted_at IS NULL
            AND fp.deleted_at IS NULL AND tp.deleted_at IS NULL
          ORDER BY r.created_at, r.id",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                Link {
                    id: id_at(r, 0)?,
                    from: id_at(r, 1)?,
                    to: id_at(r, 2)?,
                    lag_days: r.get(3)?,
                    from_open: r.get(4)?,
                },
                id_at(r, 5)?,
                id_at(r, 6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows
        .into_iter()
        .filter(|(_, from_project, to_project)| {
            crate::scope::sees(*from_project) && crate::scope::sees(*to_project)
        })
        .map(|(l, _, _)| l)
        .collect())
}

/// The links as a graph over numbered tasks, with the numbering.
pub(super) struct Numbered {
    pub(super) graph: Graph,
    pub(super) index: HashMap<Id, usize>,
    pub(super) ids: Vec<Id>,
}

pub(super) fn numbered(links: &[Link]) -> Numbered {
    let mut index = HashMap::new();
    let mut ids = Vec::new();
    let mut number = |id: Id| {
        *index.entry(id).or_insert_with(|| {
            ids.push(id);
            ids.len() - 1
        })
    };
    let deps: Vec<Dependency> = links
        .iter()
        .map(|l| Dependency {
            from: number(l.from),
            to: number(l.to),
            lag_days: l.lag_days.unwrap_or(0),
        })
        .collect();
    Numbered {
        graph: Graph::new(ids.len(), deps),
        index,
        ids,
    }
}

/// A problem with its message.
fn problem(
    kind: ScheduleProblemKind,
    task: &str,
    other: Option<String>,
    id: &str,
    args: &[(&str, String)],
) -> ScheduleProblem {
    ScheduleProblem {
        kind,
        task: task.to_owned(),
        other,
        others: Vec::new(),
        message: messages::text(id, args),
        message_id: id.to_owned(),
        args: args
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// Progress of every task, as `gk_core::progress` defines it, from rows
/// that hold each task's subtasks.
struct Progress<'a> {
    rows: &'a HashMap<Id, Entry>,
    children: &'a HashMap<Id, Vec<Id>>,
    known: HashMap<Id, u8>,
}

impl Progress<'_> {
    fn of(&mut self, id: Id, depth: usize) -> u8 {
        if let Some(p) = self.known.get(&id) {
            return *p;
        }
        let Some(r) = self.rows.get(&id) else {
            return 0;
        };
        let by_hand = r
            .progress_override
            .and_then(|p| u8::try_from(p.clamp(0, 100)).ok());
        let p = if by_hand.is_some() || r.closed || r.checklist.1 > 0 {
            gk_core::progress(by_hand, r.closed, r.checklist, &[])
        } else {
            let kids = self.children.get(&id).cloned().unwrap_or_default();
            let mut subtasks = Vec::with_capacity(kids.len());
            for k in kids {
                let Some(c) = self.rows.get(&k) else { continue };
                let (estimate, closed) = (c.estimate, c.closed);
                let percent = if closed {
                    100
                } else if depth < MAX_DEPTH {
                    self.of(k, depth + 1)
                } else {
                    0
                };
                subtasks.push(SubtaskProgress {
                    percent,
                    estimate_minutes: estimate,
                    closed,
                });
            }
            gk_core::progress(None, false, (0, 0), &subtasks)
        };
        self.known.insert(id, p);
        p
    }
}

fn range(r: (Day, Day)) -> DayRange {
    DayRange {
        start: r.0.to_string(),
        end: r.1.to_string(),
    }
}

/// The task's own dates and its descendants', for its summary range.
fn descendants(children: &HashMap<Id, Vec<Id>>, id: Id) -> Vec<Id> {
    let mut out = vec![id];
    let mut i = 0;
    while i < out.len() && out.len() <= MAX_TASKS * 4 {
        if let Some(kids) = children.get(&out[i]) {
            out.extend(kids.iter().copied());
        }
        i += 1;
    }
    out
}

#[allow(clippy::too_many_lines)]
fn get(q: &QueryCtx<'_>, input: ScheduleInput) -> Result<Schedule, Failure> {
    let tx = q.tx;
    let several = !input.projects.is_empty() || input.folder.is_some();
    if input.project.is_none()
        && !several
        && input.query.as_deref().is_none_or(|t| t.trim().is_empty())
    {
        return Err(messages::invalid("project", "schedule-scope-needed", &[]));
    }
    let parse = |field: &str, text: &Option<String>| -> Result<Option<Day>, Failure> {
        text.as_deref()
            .filter(|t| !t.trim().is_empty())
            .map(|t| super::task::parse_date(tx, &q.env.zone, q.now, field, t))
            .transpose()
    };
    let from = parse("from", &input.from)?;
    let to = parse("to", &input.to)?;
    if let (Some(f), Some(t)) = (from, to)
        && f > t
    {
        return Err(messages::invalid("to", "schedule-window-reversed", &[]));
    }
    let today = q.env.zone.day_of(q.now);

    // The tasks asked for, in the query's order, project by project when
    // several are asked for.
    let scopes: Vec<Option<String>> = if several {
        asked_projects(tx, &input)?
            .into_iter()
            .map(|p| Some(p.id.to_string()))
            .collect()
    } else {
        vec![input.project.clone()]
    };
    let mut shown = Vec::new();
    let mut taken = HashSet::new();
    for project in scopes {
        let search = TaskSearchInput {
            query: input.query.clone().unwrap_or_default(),
            project,
            include_subprojects: input.include_subprojects,
            sort: Some("start,due,key".to_owned()),
            ..TaskSearchInput::default()
        };
        let (_, compiled) = super::query::compile_search(tx, &q.env.zone, q.now, &search)?;
        for id in super::query::matching_ids(tx, &compiled)? {
            if taken.insert(id) {
                shown.push(id);
            }
        }
    }
    let position: HashMap<Id, usize> = shown.iter().enumerate().map(|(i, id)| (*id, i)).collect();

    // Every task of the projects involved: subtasks, parents, progress.
    let mut rows: HashMap<Id, Entry> = HashMap::new();
    rows_where(tx, "t.id", &shown, &mut rows)?;
    let projects: Vec<Id> = {
        let set: HashSet<Id> = rows.values().map(|r| r.project).collect();
        let mut v: Vec<Id> = set.into_iter().collect();
        v.sort();
        v
    };
    rows_where(tx, "t.project_id", &projects, &mut rows)?;
    let links = links(tx)?;
    let missing: Vec<Id> = {
        let mut set = HashSet::new();
        for l in &links {
            if position.contains_key(&l.to) && !rows.contains_key(&l.from) {
                set.insert(l.from);
            }
            if position.contains_key(&l.from) && !rows.contains_key(&l.to) {
                set.insert(l.to);
            }
        }
        let mut v: Vec<Id> = set.into_iter().collect();
        v.sort();
        v
    };
    rows_where(tx, "t.id", &missing, &mut rows)?;
    let shown: Vec<Id> = shown
        .into_iter()
        .filter(|id| rows.contains_key(id))
        .collect();

    let mut children: HashMap<Id, Vec<Id>> = HashMap::new();
    for r in rows.values() {
        if let Some(p) = r.parent {
            children.entry(p).or_default().push(r.id);
        }
    }
    for kids in children.values_mut() {
        kids.sort_by(|a, b| {
            let (ra, rb) = (&rows[a], &rows[b]);
            ra.order.cmp(&rb.order).then(a.cmp(b))
        });
    }
    let summary_of = |id: Id| -> Option<(Day, Day)> {
        if !children.contains_key(&id) {
            return None;
        }
        let all = descendants(&children, id);
        rules::summary(all.iter().filter_map(|i| rows.get(i)).map(|r| &r.dates))
    };

    let net = numbered(&links);
    let mut blocked_by: HashMap<Id, Vec<&Link>> = HashMap::new();
    for l in &links {
        blocked_by.entry(l.to).or_default().push(l);
    }

    // Which tasks get a bar, and which go to the Unscheduled lane.
    let mut dated: Vec<(Id, Option<(Day, Day)>)> = Vec::new();
    let mut undated: Vec<Id> = Vec::new();
    for id in &shown {
        let r = &rows[id];
        let summary = summary_of(*id);
        let span = summary.or_else(|| Some((r.dates.begin()?, r.dates.end()?)));
        match span {
            Some((start, end)) => {
                let before = from.is_some_and(|f| end < f);
                let after = to.is_some_and(|t| start > t);
                if !before && !after {
                    dated.push((*id, summary));
                }
            }
            None => undated.push(*id),
        }
    }
    if dated.len() > MAX_TASKS {
        return Err(messages::invalid(
            "query",
            "schedule-too-many",
            &[
                ("count", dated.len().to_string()),
                ("max", MAX_TASKS.to_string()),
            ],
        ));
    }
    // The first of the tasks without dates, in the query's order; the
    // others are only counted.
    let mut unscheduled_total = u32::try_from(undated.len()).unwrap_or(u32::MAX);
    undated.truncate(MAX_UNSCHEDULED);

    // The tree of rows: a task under its parent when the parent is shown.
    let kept: HashSet<Id> = dated.iter().map(|(id, _)| *id).collect();
    let summaries: HashMap<Id, Option<(Day, Day)>> = dated.iter().copied().collect();
    let mut roots: Vec<Id> = dated
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| rows[id].parent.is_none_or(|p| !kept.contains(&p)))
        .collect();
    roots.sort_by_key(|id| position[id]);
    let mut ordered: Vec<(Id, u8)> = Vec::with_capacity(dated.len());
    let mut stack: Vec<(Id, u8)> = roots.into_iter().rev().map(|id| (id, 0)).collect();
    while let Some((id, depth)) = stack.pop() {
        ordered.push((id, depth));
        if let Some(kids) = children.get(&id) {
            for k in kids.iter().rev().filter(|k| kept.contains(k)) {
                stack.push((*k, depth.saturating_add(1)));
            }
        }
    }

    // The critical path of the tasks shown.
    let considered: Vec<Id> = ordered
        .iter()
        .map(|(id, _)| *id)
        .chain(undated.iter().copied())
        .collect();
    let units = super::task::units(tx)?;
    // One project's own calendar; for several, the workspace's.
    let mut calendars = super::workdays::Calendars::load(tx)?;
    let shown_projects: Vec<Id> = {
        let mut seen = HashSet::new();
        ordered
            .iter()
            .map(|(id, _)| *id)
            .chain(undated.iter().copied())
            .filter_map(|id| rows.get(&id).map(|r| r.project))
            .filter(|p| seen.insert(*p))
            .collect()
    };
    let only = match (&input.project, several) {
        (Some(p), false) => Some(super::lookup::project(tx, "project", p)?.id),
        (None, false) if shown_projects.len() == 1 => shown_projects.first().copied(),
        _ => None,
    };
    if let Some(p) = only {
        calendars.read(tx, &[p])?;
    }
    let week = only.map_or_else(|| calendars.workspace(), |p| calendars.of(p));
    let target = critical_target(q, &input, &rows)?;
    let plan = plan_of(
        &rows,
        &children,
        &links,
        &considered,
        week,
        units.hours_per_day(),
        target,
        today,
    );
    if input.critical {
        ordered.retain(|(id, _)| plan.timing.get(id).is_some_and(|t| t.critical));
        undated.retain(|id| plan.timing.get(id).is_some_and(|t| t.critical));
    }

    // The baseline compared with.
    let compared = match input.baseline.as_deref().filter(|t| !t.trim().is_empty()) {
        Some(text) => {
            let Some(project) = &input.project else {
                return Err(messages::invalid("baseline", "baseline-needs-project", &[]));
            };
            let project = super::lookup::project(tx, "project", project)?;
            let (id, record) = super::baseline::find(tx, project.id, "baseline", text)?;
            Some((id, record, project.id, super::baseline::by_task(tx, id)?))
        }
        None => None,
    };

    let mut progress = Progress {
        rows: &rows,
        children: &children,
        known: HashMap::new(),
    };
    let key_of = |id: &Id| rows.get(id).map(Entry::key);
    let labelled: Vec<Id> = ordered
        .iter()
        .map(|(id, _)| *id)
        .chain(undated.iter().copied())
        .collect();
    let mut labels = labels_of(tx, &labelled)?;
    let mut tasks = Vec::with_capacity(ordered.len());
    let mut span: Option<(Day, Day)> = None;
    for (id, depth) in &ordered {
        let r = &rows[id];
        let summary = summaries[id];
        let shape = if children.contains_key(id) {
            ScheduleShape::Summary
        } else if r.milestone {
            ScheduleShape::Milestone
        } else {
            match (r.dates.start, r.dates.due) {
                (Some(_), None) => ScheduleShape::NoDeadline,
                (None, Some(_)) => ScheduleShape::Deadline,
                _ => ScheduleShape::Bar,
            }
        };
        let own = summary.or_else(|| Some((r.dates.begin()?, r.dates.end()?)));
        if let Some((lo, hi)) = own {
            span = Some(span.map_or((lo, hi), |(a, z)| (a.min(lo), z.max(hi))));
        }
        let dependents = net
            .index
            .get(id)
            .map_or(0, |&i| net.graph.dependents(i).len());
        tasks.push(ScheduledTask {
            key: r.key(),
            title: r.title.clone(),
            project: r.project_key.clone(),
            parent: r.parent.as_ref().and_then(key_of),
            depth: *depth,
            status: r.status.clone(),
            closed: r.closed,
            labels: labels.remove(id).unwrap_or_default(),
            read_only: r.read_only(),
            claim: r.claim(q.now),
            recurring: r.recurring,
            pinned: r.pinned,
            shape,
            start_date: r.dates.start.map(|d| d.to_string()),
            due_date: r.dates.due.map(|d| d.to_string()),
            summary: summary.map(range),
            progress_percent: progress.of(*id, 0),
            overdue: !r.closed && r.dates.due.is_some_and(|d| d < today),
            blocked: blocked_by
                .get(id)
                .is_some_and(|ls| ls.iter().any(|l| l.from_open)),
            dependents: u32::try_from(dependents).unwrap_or(u32::MAX),
            version: r.version,
            id: id.to_string(),
            fields: super::custom_field::listed_values(q.tx, *id)?,
            timing: plan.timing.get(id).cloned(),
            baseline: compared
                .as_ref()
                .and_then(|(_, _, _, entries)| baseline_dates(entries.get(id)?, &r.dates)),
            new_since_baseline: compared.as_ref().is_some_and(|(_, _, project, entries)| {
                r.project == *project && r.dates.is_dated() && !entries.contains_key(id)
            }),
        });
    }
    let unscheduled: Vec<UnscheduledTask> = undated
        .iter()
        .map(|id| {
            let r = &rows[id];
            Ok(UnscheduledTask {
                key: r.key(),
                title: r.title.clone(),
                project: r.project_key.clone(),
                parent: r.parent.as_ref().and_then(key_of),
                status: r.status.clone(),
                closed: r.closed,
                labels: labels.remove(id).unwrap_or_default(),
                read_only: r.read_only(),
                claim: r.claim(q.now),
                milestone: r.milestone,
                version: r.version,
                id: id.to_string(),
                fields: super::custom_field::listed_values(q.tx, *id)?,
                timing: plan.timing.get(id).cloned(),
            })
        })
        .collect::<Result<_, Failure>>()?;
    if input.critical {
        unscheduled_total = u32::try_from(unscheduled.len()).unwrap_or(u32::MAX);
    }
    let baseline = match &compared {
        Some((id, record, project, entries)) => Some(ScheduleBaseline {
            id: id.to_string(),
            name: record.name.clone(),
            created_at: crate::time::rfc3339(record.created_at),
            ..removed_since(tx, &rows, *project, entries)?
        }),
        None => None,
    };
    let critical_path = plan.path.map(|mut path| {
        path.tasks = ordered
            .iter()
            .map(|(id, _)| id)
            .chain(undated.iter())
            .filter(|id| plan.timing.get(id).is_some_and(|t| t.critical))
            .filter_map(key_of)
            .collect();
        path
    });

    // Links between the tasks shown.
    let out: HashSet<Id> = ordered
        .iter()
        .map(|(id, _)| *id)
        .chain(undated.iter().copied())
        .collect();
    let too_early = |l: &Link| -> Option<(Day, Day)> {
        let (f, t) = (rows.get(&l.from)?, rows.get(&l.to)?);
        if t.closed {
            return None;
        }
        rules::starts_too_early(&f.dates, &t.dates, l.lag_days.unwrap_or(0))
    };
    let dependencies: Vec<ScheduleDependency> = links
        .iter()
        .filter(|l| out.contains(&l.from) && out.contains(&l.to))
        .map(|l| ScheduleDependency {
            from: key_of(&l.from).unwrap_or_default(),
            to: key_of(&l.to).unwrap_or_default(),
            lag_days: l.lag_days.filter(|d| *d != 0),
            violated: too_early(l).is_some(),
            id: l.id.to_string(),
        })
        .collect();

    // Problems, task by task in row order.
    let mut loops: HashMap<Id, Vec<Id>> = HashMap::new();
    for group in net.graph.loops() {
        let mut members: Vec<Id> = group.iter().map(|&i| net.ids[i]).collect();
        members.sort_by_key(|id| (position.get(id).copied().unwrap_or(usize::MAX), *id));
        if let Some(first) = members.first().filter(|id| out.contains(id)) {
            loops.insert(*first, members);
        }
    }
    let mut problems = Vec::new();
    for id in ordered.iter().map(|(id, _)| id).chain(undated.iter()) {
        let r = &rows[id];
        let key = r.key();
        for l in blocked_by.get(id).into_iter().flatten() {
            if let Some((begin, end)) = too_early(l) {
                let blocker = key_of(&l.from).unwrap_or_default();
                problems.push(problem(
                    ScheduleProblemKind::StartsBeforeBlockerEnds,
                    &key,
                    Some(blocker.clone()),
                    "schedule-starts-before-blocker",
                    &[
                        ("task", key.clone()),
                        ("start", begin.to_string()),
                        ("blocker", blocker),
                        ("end", end.to_string()),
                    ],
                ));
            }
        }
        if let Some(members) = loops.get(id) {
            let mut p = problem(
                ScheduleProblemKind::DependencyLoop,
                &key,
                None,
                "schedule-dependency-loop",
                &[("task", key.clone()), ("count", members.len().to_string())],
            );
            p.others = members[1..].iter().filter_map(key_of).collect();
            problems.push(p);
        }
        if let Some(parent) = r.parent.and_then(|p| rows.get(&p)) {
            let pk = parent.key();
            if let (Some(begin), Some(ps)) = (r.dates.begin(), parent.dates.start)
                && begin < ps
            {
                problems.push(problem(
                    ScheduleProblemKind::OutsideParent,
                    &key,
                    Some(pk.clone()),
                    "schedule-starts-before-parent",
                    &[
                        ("task", key.clone()),
                        ("start", begin.to_string()),
                        ("parent", pk.clone()),
                        ("parent_start", ps.to_string()),
                    ],
                ));
            }
            if let (Some(end), Some(pd)) = (r.dates.end(), parent.dates.due)
                && end > pd
            {
                problems.push(problem(
                    ScheduleProblemKind::OutsideParent,
                    &key,
                    Some(pk.clone()),
                    "schedule-ends-after-parent",
                    &[
                        ("task", key.clone()),
                        ("end", end.to_string()),
                        ("parent", pk),
                        ("parent_due", pd.to_string()),
                    ],
                ));
            }
        }
        if !r.closed {
            if let Some(due) = r.dates.due.filter(|d| *d < today) {
                problems.push(problem(
                    ScheduleProblemKind::Overdue,
                    &key,
                    None,
                    "schedule-overdue",
                    &[("task", key.clone()), ("due", due.to_string())],
                ));
            }
            if let (Some(start), None) = (r.dates.start, r.dates.due) {
                problems.push(problem(
                    ScheduleProblemKind::NoDueDate,
                    &key,
                    None,
                    "schedule-no-due-date",
                    &[("task", key.clone()), ("start", start.to_string())],
                ));
            }
        }
    }

    let mut holidays = super::workdays::holidays_of(tx, only)?;
    holidays.truncate(MAX_HOLIDAYS);
    let calendar = ScheduleCalendar {
        work_days: super::workdays::weekdays_of(week),
        holidays,
    };
    let projects = projects_of(tx, &shown_projects)?;

    Ok(Schedule {
        today: today.to_string(),
        range: span.map(range),
        tasks,
        unscheduled,
        unscheduled_total,
        dependencies,
        problems,
        critical_path,
        baseline,
        projects,
        calendar,
    })
}

/// The projects `projects`, `folder` and `project` name, in that order:
/// for a folder its top-level projects in sidebar order. A caller limited
/// to a project sees only the projects of its limit.
fn asked_projects(
    tx: &Transaction<'_>,
    input: &ScheduleInput,
) -> Result<Vec<super::lookup::ProjectRow>, Failure> {
    let mut out: Vec<super::lookup::ProjectRow> = Vec::new();
    let push = |p: super::lookup::ProjectRow, out: &mut Vec<super::lookup::ProjectRow>| {
        if !out.iter().any(|o| o.id == p.id) {
            out.push(p);
        }
    };
    if let Some(p) = &input.project {
        push(super::lookup::project(tx, "project", p)?, &mut out);
    }
    for p in &input.projects {
        push(super::lookup::project(tx, "projects", p)?, &mut out);
    }
    if let Some(text) = input.folder.as_deref().filter(|t| !t.trim().is_empty()) {
        let (folder, _) = super::folder::find(tx, "folder", text)?;
        let ids: Vec<Id> = {
            let mut stmt = tx.prepare_cached(
                "SELECT id FROM projects WHERE folder_id = ?1 AND parent_id IS NULL
                    AND deleted_at IS NULL ORDER BY rank, id",
            )?;
            stmt.query_map([b(folder)], |r| id_at(r, 0))?
                .collect::<Result<_, _>>()?
        };
        for id in ids {
            if let Some(p) = super::lookup::project_by_id(tx, id)? {
                push(p, &mut out);
            }
        }
    }
    Ok(out)
}

/// Each project's key, name and colour, in the order given.
fn projects_of(tx: &Transaction<'_>, ids: &[Id]) -> Result<Vec<ScheduleProject>, Failure> {
    let mut stmt =
        tx.prepare_cached("SELECT key, name, hue, auto_schedule FROM projects WHERE id = ?1")?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(p) = stmt
            .query_row([b(*id)], |r| {
                Ok(ScheduleProject {
                    key: r.get(0)?,
                    name: r.get(1)?,
                    hue: parse_enum(&r.get::<_, String>(2)?).unwrap_or(Hue::Blue),
                    schedule_automatically: r.get(3)?,
                })
            })
            .optional()?
        {
            out.push(p);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// The critical path

/// The tasks' times on the critical path, rolled up to parents, and the
/// path itself.
struct PlanOut {
    timing: HashMap<Id, TaskTiming>,
    path: Option<CriticalPath>,
}

/// The end the critical path counts back from, as the input names it.
fn critical_target(
    q: &QueryCtx<'_>,
    input: &ScheduleInput,
    rows: &HashMap<Id, Entry>,
) -> Result<Option<Day>, Failure> {
    let Some(text) = input
        .target
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    else {
        return Ok(None);
    };
    let tx = q.tx;
    if let Ok(day) = super::task::parse_date(tx, &q.env.zone, q.now, "target", text) {
        return Ok(Some(day));
    }
    if let Ok(task) = super::lookup::task(tx, "target", text) {
        let due = rows.get(&task.id).and_then(|r| r.dates.due).or_else(|| {
            fields::read(tx, TASK, task.id, "due_date")
                .ok()
                .flatten()
                .and_then(|v| v.as_str().and_then(|d| d.parse().ok()))
        });
        return due.map(Some).ok_or_else(|| {
            messages::invalid(
                "target",
                "schedule-target-no-date",
                &[("target", text.to_owned())],
            )
        });
    }
    if let Some(project) = &input.project {
        let project = super::lookup::project(tx, "project", project)?;
        let found: Option<Option<String>> = tx
            .query_row(
                "SELECT due_date FROM versions WHERE project_id = ?1 AND name_fold = ?2",
                gk_store::rusqlite::params![b(project.id), gk_core::fold(text)],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(due) = found {
            return day(due).map(Some).ok_or_else(|| {
                messages::invalid(
                    "target",
                    "schedule-target-no-date",
                    &[("target", text.to_owned())],
                )
            });
        }
    }
    Err(messages::invalid(
        "target",
        "schedule-target-unknown",
        &[("target", text.to_owned())],
    ))
}

/// A task's length and earliest start for the critical path: from its
/// dates, else from its estimate; `None` when it has neither.
fn work_of(r: &Entry, week: &Calendar, hours_per_day: u32) -> Option<Work> {
    if let (Some(begin), Some(end)) = (r.dates.begin(), r.dates.end()) {
        return Some(Work {
            days: week.length(begin, end),
            not_before: Some(week.begin_index(begin)),
            included: true,
        });
    }
    let minutes = r.estimate.filter(|m| *m > 0)?;
    let per_day = i64::from(hours_per_day.max(1)) * 60;
    Some(Work {
        days: ((minutes + per_day - 1) / per_day).max(1),
        not_before: None,
        included: true,
    })
}

fn timing_out(t: &Timing, week: &Calendar) -> Option<TaskTiming> {
    let d = |i: i64| week.day(i).ok().map(|d| d.to_string());
    Some(TaskTiming {
        earliest_start: d(t.earliest_start)?,
        earliest_finish: d(t.earliest_finish)?,
        latest_start: d(t.latest_start)?,
        latest_finish: d(t.latest_finish)?,
        slack_days: t.slack(),
        critical: t.critical(),
    })
}

/// Works out the critical path of `considered` over the links between
/// them, and rolls each parent up from its subtasks.
#[allow(clippy::too_many_arguments)]
fn plan_of(
    rows: &HashMap<Id, Entry>,
    children: &HashMap<Id, Vec<Id>>,
    links: &[Link],
    considered: &[Id],
    week: &Calendar,
    hours_per_day: u32,
    target: Option<Day>,
    today: Day,
) -> PlanOut {
    let index: HashMap<Id, usize> = considered
        .iter()
        .enumerate()
        .map(|(i, id)| (*id, i))
        .collect();
    let deps = links.iter().filter_map(|l| {
        Some(Dependency {
            from: *index.get(&l.from)?,
            to: *index.get(&l.to)?,
            lag_days: l.lag_days.unwrap_or(0),
        })
    });
    let graph = Graph::new(considered.len(), deps);
    let mut left_out = Vec::new();
    let work: Vec<Work> = considered
        .iter()
        .map(|id| {
            let r = &rows[id];
            work_of(r, week, hours_per_day).unwrap_or_else(|| {
                if !children.contains_key(id) && !r.closed && left_out.len() < MAX_LISTED {
                    left_out.push(LeftOutTask {
                        key: r.key(),
                        reason: TimingLeftOut::NoDatesOrEstimate,
                    });
                }
                Work {
                    days: 1,
                    not_before: None,
                    included: false,
                }
            })
        })
        .collect();
    let begin = considered
        .iter()
        .filter_map(|id| rows[id].dates.begin())
        .min()
        .map_or_else(|| week.begin_index(today), |d| week.begin_index(d));
    let plan = critical::critical_path(&graph, &work, begin, target.map(|d| week.end_index(d)));
    for &i in plan.in_loops.iter().take(MAX_LISTED) {
        left_out.push(LeftOutTask {
            key: rows[&considered[i]].key(),
            reason: TimingLeftOut::DependencyLoop,
        });
    }
    let mut own: HashMap<Id, Timing> = HashMap::new();
    for (i, t) in plan.timing.iter().enumerate() {
        if let Some(t) = t {
            own.insert(considered[i], *t);
        }
    }
    // A parent spans its subtasks: the earliest of their starts, the latest
    // of their finishes, and the least slack among them.
    let mut timing = HashMap::with_capacity(considered.len());
    for id in considered {
        let t = if children.contains_key(id) {
            let mut rolled: Option<(Timing, i64)> = None;
            for d in descendants(children, *id) {
                let Some(t) = own.get(&d) else { continue };
                rolled = Some(match rolled {
                    None => (*t, t.slack()),
                    Some((a, slack)) => (
                        Timing {
                            earliest_start: a.earliest_start.min(t.earliest_start),
                            earliest_finish: a.earliest_finish.max(t.earliest_finish),
                            latest_start: a.latest_start.min(t.latest_start),
                            latest_finish: a.latest_finish.max(t.latest_finish),
                        },
                        slack.min(t.slack()),
                    ),
                });
            }
            rolled.and_then(|(t, slack)| {
                let mut out = timing_out(&t, week)?;
                out.slack_days = slack;
                out.critical = slack <= 0;
                Some(out)
            })
        } else {
            own.get(id).and_then(|t| timing_out(t, week))
        };
        if let Some(t) = t {
            timing.insert(*id, t);
        }
    }
    let path = match (plan.end, plan.finish) {
        (Some(end), Some(finish)) => match (week.day(end), week.day(finish)) {
            (Ok(end), Ok(finish)) => Some(CriticalPath {
                end: end.to_string(),
                finish: finish.to_string(),
                working_days_per_week: week.per_week(),
                tasks: Vec::new(),
                left_out,
            }),
            _ => None,
        },
        _ => None,
    };
    PlanOut { timing, path }
}

/// Per task of the projects of `project_ids`, its slack and whether it is
/// critical, each project worked out on its own: for the query terms
/// `is:critical` and `slack`.
pub(crate) fn slack_of_projects(
    tx: &Transaction<'_>,
    project_ids: &[Id],
    today: Day,
) -> Result<Vec<(Id, i64, bool)>, Failure> {
    let mut rows = HashMap::new();
    rows_where(tx, "t.project_id", project_ids, &mut rows)?;
    let mut children: HashMap<Id, Vec<Id>> = HashMap::new();
    for r in rows.values() {
        if let Some(p) = r.parent {
            children.entry(p).or_default().push(r.id);
        }
    }
    let links = links(tx)?;
    let units = super::task::units(tx)?;
    let mut calendars = super::workdays::Calendars::load(tx)?;
    calendars.read(tx, project_ids)?;
    let mut by_project: HashMap<Id, Vec<Id>> = HashMap::new();
    for r in rows.values() {
        by_project.entry(r.project).or_default().push(r.id);
    }
    let mut out = Vec::new();
    for (project, mut ids) in by_project {
        ids.sort();
        let plan = plan_of(
            &rows,
            &children,
            &links,
            &ids,
            calendars.of(project),
            units.hours_per_day(),
            None,
            today,
        );
        for (id, t) in plan.timing {
            out.push((id, t.slack_days, t.critical));
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// Baselines

/// A task's dates in a baseline, with its slip against `now`.
fn baseline_dates(entry: &super::baseline::Entry, now: &Dates) -> Option<BaselineDates> {
    let then = Dates::new(day(entry.start.clone()), day(entry.due.clone()));
    let slip = match (now.end(), then.end()) {
        (Some(a), Some(b)) => Some(a.days_since_epoch() - b.days_since_epoch()),
        _ => None,
    };
    Some(BaselineDates {
        start_date: entry.start.clone(),
        due_date: entry.due.clone(),
        slip_days: slip,
    })
}

/// The tasks of a baseline that are no longer dated tasks of its project.
fn removed_since(
    tx: &Transaction<'_>,
    rows: &HashMap<Id, Entry>,
    project: Id,
    entries: &HashMap<Id, super::baseline::Entry>,
) -> Result<ScheduleBaseline, Failure> {
    let mut gone: Vec<(&Id, &super::baseline::Entry)> = entries
        .iter()
        .filter(|(id, _)| {
            rows.get(id)
                .is_none_or(|r| r.project != project || !r.dates.is_dated())
        })
        .collect();
    gone.sort_by(|a, b| a.1.key.cmp(&b.1.key).then(a.0.cmp(b.0)));
    let total = u32::try_from(gone.len()).unwrap_or(u32::MAX);
    let mut removed = Vec::new();
    for (id, e) in gone.into_iter().take(MAX_LISTED) {
        let deleted = if rows.contains_key(id) {
            false
        } else {
            tx.query_row(
                "SELECT deleted_at IS NOT NULL FROM tasks WHERE id = ?1",
                [b(*id)],
                |r| r.get::<_, bool>(0),
            )
            .optional()?
            .unwrap_or(true)
        };
        removed.push(RemovedTask {
            key: e.key.clone(),
            title: e.title.clone(),
            start_date: e.start.clone(),
            due_date: e.due.clone(),
            deleted,
        });
    }
    Ok(ScheduleBaseline {
        id: String::new(),
        name: String::new(),
        created_at: String::new(),
        removed,
        removed_total: total,
    })
}

// ---------------------------------------------------------------------
// Trying out a move

/// A day given to the preview, `YYYY-MM-DD` only.
fn preview_day(field: &str, text: Option<&str>) -> Result<Option<Day>, Failure> {
    text.filter(|t| !t.trim().is_empty())
        .map(|t| {
            t.trim().parse::<Day>().map_err(|_| {
                messages::invalid(
                    field,
                    "schedule-preview-date",
                    &[("field", field.to_owned())],
                )
            })
        })
        .transpose()
}

/// What "also move dependents" would move if task `key` got the given
/// dates: the same walk as `move_dependents`, on dates held in memory.
fn preview(q: &QueryCtx<'_>, input: SchedulePreviewInput) -> Result<SchedulePreview, Failure> {
    let start = preview_day("start_date", input.start_date.as_deref())?;
    let due = preview_day("due_date", input.due_date.as_deref())?;
    if let (Some(s), Some(d)) = (start, due)
        && s > d
    {
        return Err(messages::invalid(
            "start_date",
            "schedule-preview-reversed",
            &[],
        ));
    }
    let task = super::lookup::task(q.tx, "key", &input.key)?;
    let links = links(q.tx)?;
    let net = numbered(&links);
    let Some(&root) = net.index.get(&task.id) else {
        return Ok(SchedulePreview::default());
    };
    let reach = net.graph.dependents(root);
    if reach.is_empty() {
        return Ok(SchedulePreview::default());
    }
    let ids: Vec<Id> = reach.iter().map(|&i| net.ids[i]).collect();
    let mut rows = HashMap::new();
    rows_where(q.tx, "t.id", &ids, &mut rows)?;
    let n = net.ids.len();
    let mut dates = vec![Dates::default(); n];
    let mut movable = vec![false; n];
    for (i, id) in net.ids.iter().enumerate() {
        if let Some(r) = rows.get(id) {
            dates[i] = r.dates;
            movable[i] = !r.closed && r.project_active;
        }
    }
    dates[root] = Dates::new(start, due);
    // A loop or a date out of range: the change itself will say what is
    // wrong; nothing moves.
    let shifts = rules::shift_dependents(&net.graph, &dates, root, &movable).unwrap_or_default();
    let moved = shifts
        .iter()
        .filter_map(|s| {
            let id = net.ids[s.task];
            let r = rows.get(&id)?;
            Some(MovedTask {
                key: r.key(),
                days: s.days,
                start_date: s.dates.start.map(|d| d.to_string()),
                due_date: s.dates.due.map(|d| d.to_string()),
                id: id.to_string(),
            })
        })
        .collect();
    Ok(SchedulePreview { moved })
}

// ---------------------------------------------------------------------
// Also move dependents

/// Whether a task's due date must be written before its start date when
/// both change: when the new start comes after the current due date, the
/// start written first would pass it, which the store refuses. Otherwise
/// the start goes first, for the same reason the other way round.
pub(crate) fn due_first(
    tx: &Transaction<'_>,
    task: Id,
    new_start: Option<&serde_json::Value>,
) -> Result<bool, Failure> {
    let Some(start) = new_start.and_then(serde_json::Value::as_str) else {
        return Ok(false);
    };
    let due = fields::read(tx, TASK, task, "due_date")?;
    // Days are `YYYY-MM-DD`, so text order is date order.
    Ok(due
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .is_some_and(|d| start > d))
}

/// Moves the tasks that depend on task `root` (which has its new dates
/// already) later where they must, to begin after their blockers end; see
/// `gk_core::schedule::shift_dependents`. Closed tasks and tasks the
/// caller can't see stay; tasks of archived projects stay too, with a
/// warning when they now begin too early. Every move is part of the
/// running command, so it is one change in history.
pub(crate) fn move_dependents(
    w: &mut WriteCtx<'_>,
    root: Id,
    override_claim: bool,
    warnings: &mut Vec<String>,
) -> Result<Vec<MovedTask>, Failure> {
    let links = links(w.tx())?;
    let net = numbered(&links);
    let Some(&start) = net.index.get(&root) else {
        return Ok(Vec::new());
    };
    let reach = net.graph.dependents(start);
    if reach.is_empty() {
        return Ok(Vec::new());
    }
    let mut ids: Vec<Id> = reach.iter().map(|&i| net.ids[i]).collect();
    ids.push(root);
    let mut rows = HashMap::new();
    rows_where(w.tx(), "t.id", &ids, &mut rows)?;
    let n = net.ids.len();
    let mut dates = vec![Dates::default(); n];
    let mut movable = vec![false; n];
    for (i, id) in net.ids.iter().enumerate() {
        if let Some(r) = rows.get(id) {
            dates[i] = r.dates;
            movable[i] = !r.closed && r.project_active;
        }
    }
    let shifts =
        rules::shift_dependents(&net.graph, &dates, start, &movable).map_err(|e| match e {
            ShiftError::Loop { tasks } => {
                let first = tasks
                    .first()
                    .and_then(|&i| rows.get(&net.ids[i]))
                    .map(Entry::key)
                    .unwrap_or_default();
                Failure::Op(messages::hint(
                    messages::conflict(
                        "schedule-move-loop",
                        &[("task", first), ("count", tasks.len().to_string())],
                    ),
                    "schedule-move-loop-hint",
                    &[],
                ))
            }
            ShiftError::Day(e) => super::task::invalid("move_dependents", e),
        })?;

    let mut now = dates;
    let mut changed = vec![false; n];
    changed[start] = true;
    let mut moved = Vec::with_capacity(shifts.len());
    for s in &shifts {
        let id = net.ids[s.task];
        let Some(r) = rows.get(&id) else { continue };
        let key = r.key();
        super::claim::guard(w, id, &key, override_claim)?;
        let project = Some(r.project);
        // Later dates: the due date first, so the start never passes it.
        if let Some(d) = s.dates.due {
            fields::set(w, TASK, id, project, "due_date", text(d.to_string()))?;
        }
        if let Some(d) = s.dates.start {
            fields::set(w, TASK, id, project, "start_date", text(d.to_string()))?;
        }
        now[s.task] = s.dates;
        changed[s.task] = true;
        moved.push(MovedTask {
            key,
            days: s.days,
            start_date: s.dates.start.map(|d| d.to_string()),
            due_date: s.dates.due.map(|d| d.to_string()),
            id: id.to_string(),
        });
    }
    // Open tasks of archived projects that stayed and now begin too early.
    for &i in &reach {
        let Some(r) = rows.get(&net.ids[i]) else {
            continue;
        };
        if r.closed || r.project_active {
            continue;
        }
        let late = net.graph.blocked_by(i).any(|d| {
            changed[d.from] && rules::starts_too_early(&now[d.from], &now[i], d.lag_days).is_some()
        });
        if late {
            warnings.push(messages::text(
                "schedule-dependent-archived",
                &[("task", r.key()), ("project", r.project_key.clone())],
            ));
        }
    }
    Ok(moved)
}
