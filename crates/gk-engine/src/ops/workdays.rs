// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars, holidays, and automatic scheduling.
//!
//! A calendar is the working days of the week (the workspace's setting, or
//! the project's own) less the holidays (the workspace's, and the
//! project's own). History keeps a holiday as its `record` field, so
//! adding and removing one can be undone.
//!
//! In a project that schedules automatically, [`after_command`] runs after
//! every command, inside it: when the command changed a task's start, due
//! date or estimate, the tasks that depend on it move later where they
//! must, on working days, as changes of the same command by the same
//! actor. So one Undo takes the change and the moves back together, and
//! status rules and agent limits see the moves as any other change.

use std::collections::{HashMap, HashSet};

use gk_api::ops::recurrence::Weekday as ApiWeekday;
use gk_api::ops::schedule::MovedTask;
use gk_api::ops::workdays::{
    Holiday, HolidayAdd, HolidayAddInput, HolidayChange, HolidayDelete, HolidayDeleteInput,
    HolidayImport, HolidayImportInput, Reschedule, RescheduleInput, RescheduleResult, WorkCalendar,
    WorkCalendarGet, WorkCalendarInput,
};
use gk_core::workdays::{self as rules, Calendar, Mobility, RescheduleError, Rescheduling};
use gk_core::{Day, Id, Weekday};
use gk_store::StoreError;
use gk_store::rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::desc;
use super::fields::{self, TASK, text};
use super::lookup::{self, b, id_at, opt_id_at};
use super::schedule::{Entry, Numbered, links, numbered, rows_where};
use crate::failure::Failure;
use crate::messages;
use crate::registry::{QueryCtx, Registry};
use crate::write::WriteCtx;

/// History's name for holidays.
pub(crate) const ENTITY: &str = "holiday";
/// The recorded field with the holiday.
pub(crate) const RECORD: &str = "record";
/// The longest holiday name, in characters.
const NAME_MAX: usize = 200;
/// The most holidays one import adds.
const IMPORT_MAX: usize = 2_000;
/// The largest holiday file read, in bytes.
const FILE_MAX: u64 = 4 * 1024 * 1024;

pub(super) fn register(r: &mut Registry) {
    r.query::<WorkCalendarGet, _>(desc::<WorkCalendarGet>(), get);
    r.command::<HolidayAdd, _>(desc::<HolidayAdd>(), add);
    r.command::<HolidayDelete, _>(desc::<HolidayDelete>(), delete);
    r.command::<HolidayImport, _>(desc::<HolidayImport>(), import);
    r.command::<Reschedule, _>(desc::<Reschedule>(), reschedule);
}

// ---------------------------------------------------------------------
// Days of the week

const API_WEEK: [ApiWeekday; 7] = [
    ApiWeekday::Mon,
    ApiWeekday::Tue,
    ApiWeekday::Wed,
    ApiWeekday::Thu,
    ApiWeekday::Fri,
    ApiWeekday::Sat,
    ApiWeekday::Sun,
];
const CORE_WEEK: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

fn core_day(d: ApiWeekday) -> Weekday {
    API_WEEK
        .iter()
        .position(|w| *w == d)
        .map_or(Weekday::Monday, |i| CORE_WEEK[i])
}

fn api_day(d: Weekday) -> ApiWeekday {
    CORE_WEEK
        .iter()
        .position(|w| *w == d)
        .map_or(ApiWeekday::Mon, |i| API_WEEK[i])
}

/// `days` sorted from Monday without repeats; refused when empty.
pub(crate) fn checked_days(field: &str, days: &[ApiWeekday]) -> Result<Vec<ApiWeekday>, Failure> {
    let out: Vec<ApiWeekday> = API_WEEK
        .iter()
        .copied()
        .filter(|d| days.contains(d))
        .collect();
    if out.is_empty() {
        return Err(messages::invalid(field, "workdays-none", &[]));
    }
    Ok(out)
}

/// The workspace's working days of the week.
pub(crate) fn workspace_days(tx: &Transaction<'_>) -> Result<Vec<ApiWeekday>, Failure> {
    let s = super::settings::load(tx)?;
    if s.work_days.is_empty() {
        let n = usize::try_from(s.days_per_week.clamp(1, 7)).unwrap_or(5);
        Ok(API_WEEK[..n].to_vec())
    } else {
        Ok(s.work_days)
    }
}

/// A project's own working days of the week; empty: the workspace's.
pub(crate) fn project_days(tx: &Transaction<'_>, project: Id) -> Result<Vec<ApiWeekday>, Failure> {
    let raw: Option<String> = tx
        .query_row(
            "SELECT work_days FROM projects WHERE id = ?1",
            [b(project)],
            |r| r.get(0),
        )
        .optional()?
        .flatten();
    Ok(raw
        .and_then(|t| serde_json::from_str::<Vec<ApiWeekday>>(&t).ok())
        .unwrap_or_default())
}

// ---------------------------------------------------------------------
// Calendars

/// The calendars of projects, read once each.
#[derive(Debug)]
pub(crate) struct Calendars {
    days: Vec<ApiWeekday>,
    holidays: Vec<Day>,
    workspace: Calendar,
    projects: HashMap<Id, Calendar>,
}

impl Calendars {
    /// The workspace's calendar, ready to give each project's.
    pub(crate) fn load(tx: &Transaction<'_>) -> Result<Self, Failure> {
        let days = workspace_days(tx)?;
        let holidays = holiday_days(tx, None)?;
        let core: Vec<Weekday> = days.iter().map(|d| core_day(*d)).collect();
        let workspace = Calendar::new(&core, holidays.iter().copied());
        Ok(Self {
            days,
            holidays,
            workspace,
            projects: HashMap::new(),
        })
    }

    /// The workspace's calendar.
    pub(crate) fn workspace(&self) -> &Calendar {
        &self.workspace
    }

    /// Reads the calendar of each of `projects` that isn't read yet.
    pub(crate) fn read(&mut self, tx: &Transaction<'_>, projects: &[Id]) -> Result<(), Failure> {
        for p in projects {
            if self.projects.contains_key(p) {
                continue;
            }
            let own = project_days(tx, *p)?;
            let extra = holiday_days(tx, Some(*p))?;
            let cal = if own.is_empty() && extra.is_empty() {
                self.workspace.clone()
            } else {
                let days: Vec<Weekday> = if own.is_empty() { &self.days } else { &own }
                    .iter()
                    .map(|d| core_day(*d))
                    .collect();
                Calendar::new(&days, self.holidays.iter().chain(extra.iter()).copied())
            };
            self.projects.insert(*p, cal);
        }
        Ok(())
    }

    /// Project `project`'s calendar, once read; else the workspace's.
    pub(crate) fn of(&self, project: Id) -> &Calendar {
        self.projects.get(&project).unwrap_or(&self.workspace)
    }
}

/// The holidays of the workspace (`None`) or of a project alone, by day.
fn holiday_days(tx: &Transaction<'_>, project: Option<Id>) -> Result<Vec<Day>, Failure> {
    let mut stmt = tx.prepare_cached(
        "SELECT day FROM holidays WHERE ifnull(project_id, x'') = ifnull(?1, x'') ORDER BY day",
    )?;
    let days = stmt
        .query_map([project.map(b)], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(days.into_iter().filter_map(|d| d.parse().ok()).collect())
}

/// The holidays of the workspace, and of `project` too when given, by
/// day.
pub(crate) fn holidays_of(
    tx: &Transaction<'_>,
    project: Option<Id>,
) -> Result<Vec<Holiday>, Failure> {
    let mut out = listed(tx, None, None, None)?;
    if let Some(p) = project {
        out.extend(listed(tx, Some(p), None, None)?);
        out.sort_by(|a, b| a.day.cmp(&b.day));
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// Stored holidays

/// A holiday as history records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) project: Option<String>,
    pub(crate) day: String,
    pub(crate) name: String,
    pub(crate) created_at: i64,
    pub(crate) created_by_kind: String,
    pub(crate) created_by_name: String,
}

fn load(tx: &Transaction<'_>, id: Id) -> Result<Option<Record>, StoreError> {
    Ok(tx
        .query_row(
            "SELECT project_id, day, name, created_at, created_by_kind, created_by_name
               FROM holidays WHERE id = ?1",
            [b(id)],
            |r| {
                Ok(Record {
                    project: opt_id_at(r, 0)?.map(|p| p.to_string()),
                    day: r.get(1)?,
                    name: r.get(2)?,
                    created_at: r.get(3)?,
                    created_by_kind: r.get(4)?,
                    created_by_name: r.get(5)?,
                })
            },
        )
        .optional()?)
}

/// Holiday `id` as history records it, or `None`.
pub(crate) fn raw(tx: &Transaction<'_>, id: Id) -> Result<Option<Value>, StoreError> {
    load(tx, id)?
        .map(|r| serde_json::to_value(r).map_err(|e| StoreError::Corrupt(e.to_string())))
        .transpose()
}

/// Writes holiday `id` as history recorded it (`None` removes it), without
/// recording.
pub(crate) fn write_raw(w: &WriteCtx<'_>, id: Id, value: Option<&Value>) -> Result<(), Failure> {
    let Some(value) = value else {
        w.tx()
            .execute("DELETE FROM holidays WHERE id = ?1", [b(id)])?;
        return Ok(());
    };
    let r: Record = serde_json::from_value(value.clone())
        .map_err(|e| Failure::Store(StoreError::Corrupt(e.to_string())))?;
    let project: Option<Id> = r.project.as_deref().and_then(|p| p.parse().ok());
    w.tx().execute(
        "INSERT INTO holidays (id, project_id, day, name, created_at, created_by_kind,
                               created_by_name)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (id) DO UPDATE SET project_id = excluded.project_id, day = excluded.day,
                name = excluded.name, created_at = excluded.created_at,
                created_by_kind = excluded.created_by_kind,
                created_by_name = excluded.created_by_name",
        params![
            b(id),
            project.map(b),
            r.day,
            r.name,
            r.created_at,
            r.created_by_kind,
            r.created_by_name
        ],
    )?;
    Ok(())
}

/// Writes back what history recorded of a holiday and records it.
pub(crate) fn apply(
    w: &mut WriteCtx<'_>,
    id: Id,
    project: Option<Id>,
    value: Option<Value>,
) -> Result<(), Failure> {
    let before = raw(w.tx(), id)?;
    write_raw(w, id, value.as_ref())?;
    w.record_field(ENTITY, id, project, RECORD, before, value);
    Ok(())
}

/// The holidays of the workspace (`None`) or of a project alone, within
/// the days given, by day.
fn listed(
    tx: &Transaction<'_>,
    project: Option<Id>,
    from: Option<Day>,
    to: Option<Day>,
) -> Result<Vec<Holiday>, Failure> {
    let key = match project {
        Some(p) => lookup::project_by_id(tx, p)?.map(|p| p.key),
        None => None,
    };
    let mut stmt = tx.prepare_cached(
        "SELECT id, day, name FROM holidays
          WHERE ifnull(project_id, x'') = ifnull(?1, x'')
            AND (?2 IS NULL OR day >= ?2) AND (?3 IS NULL OR day <= ?3)
          ORDER BY day",
    )?;
    let rows = stmt
        .query_map(
            params![
                project.map(b),
                from.map(|d| d.to_string()),
                to.map(|d| d.to_string())
            ],
            |r| {
                Ok(Holiday {
                    id: id_at(r, 0)?.to_string(),
                    day: r.get(1)?,
                    name: r.get(2)?,
                    project: key.clone(),
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn optional_day(field: &str, text: Option<&str>) -> Result<Option<Day>, Failure> {
    text.map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| {
            t.parse::<Day>().map_err(|_| {
                messages::invalid(
                    field,
                    "schedule-preview-date",
                    &[("field", field.to_owned())],
                )
            })
        })
        .transpose()
}

fn get(q: &QueryCtx<'_>, input: WorkCalendarInput) -> Result<WorkCalendar, Failure> {
    let from = optional_day("from", input.from.as_deref())?;
    let to = optional_day("to", input.to.as_deref())?;
    let project = input
        .project
        .as_deref()
        .map(|p| lookup::project(q.tx, "project", p))
        .transpose()?;
    let workspace = workspace_days(q.tx)?;
    let mut holidays = listed(q.tx, None, from, to)?;
    let Some(p) = project else {
        return Ok(WorkCalendar {
            project: None,
            work_days: workspace,
            own_work_days: false,
            schedule_automatically: false,
            holidays,
        });
    };
    let own = project_days(q.tx, p.id)?;
    holidays.extend(listed(q.tx, Some(p.id), from, to)?);
    holidays.sort_by(|a, b| a.day.cmp(&b.day).then(a.project.cmp(&b.project)));
    let auto: bool = q.tx.query_row(
        "SELECT auto_schedule FROM projects WHERE id = ?1",
        [b(p.id)],
        |r| r.get(0),
    )?;
    Ok(WorkCalendar {
        project: Some(p.key),
        own_work_days: !own.is_empty(),
        work_days: if own.is_empty() { workspace } else { own },
        schedule_automatically: auto,
        holidays,
    })
}

/// The project a holiday command names, active; `None` for the
/// workspace's calendar.
fn target(w: &WriteCtx<'_>, project: Option<&str>) -> Result<Option<lookup::ProjectRow>, Failure> {
    let Some(text) = project.filter(|t| !t.trim().is_empty()) else {
        return Ok(None);
    };
    let p = lookup::project(w.tx(), "project", text)?;
    lookup::ensure_active(&p)?;
    Ok(Some(p))
}

fn check_name(name: &str) -> Result<String, Failure> {
    let name = name.trim();
    if name.chars().count() > NAME_MAX {
        return Err(messages::invalid(
            "name",
            "holiday-name-long",
            &[("max", NAME_MAX.to_string())],
        ));
    }
    Ok(name.to_owned())
}

/// The holiday of `day` in the calendar of `project`, if there is one.
fn existing(tx: &Transaction<'_>, project: Option<Id>, day: Day) -> Result<Option<Id>, Failure> {
    Ok(tx
        .query_row(
            "SELECT id FROM holidays WHERE ifnull(project_id, x'') = ifnull(?1, x'') AND day = ?2",
            params![project.map(b), day.to_string()],
            |r| id_at(r, 0),
        )
        .optional()?)
}

/// Adds a holiday and records it; the holiday as shown.
fn insert(
    w: &mut WriteCtx<'_>,
    project: Option<&lookup::ProjectRow>,
    day: Day,
    name: String,
    index: u64,
) -> Result<Holiday, Failure> {
    let id = Id::generate_at(u64::try_from(w.now()).unwrap_or(0).saturating_add(index));
    let caller = w.caller().actor.clone();
    let record = Record {
        project: project.map(|p| p.id.to_string()),
        day: day.to_string(),
        name: name.clone(),
        created_at: w.now(),
        created_by_kind: caller.kind.as_str().to_owned(),
        created_by_name: caller.name,
    };
    let value = serde_json::to_value(&record)
        .map_err(|e| Failure::Store(StoreError::Corrupt(e.to_string())))?;
    write_raw(w, id, Some(&value))?;
    w.record_field(ENTITY, id, project.map(|p| p.id), RECORD, None, Some(value));
    Ok(Holiday {
        id: id.to_string(),
        day: day.to_string(),
        name,
        project: project.map(|p| p.key.clone()),
    })
}

fn add(w: &mut WriteCtx<'_>, input: HolidayAddInput) -> Result<HolidayChange, Failure> {
    let project = target(w, input.project.as_deref())?;
    let day = super::task::date_input(w, "day", &input.day)?;
    let name = check_name(&input.name)?;
    if existing(w.tx(), project.as_ref().map(|p| p.id), day)?.is_some() {
        return Err(Failure::Op(messages::conflict(
            "holiday-taken",
            &[("day", day.to_string())],
        )));
    }
    let added = insert(w, project.as_ref(), day, name, 0)?;
    Ok(HolidayChange {
        holidays: vec![added],
        skipped: 0,
        group: w.group_if_changed(),
    })
}

fn delete(w: &mut WriteCtx<'_>, input: HolidayDeleteInput) -> Result<HolidayChange, Failure> {
    let project = target(w, input.project.as_deref())?;
    let pid = project.as_ref().map(|p| p.id);
    let text = input.holiday.trim();
    let id = match text.parse::<Day>() {
        Ok(day) => existing(w.tx(), pid, day)?,
        Err(_) => text.parse::<Id>().ok().filter(|id| {
            load(w.tx(), *id)
                .ok()
                .flatten()
                .is_some_and(|r| r.project.as_deref() == pid.map(|p| p.to_string()).as_deref())
        }),
    }
    .ok_or_else(|| {
        Failure::Op(messages::not_found(
            "holiday-not-found",
            &[("holiday", text.to_owned())],
        ))
    })?;
    let Some(record) = load(w.tx(), id)? else {
        return Err(Failure::Op(messages::not_found(
            "holiday-not-found",
            &[("holiday", text.to_owned())],
        )));
    };
    let before = raw(w.tx(), id)?;
    write_raw(w, id, None)?;
    w.record_field(ENTITY, id, pid, RECORD, before, None);
    Ok(HolidayChange {
        holidays: vec![Holiday {
            id: id.to_string(),
            day: record.day,
            name: record.name,
            project: project.map(|p| p.key),
        }],
        skipped: 0,
        group: w.group_if_changed(),
    })
}

fn import(w: &mut WriteCtx<'_>, input: HolidayImportInput) -> Result<HolidayChange, Failure> {
    let project = target(w, input.project.as_deref())?;
    let pid = project.as_ref().map(|p| p.id);
    let path = std::path::Path::new(&input.path);
    let unreadable = |e: &dyn std::fmt::Display| {
        messages::invalid(
            "path",
            "holiday-file-unreadable",
            &[("path", input.path.clone()), ("error", e.to_string())],
        )
    };
    let size = std::fs::metadata(path).map_err(|e| unreadable(&e))?.len();
    if size > FILE_MAX {
        return Err(messages::invalid(
            "path",
            "holiday-file-large",
            &[("path", input.path.clone())],
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| unreadable(&e))?;
    let text = String::from_utf8_lossy(&bytes);
    let found = rules::holidays_from_ics(&text, IMPORT_MAX);
    if found.is_empty() {
        return Err(messages::invalid(
            "path",
            "holiday-file-empty",
            &[("path", input.path.clone())],
        ));
    }
    let mut seen = HashSet::new();
    let mut added = Vec::new();
    let mut skipped = 0u32;
    for (i, (day, name)) in found.into_iter().enumerate() {
        if !seen.insert(day) || existing(w.tx(), pid, day)?.is_some() {
            skipped += 1;
            continue;
        }
        let name: String = name.chars().take(NAME_MAX).collect();
        if input.dry_run {
            added.push(Holiday {
                id: String::new(),
                day: day.to_string(),
                name,
                project: project.as_ref().map(|p| p.key.clone()),
            });
        } else {
            added.push(insert(w, project.as_ref(), day, name, i as u64)?);
        }
    }
    Ok(HolidayChange {
        holidays: added,
        skipped,
        group: w.group_if_changed(),
    })
}

// ---------------------------------------------------------------------
// Rescheduling

/// What a reschedule works on: the links, the tasks they join, and each
/// task's calendar.
struct Net {
    numbered: Numbered,
    rows: HashMap<Id, Entry>,
    calendars: Calendars,
}

fn net(tx: &Transaction<'_>) -> Result<Net, Failure> {
    let links = links(tx)?;
    let numbered = numbered(&links);
    let mut rows = HashMap::new();
    rows_where(tx, "t.id", &numbered.ids, &mut rows)?;
    let mut calendars = Calendars::load(tx)?;
    let projects: Vec<Id> = {
        let set: HashSet<Id> = rows.values().map(|r| r.project).collect();
        set.into_iter().collect()
    };
    calendars.read(tx, &projects)?;
    Ok(Net {
        numbered,
        rows,
        calendars,
    })
}

/// The moves `rules::reschedule` works out over `net`, as task IDs with
/// their entries. `moves(project)` says which tasks may move: those of
/// projects for which it is true; the others stay.
fn plan(
    net: &Net,
    roots: &[Id],
    moves: impl Fn(&Entry) -> bool,
    how: Rescheduling,
) -> Result<Vec<(Id, rules::Move)>, Failure> {
    let ids = &net.numbered.ids;
    let n = ids.len();
    let mut dates = vec![gk_core::Dates::default(); n];
    let mut mobility = vec![Mobility::Stays; n];
    for (i, id) in ids.iter().enumerate() {
        if let Some(r) = net.rows.get(id) {
            dates[i] = r.dates;
            mobility[i] = if r.closed || !r.project_active || !moves(r) {
                Mobility::Stays
            } else if r.pinned {
                Mobility::Pinned
            } else {
                Mobility::Moves
            };
        }
    }
    let root_numbers: Vec<usize> = roots
        .iter()
        .filter_map(|id| net.numbered.index.get(id).copied())
        .collect();
    if !roots.is_empty() && root_numbers.is_empty() {
        return Ok(Vec::new());
    }
    let workspace = net.calendars.workspace();
    let calendar = |i: usize| {
        net.rows
            .get(&ids[i])
            .map_or(workspace, |r| net.calendars.of(r.project))
    };
    let key = |i: usize| net.rows.get(&ids[i]).map(Entry::key).unwrap_or_default();
    let moves = rules::reschedule(
        &net.numbered.graph,
        &dates,
        &root_numbers,
        &mobility,
        calendar,
        how,
    )
    .map_err(|e| match e {
        RescheduleError::Loop { tasks } => Failure::Op(messages::hint(
            messages::conflict(
                "schedule-move-loop",
                &[
                    ("task", tasks.first().map(|&i| key(i)).unwrap_or_default()),
                    ("count", tasks.len().to_string()),
                ],
            ),
            "schedule-move-loop-hint",
            &[],
        )),
        RescheduleError::Pinned {
            task,
            blocker,
            earliest,
        } => Failure::Op(messages::hint(
            messages::conflict(
                "schedule-pinned-conflict",
                &[
                    ("task", key(task)),
                    ("blocker", key(blocker)),
                    ("earliest", earliest.to_string()),
                ],
            ),
            "schedule-pinned-conflict-hint",
            &[("task", key(task))],
        )),
        RescheduleError::Day(e) => super::task::invalid("start_date", e),
    })?;
    Ok(moves.into_iter().map(|m| (ids[m.task], m)).collect())
}

/// Writes the moves, each marked as made by scheduling.
fn write_moves(
    w: &mut WriteCtx<'_>,
    net: &Net,
    moves: &[(Id, rules::Move)],
) -> Result<Vec<MovedTask>, Failure> {
    let mut out = Vec::with_capacity(moves.len());
    for (id, m) in moves {
        let Some(r) = net.rows.get(id) else { continue };
        let key = r.key();
        super::claim::guard(w, *id, &key, false)?;
        let project = Some(r.project);
        let start = m.dates.start.map(|d| text(d.to_string())).unwrap_or(None);
        let due = m.dates.due.map(|d| text(d.to_string())).unwrap_or(None);
        // Later: the due date first, so the start never passes it; earlier:
        // the start first, for the same reason.
        let writes = if m.days >= 0 {
            [("due_date", due), ("start_date", start)]
        } else {
            [("start_date", start), ("due_date", due)]
        };
        for (field, value) in writes {
            if value.is_some() {
                fields::set(w, TASK, *id, project, field, value)?;
            }
        }
        w.moved_by_scheduling(*id);
        out.push(MovedTask {
            key,
            days: m.days,
            start_date: m.dates.start.map(|d| d.to_string()),
            due_date: m.dates.due.map(|d| d.to_string()),
            id: id.to_string(),
        });
    }
    Ok(out)
}

fn reschedule(w: &mut WriteCtx<'_>, input: RescheduleInput) -> Result<RescheduleResult, Failure> {
    let project = lookup::project(w.tx(), "project", &input.project)?;
    lookup::ensure_active(&project)?;
    let net = net(w.tx())?;
    let how = Rescheduling {
        every_blocker: true,
        earlier: input.earlier,
    };
    let moves = plan(&net, &[], |r| r.project == project.id, how)?;
    if input.dry_run {
        let moved = moves
            .iter()
            .filter_map(|(id, m)| {
                let r = net.rows.get(id)?;
                Some(MovedTask {
                    key: r.key(),
                    days: m.days,
                    start_date: m.dates.start.map(|d| d.to_string()),
                    due_date: m.dates.due.map(|d| d.to_string()),
                    id: id.to_string(),
                })
            })
            .collect();
        return Ok(RescheduleResult {
            moved,
            dry_run: true,
            group: None,
        });
    }
    let moved = write_moves(w, &net, &moves)?;
    Ok(RescheduleResult {
        moved,
        dry_run: false,
        group: w.group_if_changed(),
    })
}

/// Commands whose date changes never set off automatic scheduling: taking
/// changes back and forth, which restores the moves they made too, and
/// imports, which bring dates as they were.
fn sets_off(op: &str) -> bool {
    !(op.starts_with("history.")
        || op.starts_with("transfer.")
        || op == "schedule.reschedule"
        || op == "proposal.reject")
}

/// After a command: in projects that schedule automatically, moves the
/// tasks that depend on the tasks whose start, due date or estimate the
/// command changed, as part of the command. Returns the tasks moved.
pub(crate) fn after_command(w: &mut WriteCtx<'_>) -> Result<Vec<MovedTask>, Failure> {
    if !sets_off(w.op()) {
        return Ok(Vec::new());
    }
    let changed: Vec<(Id, Option<Id>)> = w
        .changes_of(TASK)
        .into_iter()
        .filter(|(id, _, fields)| {
            !w.is_moved_by_scheduling(*id)
                && ["start_date", "due_date", "estimate"]
                    .iter()
                    .any(|f| fields.contains_key(*f))
        })
        .map(|(id, project, _)| (id, project))
        .collect();
    if changed.is_empty() {
        return Ok(Vec::new());
    }
    let auto: HashSet<Id> = {
        let mut stmt = w.tx().prepare_cached(
            "SELECT id FROM projects WHERE auto_schedule = 1 AND deleted_at IS NULL",
        )?;
        stmt.query_map([], |r| id_at(r, 0))?
            .collect::<Result<_, _>>()?
    };
    let roots: Vec<Id> = changed
        .into_iter()
        .filter(|(_, p)| p.is_some_and(|p| auto.contains(&p)))
        .map(|(id, _)| id)
        .collect();
    if roots.is_empty() {
        return Ok(Vec::new());
    }
    let net = net(w.tx())?;
    let how = Rescheduling {
        every_blocker: false,
        earlier: false,
    };
    let moves = plan(&net, &roots, |r| r.auto_schedule, how)?;
    write_moves(w, &net, &moves)
}

/// Adds the tasks automatic scheduling moved to the `moved` list of a
/// task change's output.
pub(crate) fn update_output(
    op: &str,
    output: &mut Value,
    moved: Vec<MovedTask>,
) -> Result<(), Failure> {
    if moved.is_empty() || !matches!(op, "task.update" | "task.move") {
        return Ok(());
    }
    let Some(object) = output.as_object_mut() else {
        return Ok(());
    };
    let list = object
        .entry("moved")
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(items) = list.as_array_mut() {
        for m in moved {
            items.push(
                serde_json::to_value(m)
                    .map_err(|e| Failure::Store(StoreError::Corrupt(e.to_string())))?,
            );
        }
    }
    Ok(())
}

/// Whether project `project` schedules automatically.
pub(crate) fn schedules_automatically(tx: &Transaction<'_>, project: Id) -> Result<bool, Failure> {
    Ok(tx
        .query_row(
            "SELECT auto_schedule FROM projects WHERE id = ?1",
            [b(project)],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(false))
}

/// The day names of a calendar's working days, for outputs.
pub(crate) fn weekdays_of(cal: &Calendar) -> Vec<ApiWeekday> {
    cal.weekdays().into_iter().map(api_day).collect()
}
