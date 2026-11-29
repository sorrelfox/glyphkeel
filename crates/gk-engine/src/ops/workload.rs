// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The workload per week: the remaining estimated work of open tasks,
//! planned on working days from today on, against each week's capacity.
//! The rules are written down with the report's types in
//! `gk_api::ops::workload`.
//!
//! Which days are worked, and for how long, is asked of [`WorkingTime`]
//! alone: both the capacity and the spreading of a task's work go through
//! it, so a working-day calendar (holidays, shorter days) changes only it.

use std::collections::{BTreeMap, HashMap, HashSet};

use gk_api::ops::common::Hue;
use gk_api::ops::settings::WeekStart;
use gk_api::ops::workload::{
    ReportWorkload, WorkloadGroup, WorkloadGroupBy, WorkloadInput, WorkloadOutside, WorkloadReport,
    WorkloadSegment, WorkloadTask, WorkloadWeek,
};
use gk_core::workdays::Calendar;
use gk_core::{Day, Id, Weekday, fold, worklog};
use gk_query::{Compiled, SqlEnv};
use serde_json::Value;

use super::desc;
use super::lookup::{self, id_at};
use super::task::invalid;
use super::time::csv_line;
use crate::failure::Failure;
use crate::flow::round2;
use crate::messages;
use crate::registry::{QueryCtx, Registry};

/// The weeks shown unless asked otherwise.
const WEEKS_DEFAULT: u32 = 6;
/// The most weeks a report shows.
const WEEKS_MAX: u32 = 26;
/// The most tasks listed per week, and as unscheduled or overdue.
const TASKS_MAX: usize = 200;
/// The most days one task's work is walked over.
const SPAN_MAX: i64 = 3660;

pub(super) fn register(r: &mut Registry) {
    r.query::<ReportWorkload, _>(desc::<ReportWorkload>(), |q, input| workload(q, &input));
}

// ---------------------------------------------------------------------
// Working time

/// The workspace's working time: which days are worked and for how many
/// minutes. Everything that needs capacity asks this, so that a calendar
/// with days off plugs in here and nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkingTime {
    week: Calendar,
    minutes_per_day: i64,
}

impl WorkingTime {
    /// The working time the settings give: `days_per_week` days from
    /// Monday, `hours_per_day` hours each.
    #[cfg(test)]
    pub(crate) fn new(hours_per_day: u32, days_per_week: u32) -> Self {
        Self {
            week: Calendar::first_days(days_per_week),
            minutes_per_day: i64::from(hours_per_day.clamp(1, 24)) * 60,
        }
    }

    /// The working time of a working-day calendar (its days of the week
    /// and holidays), `hours_per_day` hours each working day.
    pub(crate) fn on(calendar: Calendar, hours_per_day: u32) -> Self {
        Self {
            week: calendar,
            minutes_per_day: i64::from(hours_per_day.clamp(1, 24)) * 60,
        }
    }

    /// The working minutes of `day`; 0 on a day off.
    pub(crate) fn minutes_on(&self, day: Day) -> i64 {
        if self.week.is_working(day) {
            self.minutes_per_day
        } else {
            0
        }
    }

    /// The capacity of `from..=to`, in minutes, and its working days.
    pub(crate) fn capacity(&self, from: Day, to: Day) -> (i64, u32) {
        let (mut minutes, mut days) = (0, 0);
        let mut day = from;
        while day <= to {
            let m = self.minutes_on(day);
            if m > 0 {
                minutes += m;
                days += 1;
            }
            match day.add_days(1) {
                Ok(next) => day = next,
                Err(_) => break,
            }
        }
        (minutes, days)
    }
}

// ---------------------------------------------------------------------
// Spreading a task's work

/// Where a task's remaining work goes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Plan {
    /// Minutes on days, in order.
    Days(Vec<(Day, f64)>),
    /// Without dates.
    Unscheduled,
    /// Due before today.
    Overdue,
}

fn days(from: Day, to: Day) -> impl Iterator<Item = Day> {
    let span = (to.days_since_epoch() - from.days_since_epoch()).clamp(-1, SPAN_MAX);
    (0..=span).filter_map(move |i| from.add_days(i).ok())
}

/// Plans `remaining` minutes of a task with these dates, from `today` on,
/// by the rules in `gk_api::ops::workload`.
pub(crate) fn spread(
    time: &WorkingTime,
    today: Day,
    start: Option<Day>,
    due: Option<Day>,
    remaining: f64,
) -> Plan {
    match (start, due) {
        (None, None) => Plan::Unscheduled,
        (_, Some(due)) if due < today => Plan::Overdue,
        (Some(start), Some(due)) => {
            let begin = start.max(today);
            let weights: Vec<(Day, i64)> = days(begin, due)
                .map(|d| (d, time.minutes_on(d)))
                .filter(|(_, m)| *m > 0)
                .collect();
            let total: i64 = weights.iter().map(|(_, m)| m).sum();
            if total == 0 {
                return Plan::Days(vec![(due, remaining)]);
            }
            #[allow(clippy::cast_precision_loss)]
            let total = total as f64;
            #[allow(clippy::cast_precision_loss)]
            Plan::Days(
                weights
                    .into_iter()
                    .map(|(d, m)| (d, remaining * m as f64 / total))
                    .collect(),
            )
        }
        (None, Some(due)) => {
            // The due day first, then backwards, as late as the work allows.
            let mut left = remaining;
            let mut out: Vec<(Day, f64)> = Vec::new();
            let mut day = due;
            let mut walked = 0;
            while left > 0.0 && day >= today && walked <= SPAN_MAX {
                #[allow(clippy::cast_precision_loss)]
                let m = time.minutes_on(day) as f64;
                if m > 0.0 {
                    let part = left.min(m);
                    out.push((day, part));
                    left -= part;
                }
                walked += 1;
                match day.add_days(-1) {
                    Ok(prev) => day = prev,
                    Err(_) => break,
                }
            }
            if left > 0.0 {
                // What doesn't fit goes on the earliest working day planned.
                match out.last_mut() {
                    Some(first) => first.1 += left,
                    None => out.push((due, left)),
                }
            }
            out.reverse();
            Plan::Days(out)
        }
        (Some(start), None) => {
            let mut left = remaining;
            let mut out: Vec<(Day, f64)> = Vec::new();
            let mut day = start.max(today);
            let mut walked = 0;
            while left > 0.0 && walked <= SPAN_MAX {
                #[allow(clippy::cast_precision_loss)]
                let m = time.minutes_on(day) as f64;
                if m > 0.0 {
                    let part = left.min(m);
                    out.push((day, part));
                    left -= part;
                }
                walked += 1;
                match day.add_days(1) {
                    Ok(next) => day = next,
                    Err(_) => break,
                }
            }
            if left > 0.0 {
                match out.last_mut() {
                    Some(last) => last.1 += left,
                    None => out.push((start.max(today), left)),
                }
            }
            Plan::Days(out)
        }
    }
}

// ---------------------------------------------------------------------
// The report

/// One open task as read.
struct Open {
    id: Id,
    project_key: String,
    project_name: String,
    project_hue: Option<Hue>,
    key: String,
    title: String,
    start: Option<Day>,
    due: Option<Day>,
    estimate: Option<i64>,
    spent: i64,
    version: i64,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn hours(minutes: f64) -> f64 {
    round2(minutes / 60.0)
}

fn weekday(start: WeekStart) -> Weekday {
    match start {
        WeekStart::Monday => Weekday::Monday,
        WeekStart::Saturday => Weekday::Saturday,
        WeekStart::Sunday => Weekday::Sunday,
    }
}

fn hue(text: String) -> Option<Hue> {
    serde_json::from_value(Value::String(text)).ok()
}

#[allow(clippy::too_many_lines)]
fn workload(q: &QueryCtx<'_>, input: &WorkloadInput) -> Result<WorkloadReport, Failure> {
    let tx = q.tx;
    let zone = &q.env.zone;
    let today = zone.day_of(q.now);
    let settings = super::settings::load(tx)?;
    // The workspace's calendar: its working days of the week and holidays.
    let time = WorkingTime::on(
        super::workdays::Calendars::load(tx)?.workspace().clone(),
        settings.hours_per_day,
    );
    let weeks = input.weeks.unwrap_or(WEEKS_DEFAULT);
    if !(1..=WEEKS_MAX).contains(&weeks) {
        return Err(messages::invalid(
            "weeks",
            "workload-weeks",
            &[("max", WEEKS_MAX.to_string())],
        ));
    }
    let asked = match &input.from {
        Some(t) => worklog::parse_work_day(t, today).map_err(|e| invalid("from", e))?,
        None => today,
    };
    let week_start = input.week_start.unwrap_or(settings.week_start);
    let from = worklog::week_start(asked, weekday(week_start));
    let to = from
        .add_days(i64::from(weeks) * 7 - 1)
        .map_err(|e| invalid("weeks", e))?;
    let group_by = input.group_by.unwrap_or_default();

    let projects: Option<HashSet<Id>> = match &input.project {
        Some(p) if !p.trim().is_empty() => {
            let p = lookup::project(tx, "project", p)?;
            Some(super::project::subtree(tx, p.id)?.into_iter().collect())
        }
        _ => None,
    };
    let matching: Option<HashSet<Id>> = match input.query.as_deref().map(str::trim) {
        Some(src) if !src.is_empty() => {
            let (_, checked) = super::query::compile(tx, zone, q.now, src, "query")?;
            let compiled = Compiled::new(
                &checked,
                &SqlEnv {
                    now: q.now,
                    scope: None,
                    default_sort: Vec::new(),
                },
            );
            Some(
                super::query::matching_ids(tx, &compiled)?
                    .into_iter()
                    .collect(),
            )
        }
        _ => None,
    };

    let mut open: Vec<Open> = Vec::new();
    let mut allowed: HashMap<Id, bool> = HashMap::new();
    {
        let mut stmt = tx.prepare_cached(
            "SELECT t.id, t.project_id, p.key, p.name, p.hue, p.key || '-' || t.number, t.title,
                    t.start_date, t.due_date, t.estimate_min, t.spent_min, t.version
               FROM tasks t
               JOIN projects p ON p.id = t.project_id
               JOIN statuses s ON s.id = t.status_id
              WHERE t.deleted_at IS NULL AND p.deleted_at IS NULL AND p.state = 'active'
                AND s.category IN ('todo', 'in_progress')
                AND NOT EXISTS (SELECT 1 FROM tasks c
                                 WHERE c.parent_id = t.id AND c.deleted_at IS NULL
                                   AND c.estimate_min > 0)
                AND (t.start_date IS NOT NULL OR t.due_date IS NOT NULL
                     OR t.estimate_min > t.spent_min)
              ORDER BY p.key, t.number",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                id_at(r, 0)?,
                id_at(r, 1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<i64>>(9)?,
                r.get::<_, i64>(10)?,
                r.get::<_, i64>(11)?,
            ))
        })?;
        for row in rows {
            let (id, project, pkey, pname, phue, key, title, start, due, estimate, spent, version) =
                row?;
            if projects.as_ref().is_some_and(|p| !p.contains(&project))
                || matching.as_ref().is_some_and(|m| !m.contains(&id))
            {
                continue;
            }
            if crate::scope::active() {
                let ok = match allowed.get(&project) {
                    Some(ok) => *ok,
                    None => {
                        let ok = crate::scope::allows(tx, project)?;
                        allowed.insert(project, ok);
                        ok
                    }
                };
                if !ok {
                    continue;
                }
            }
            open.push(Open {
                id,
                project_key: pkey,
                project_name: pname,
                project_hue: hue(phue),
                key,
                title,
                start: start.and_then(|d| d.parse().ok()),
                due: due.and_then(|d| d.parse().ok()),
                estimate,
                spent,
                version,
            });
        }
    }

    // Labels, folded, with a name and colour each.
    let mut labels: HashMap<Id, Vec<String>> = HashMap::new();
    let mut label_names: HashMap<String, (String, Option<Hue>)> = HashMap::new();
    if group_by == WorkloadGroupBy::Label {
        let mut stmt = tx.prepare_cached(
            "SELECT tl.task_id, l.name, l.hue FROM task_labels tl
               JOIN labels l ON l.id = tl.label_id
              ORDER BY l.name_fold, l.rank",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((id_at(r, 0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        for row in rows {
            let (task, name, h) = row?;
            let key = fold(&name);
            label_names
                .entry(key.clone())
                .or_insert_with(|| (name, hue(h)));
            let list = labels.entry(task).or_default();
            if !list.contains(&key) {
                list.push(key);
            }
        }
    }

    let n_weeks = usize::try_from(weeks).unwrap_or(1);
    let week_of = |d: Day| -> Option<usize> {
        if d < from || d > to {
            return None;
        }
        usize::try_from((d.days_since_epoch() - from.days_since_epoch()) / 7).ok()
    };
    // Per week: (task index, minutes); per week and group: minutes.
    let mut in_week: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n_weeks];
    let mut by_group: Vec<BTreeMap<String, f64>> = vec![BTreeMap::new(); n_weeks];
    let mut group_info: HashMap<String, (String, Option<Hue>)> = HashMap::new();
    let mut unscheduled: Vec<(usize, f64)> = Vec::new();
    let mut overdue: Vec<(usize, f64)> = Vec::new();
    let mut without_estimate = 0usize;
    for (i, t) in open.iter().enumerate() {
        let Some(estimate) = t.estimate else {
            // Dated, and its days reach into the weeks from today on.
            let dated = t.start.is_some() || t.due.is_some();
            if dated
                && t.start.is_none_or(|s| s <= to)
                && t.due.is_none_or(|d| d >= from.max(today))
            {
                without_estimate += 1;
            }
            continue;
        };
        #[allow(clippy::cast_precision_loss)]
        let remaining = (estimate - t.spent).max(0) as f64;
        if remaining <= 0.0 {
            continue;
        }
        match spread(&time, today, t.start, t.due, remaining) {
            Plan::Unscheduled => unscheduled.push((i, remaining)),
            Plan::Overdue => overdue.push((i, remaining)),
            Plan::Days(parts) => {
                let mut per_week: BTreeMap<usize, f64> = BTreeMap::new();
                for (d, m) in parts {
                    if let Some(w) = week_of(d) {
                        *per_week.entry(w).or_default() += m;
                    }
                }
                let groups: Vec<String> = match group_by {
                    WorkloadGroupBy::None => Vec::new(),
                    WorkloadGroupBy::Project => {
                        group_info
                            .entry(t.project_key.clone())
                            .or_insert_with(|| (t.project_name.clone(), t.project_hue));
                        vec![t.project_key.clone()]
                    }
                    WorkloadGroupBy::Label => match labels.get(&t.id) {
                        Some(keys) if !keys.is_empty() => {
                            for k in keys {
                                if let Some(info) = label_names.get(k) {
                                    group_info.entry(k.clone()).or_insert_with(|| info.clone());
                                }
                            }
                            keys.clone()
                        }
                        _ => {
                            group_info
                                .entry(String::new())
                                .or_insert_with(|| (String::new(), None));
                            vec![String::new()]
                        }
                    },
                };
                for (w, m) in per_week {
                    in_week[w].push((i, m));
                    if !groups.is_empty() {
                        #[allow(clippy::cast_precision_loss)]
                        let share = m / groups.len() as f64;
                        for g in &groups {
                            *by_group[w].entry(g.clone()).or_default() += share;
                        }
                    }
                }
            }
        }
    }

    let task_of = |i: usize, minutes: f64| -> WorkloadTask {
        let t = &open[i];
        #[allow(clippy::cast_precision_loss)]
        let remaining = (t.estimate.unwrap_or(0) - t.spent).max(0) as f64;
        WorkloadTask {
            key: t.key.clone(),
            title: t.title.clone(),
            project: t.project_key.clone(),
            start_date: t.start.map(|d| d.to_string()),
            due_date: t.due.map(|d| d.to_string()),
            remaining_hours: hours(remaining),
            hours: hours(minutes),
            version: t.version,
        }
    };
    let listed = |mut parts: Vec<(usize, f64)>| -> Vec<WorkloadTask> {
        parts.sort_by(|a, b| {
            b.1.total_cmp(&a.1)
                .then_with(|| open[a.0].key.cmp(&open[b.0].key))
        });
        parts
            .into_iter()
            .take(TASKS_MAX)
            .map(|(i, m)| task_of(i, m))
            .collect()
    };
    let outside = |parts: Vec<(usize, f64)>| -> WorkloadOutside {
        WorkloadOutside {
            count: count(parts.len()),
            hours: hours(parts.iter().map(|p| p.1).sum()),
            tasks: listed(parts),
        }
    };

    // The groups, the most hours first, then by key; tasks without a label last.
    let mut groups: Vec<WorkloadGroup> = group_info
        .into_iter()
        .map(|(key, (name, hue))| {
            let total: f64 = by_group.iter().filter_map(|g| g.get(&key)).sum();
            WorkloadGroup {
                key,
                name,
                hue,
                hours: hours(total),
            }
        })
        .collect();
    groups.sort_by(|a, b| {
        a.key
            .is_empty()
            .cmp(&b.key.is_empty())
            .then_with(|| b.hours.total_cmp(&a.hours))
            .then_with(|| a.key.cmp(&b.key))
    });

    let mut out_weeks: Vec<WorkloadWeek> = Vec::with_capacity(n_weeks);
    let (mut planned_all, mut capacity_all, mut over_weeks) = (0.0, 0i64, 0u32);
    for (w, parts) in in_week.into_iter().enumerate() {
        #[allow(clippy::cast_possible_wrap)]
        let start = from
            .add_days(w as i64 * 7)
            .map_err(|e| invalid("from", e))?;
        let end = start.add_days(6).map_err(|e| invalid("from", e))?;
        let (capacity, working_days) = if end < today {
            (0, 0)
        } else {
            time.capacity(start.max(today), end)
        };
        let planned: f64 = parts.iter().map(|p| p.1).sum();
        let planned_h = hours(planned);
        #[allow(clippy::cast_precision_loss)]
        let capacity_h = hours(capacity as f64);
        let over = planned_h > capacity_h;
        if over {
            over_weeks += 1;
        }
        planned_all += planned;
        capacity_all += capacity;
        let segments = groups
            .iter()
            .filter_map(|g| {
                by_group[w].get(&g.key).map(|m| WorkloadSegment {
                    key: g.key.clone(),
                    hours: hours(*m),
                })
            })
            .collect();
        out_weeks.push(WorkloadWeek {
            start: start.to_string(),
            end: end.to_string(),
            working_days,
            capacity_hours: capacity_h,
            planned_hours: planned_h,
            over,
            over_hours: if over {
                round2(planned_h - capacity_h)
            } else {
                0.0
            },
            segments,
            task_count: count(parts.len()),
            tasks: listed(parts),
        });
    }

    let csv = input.csv.then(|| {
        let mut out = String::new();
        let mut header = vec![
            "week_start".to_owned(),
            "week_end".to_owned(),
            "working_days".to_owned(),
            "capacity_hours".to_owned(),
            "planned_hours".to_owned(),
            "over".to_owned(),
            "tasks".to_owned(),
        ];
        header.extend(groups.iter().map(|g| g.name.clone()));
        let cells: Vec<&str> = header.iter().map(String::as_str).collect();
        csv_line(&mut out, &cells);
        for w in &out_weeks {
            let mut row = vec![
                w.start.clone(),
                w.end.clone(),
                w.working_days.to_string(),
                w.capacity_hours.to_string(),
                w.planned_hours.to_string(),
                w.over.to_string(),
                w.task_count.to_string(),
            ];
            row.extend(groups.iter().map(|g| {
                w.segments
                    .iter()
                    .find(|s| s.key == g.key)
                    .map_or_else(|| "0".to_owned(), |s| s.hours.to_string())
            }));
            let cells: Vec<&str> = row.iter().map(String::as_str).collect();
            csv_line(&mut out, &cells);
        }
        out
    });

    #[allow(clippy::cast_precision_loss)]
    let capacity_hours = hours(capacity_all as f64);
    Ok(WorkloadReport {
        from: from.to_string(),
        to: to.to_string(),
        today: today.to_string(),
        hours_per_day: settings.hours_per_day,
        days_per_week: settings.days_per_week,
        week_start,
        group_by,
        groups,
        weeks: out_weeks,
        planned_hours: hours(planned_all),
        capacity_hours,
        over_weeks,
        unscheduled: outside(unscheduled),
        overdue: outside(overdue),
        without_estimate: count(without_estimate),
        csv,
    })
}

/// The workload, as `report.workload` gives it.
pub(crate) fn workload_report(
    q: &QueryCtx<'_>,
    input: &WorkloadInput,
) -> Result<WorkloadReport, Failure> {
    workload(q, input)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn day(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn plan(start: Option<&str>, due: Option<&str>, minutes: f64) -> Vec<(String, f64)> {
        let time = WorkingTime::new(8, 5);
        // Monday 23 November 2026.
        match spread(
            &time,
            day("2026-11-23"),
            start.map(day),
            due.map(day),
            minutes,
        ) {
            Plan::Days(d) => d.into_iter().map(|(d, m)| (d.to_string(), m)).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_range_over_a_weekend_uses_only_its_working_days() {
        // Friday to Monday: two working days, 16 h.
        assert_eq!(
            plan(Some("2026-11-27"), Some("2026-11-30"), 960.0),
            [
                ("2026-11-27".to_owned(), 480.0),
                ("2026-11-30".to_owned(), 480.0)
            ]
        );
    }

    #[test]
    fn a_due_date_alone_fills_the_days_before_it() {
        // 20 h due on a Tuesday: Tuesday 8, Monday 8, the Friday before 4.
        assert_eq!(
            plan(None, Some("2026-12-01"), 1200.0),
            [
                ("2026-11-27".to_owned(), 240.0),
                ("2026-11-30".to_owned(), 480.0),
                ("2026-12-01".to_owned(), 480.0),
            ]
        );
        // More than fits between today and the due day lands on today.
        assert_eq!(
            plan(None, Some("2026-11-24"), 1200.0),
            [
                ("2026-11-23".to_owned(), 720.0),
                ("2026-11-24".to_owned(), 480.0)
            ]
        );
    }

    #[test]
    fn a_start_alone_fills_forwards_and_the_past_is_skipped() {
        assert_eq!(
            plan(Some("2026-11-02"), None, 600.0),
            [
                ("2026-11-23".to_owned(), 480.0),
                ("2026-11-24".to_owned(), 120.0)
            ]
        );
    }

    #[test]
    fn a_range_of_days_off_puts_the_work_on_its_last_day() {
        assert_eq!(
            plan(Some("2026-11-28"), Some("2026-11-29"), 60.0),
            [("2026-11-29".to_owned(), 60.0)]
        );
    }

    #[test]
    fn without_dates_or_past_due_the_work_is_apart() {
        let time = WorkingTime::new(8, 5);
        let today = day("2026-11-23");
        assert_eq!(spread(&time, today, None, None, 60.0), Plan::Unscheduled);
        assert_eq!(
            spread(&time, today, None, Some(day("2026-11-20")), 60.0),
            Plan::Overdue
        );
    }

    #[test]
    fn capacity_leaves_out_holidays() {
        let cal = Calendar::default().with_holidays([day("2026-11-26")]);
        let (m, d) = WorkingTime::on(cal, 8).capacity(day("2026-11-23"), day("2026-11-29"));
        assert_eq!((m, d), (4 * 8 * 60, 4));
    }

    #[test]
    fn capacity_follows_the_working_week() {
        let (m, d) = WorkingTime::new(6, 4).capacity(day("2026-11-23"), day("2026-11-29"));
        assert_eq!((m, d), (4 * 6 * 60, 4));
    }
}
