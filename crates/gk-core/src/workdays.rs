// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars, and automatic scheduling on them.
//!
//! A [`Calendar`] is the days of the week that are working days (any of
//! the seven, such as Sunday to Thursday) and a list of holidays. Working
//! days are numbered: number 0 is the first working day on or after the
//! Monday 5 January 1970, and the numbers go on through the working days
//! only, both ways. The critical path ([`crate::critical`]) and the
//! automatic scheduling here count on those numbers.
//!
//! [`reschedule`] moves the tasks that depend on others so that each one
//! begins on the working day after its blockers end, plus the link's lag
//! in working days, and keeps each moved task's length in working days.
//! Nothing here reads a clock.

use std::collections::VecDeque;

use crate::day::{Day, DayError, Weekday};
use crate::schedule::{Dates, Graph};

/// Days since 1970 of the Monday 5 January 1970, which weeks count from.
const MONDAY: i64 = 4;

/// The days of the week from Monday, as [`Calendar`] numbers them.
const WEEK: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

/// Which days are working days: days of the week, less holidays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calendar {
    /// Whether each day of the week from Monday is a working day.
    mask: [bool; 7],
    /// The working days of the week, as positions from Monday.
    positions: Vec<i64>,
    /// How many working days come before each day of the week, from
    /// Monday.
    before: [i64; 8],
    /// The holidays that fall on working days of the week, by their number
    /// counted over the week's working days only (holidays included),
    /// sorted.
    holidays: Vec<i64>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self::first_days(5)
    }
}

impl Calendar {
    /// A calendar of these working days of the week and these holidays.
    /// Without any day of the week, every day is a working day; holidays
    /// on days off change nothing.
    #[must_use]
    pub fn new(days: &[Weekday], holidays: impl IntoIterator<Item = Day>) -> Self {
        let mut mask = [false; 7];
        for d in days {
            if let Some(i) = WEEK.iter().position(|w| w == d) {
                mask[i] = true;
            }
        }
        if !mask.contains(&true) {
            mask = [true; 7];
        }
        let positions: Vec<i64> = (0..7i64).filter(|&i| mask[i as usize]).collect();
        let mut before = [0i64; 8];
        for i in 0..7 {
            before[i + 1] = before[i] + i64::from(mask[i]);
        }
        let mut cal = Self {
            mask,
            positions,
            before,
            holidays: Vec::new(),
        };
        let mut raw: Vec<i64> = holidays
            .into_iter()
            .filter(|d| cal.on_working_weekday(*d))
            .map(|d| cal.raw_before(d))
            .collect();
        raw.sort_unstable();
        raw.dedup();
        cal.holidays = raw;
        cal
    }

    /// The first `days_per_week` days of the week from Monday (1 to 7; out
    /// of range values are brought into it), without holidays: five is
    /// Monday to Friday.
    #[must_use]
    pub fn first_days(days_per_week: u32) -> Self {
        let n = days_per_week.clamp(1, 7) as usize;
        Self::new(&WEEK[..n], [])
    }

    /// The same working days of the week with these holidays added.
    #[must_use]
    pub fn with_holidays(&self, holidays: impl IntoIterator<Item = Day>) -> Self {
        let days = self.weekdays();
        let mut out = Self::new(&days, []);
        let mut raw: Vec<i64> = self
            .holidays
            .iter()
            .copied()
            .chain(
                holidays
                    .into_iter()
                    .filter(|d| out.on_working_weekday(*d))
                    .map(|d| out.raw_before(d)),
            )
            .collect();
        raw.sort_unstable();
        raw.dedup();
        out.holidays = raw;
        out
    }

    /// The working days of the week, from Monday.
    #[must_use]
    pub fn weekdays(&self) -> Vec<Weekday> {
        WEEK.iter()
            .enumerate()
            .filter(|(i, _)| self.mask[*i])
            .map(|(_, w)| *w)
            .collect()
    }

    /// How many working days a week has, holidays aside.
    #[must_use]
    pub fn per_week(&self) -> u32 {
        u32::try_from(self.positions.len()).unwrap_or(5)
    }

    /// How many holidays fall on working days of the week.
    #[must_use]
    pub fn holiday_count(&self) -> usize {
        self.holidays.len()
    }

    fn week_position(day: Day) -> usize {
        (day.days_since_epoch() - MONDAY).rem_euclid(7) as usize
    }

    fn on_working_weekday(&self, day: Day) -> bool {
        self.mask[Self::week_position(day)]
    }

    /// How many working days of the week (holidays counted as working)
    /// come before `day`, from the epoch Monday; negative before it.
    fn raw_before(&self, day: Day) -> i64 {
        let n = day.days_since_epoch() - MONDAY;
        let weeks = n.div_euclid(7);
        let rest = n.rem_euclid(7) as usize;
        weeks * self.positions.len() as i64 + self.before[rest]
    }

    /// How many holidays have a number below `raw`.
    fn holidays_below(&self, raw: i64) -> i64 {
        self.holidays.partition_point(|&h| h < raw) as i64
    }

    /// The working day number of the first working day on or after `day`.
    fn index_before(&self, day: Day) -> i64 {
        let raw = self.raw_before(day);
        raw - self.holidays_below(raw)
    }

    /// Whether `day` is a working day.
    #[must_use]
    pub fn is_working(&self, day: Day) -> bool {
        self.on_working_weekday(day) && self.holidays.binary_search(&self.raw_before(day)).is_err()
    }

    /// Whether `day` is a holiday on a working day of the week.
    #[must_use]
    pub fn is_holiday(&self, day: Day) -> bool {
        self.on_working_weekday(day) && self.holidays.binary_search(&self.raw_before(day)).is_ok()
    }

    /// The working day number of `day` read as a beginning: a day off
    /// counts as the next working day.
    #[must_use]
    pub fn begin_index(&self, day: Day) -> i64 {
        self.index_before(day)
    }

    /// The working day number of `day` read as an end: a day off counts
    /// as the working day before it.
    #[must_use]
    pub fn end_index(&self, day: Day) -> i64 {
        match day.add_days(1) {
            Ok(next) => self.index_before(next) - 1,
            Err(_) => self.index_before(day),
        }
    }

    /// The day of working day number `index`.
    pub fn day(&self, index: i64) -> Result<Day, DayError> {
        // The number counted over the week's working days, holidays
        // included: each holiday at or below it pushes it on by one.
        let mut raw = index;
        loop {
            let next = index + self.holidays.partition_point(|&h| h <= raw) as i64;
            if next == raw {
                break;
            }
            raw = next;
        }
        let m = self.positions.len() as i64;
        let weeks = raw.div_euclid(m);
        let rest = raw.rem_euclid(m) as usize;
        Day::from_days_since_epoch(MONDAY + weeks * 7 + self.positions[rest])
    }

    /// How many working days `begin..=end` holds; at least one.
    #[must_use]
    pub fn length(&self, begin: Day, end: Day) -> i64 {
        (self.end_index(end) - self.begin_index(begin) + 1).max(1)
    }

    /// The first day a task blocked by a task ending on `blocker_end` may
    /// begin: the working day after it, plus `lag` working days.
    pub fn earliest_begin(&self, blocker_end: Day, lag: i64) -> Result<Day, DayError> {
        self.day(self.end_index(blocker_end) + 1 + lag.max(0))
    }

    /// `dates` moved so that they begin on `begin`, keeping their length in
    /// working days. A missing date stays missing.
    pub fn moved_to(&self, dates: &Dates, begin: Day) -> Result<Dates, DayError> {
        let (Some(from), Some(to)) = (dates.begin(), dates.end()) else {
            return Ok(*dates);
        };
        let first = self.begin_index(begin);
        let start = self.day(first)?;
        let end = self.day(first + self.length(from, to) - 1)?;
        Ok(Dates {
            start: dates.start.map(|_| start),
            due: dates.due.map(|_| end),
        })
    }
}

/// How a task takes part in [`reschedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mobility {
    /// It moves where it must.
    Moves,
    /// It keeps its dates, and the tasks after it are pushed by them:
    /// closed tasks, tasks of projects that don't schedule automatically,
    /// tasks the caller can't change.
    Stays,
    /// It is scheduled by hand: when it would have to move, the whole
    /// reschedule is refused.
    Pinned,
}

/// What [`reschedule`] should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rescheduling {
    /// Every blocker counts; otherwise only the tasks that changed (the
    /// roots and the tasks moved so far).
    pub every_blocker: bool,
    /// Tasks that could begin earlier move earlier too, to the first day
    /// their blockers allow. Otherwise nothing moves earlier.
    pub earlier: bool,
}

/// One task moved by [`reschedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// The task.
    pub task: usize,
    /// By how many calendar days it moved; negative when earlier.
    pub days: i64,
    /// Its dates after the move.
    pub dates: Dates,
}

/// Why [`reschedule`] can't do it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RescheduleError {
    /// The tasks block each other in a loop.
    #[error("the tasks block each other in a loop")]
    Loop {
        /// The tasks of the loop, sorted.
        tasks: Vec<usize>,
    },
    /// A task scheduled by hand would have to move.
    #[error("a task scheduled by hand would have to move")]
    Pinned {
        /// The pinned task.
        task: usize,
        /// The blocker that pushes it.
        blocker: usize,
        /// The first day it could begin.
        earliest: Day,
    },
    /// A date would leave the calendar's range.
    #[error(transparent)]
    Day(#[from] DayError),
}

/// Which tasks move, and where, so that each task after `roots` (or every
/// task, with no roots) begins after its blockers end, on working days:
/// the working day after the blocker's end, plus the link's lag in working
/// days of the blocked task's calendar (`calendar(task)`). A moved task
/// keeps its length in working days. The roots keep their dates.
///
/// The result is in the order the moves were worked out: blockers before
/// the tasks they block.
pub fn reschedule<'c>(
    graph: &Graph,
    dates: &[Dates],
    roots: &[usize],
    mobility: &[Mobility],
    calendar: impl Fn(usize) -> &'c Calendar,
    how: Rescheduling,
) -> Result<Vec<Move>, RescheduleError> {
    let n = graph.len().min(dates.len());
    let mut inside = vec![roots.is_empty(); n];
    let mut is_root = vec![false; n];
    if !roots.is_empty() {
        let mut queue: VecDeque<usize> = roots.iter().copied().filter(|&r| r < n).collect();
        for &r in &queue {
            inside[r] = true;
            is_root[r] = true;
        }
        while let Some(u) = queue.pop_front() {
            for d in graph.blocks(u) {
                if d.to < n && !inside[d.to] {
                    inside[d.to] = true;
                    queue.push_back(d.to);
                }
            }
        }
    }
    // Kahn's order over the tasks inside, counting only links among them.
    let mut waiting = vec![0usize; n];
    for u in 0..n {
        if inside[u] {
            waiting[u] = graph
                .blocked_by(u)
                .filter(|d| d.from < n && inside[d.from])
                .count();
        }
    }
    let mut ready: VecDeque<usize> = (0..n).filter(|&u| inside[u] && waiting[u] == 0).collect();
    let mut order = Vec::new();
    while let Some(u) = ready.pop_front() {
        order.push(u);
        for d in graph.blocks(u) {
            if d.to < n && inside[d.to] {
                waiting[d.to] -= 1;
                if waiting[d.to] == 0 {
                    ready.push_back(d.to);
                }
            }
        }
    }
    let count = inside.iter().filter(|x| **x).count();
    if order.len() < count {
        let mut tasks: Vec<usize> = graph
            .loops()
            .into_iter()
            .filter(|group| group.iter().any(|&t| t < n && inside[t]))
            .flatten()
            .collect();
        tasks.sort_unstable();
        return Err(RescheduleError::Loop { tasks });
    }

    let mut now: Vec<Dates> = dates[..n].to_vec();
    let mut changed = is_root.clone();
    let mut out = Vec::new();
    for &u in &order {
        if is_root[u] {
            continue;
        }
        let Some(begin) = now[u].begin() else {
            continue;
        };
        let cal = calendar(u);
        let mut need: Option<(Day, usize)> = None;
        for d in graph.blocked_by(u) {
            if d.from >= n || !(how.every_blocker || changed[d.from]) {
                continue;
            }
            let Some(end) = now[d.from].end() else {
                continue;
            };
            let earliest = cal.earliest_begin(end, d.lag_days)?;
            if need.is_none_or(|(n, _)| earliest > n) {
                need = Some((earliest, d.from));
            }
        }
        let Some((need, blocker)) = need else {
            continue;
        };
        // On a day off, a task begins on the next working day already.
        let begins = cal.day(cal.begin_index(begin))?;
        let later = begins < need;
        let earlier = how.earlier && begins > need;
        if !later && !earlier {
            continue;
        }
        match mobility.get(u).copied().unwrap_or(Mobility::Stays) {
            Mobility::Stays => continue,
            Mobility::Pinned => {
                if later {
                    return Err(RescheduleError::Pinned {
                        task: u,
                        blocker,
                        earliest: need,
                    });
                }
                continue;
            }
            Mobility::Moves => {}
        }
        let moved = cal.moved_to(&now[u], need)?;
        let days = moved
            .begin()
            .map_or(0, |b| b.days_since_epoch() - begin.days_since_epoch());
        if days == 0 && moved == now[u] {
            continue;
        }
        now[u] = moved;
        changed[u] = true;
        out.push(Move {
            task: u,
            days,
            dates: moved,
        });
    }
    Ok(out)
}

/// The holidays in an iCalendar (`.ics`) file: every event's first day
/// (`DTSTART`) and its summary, and each further day of an event that
/// lasts several (`DTEND` is the day after the last). Lines that don't
/// parse are left out. At most `max` days are read.
#[must_use]
pub fn holidays_from_ics(text: &str, max: usize) -> Vec<(Day, String)> {
    // Folded lines go on after a space or a tab.
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(rest) = raw.strip_prefix([' ', '\t'])
            && let Some(last) = lines.last_mut()
        {
            last.push_str(rest);
            continue;
        }
        lines.push(raw.to_owned());
    }
    let mut out = Vec::new();
    let mut in_event = false;
    let mut start: Option<Day> = None;
    let mut end: Option<Day> = None;
    let mut summary = String::new();
    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper == "BEGIN:VEVENT" {
            in_event = true;
            start = None;
            end = None;
            summary.clear();
            continue;
        }
        if upper == "END:VEVENT" {
            if let (true, Some(first)) = (in_event, start) {
                let last = end
                    .and_then(|e| e.add_days(-1).ok())
                    .filter(|l| *l >= first)
                    .unwrap_or(first);
                let mut d = first;
                // A long event is still a few weeks at most.
                for _ in 0..62 {
                    if d > last || out.len() >= max {
                        break;
                    }
                    out.push((d, unescape(&summary)));
                    match d.add_days(1) {
                        Ok(next) => d = next,
                        Err(_) => break,
                    }
                }
            }
            in_event = false;
            continue;
        }
        if !in_event {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let name = name.split(';').next().unwrap_or("").to_ascii_uppercase();
        match name.as_str() {
            "DTSTART" => start = ics_day(value),
            "DTEND" => end = ics_day(value),
            "SUMMARY" => value.clone_into(&mut summary),
            _ => {}
        }
    }
    out
}

/// The day of an iCalendar date or date-time value (`20261225`,
/// `20261225T000000Z`).
fn ics_day(value: &str) -> Option<Day> {
    let v = value.trim();
    let digits = v.get(..8)?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: u16 = digits[..4].parse().ok()?;
    let month: u8 = digits[4..6].parse().ok()?;
    let day: u8 = digits[6..8].parse().ok()?;
    Day::new(year, month, day).ok()
}

/// An iCalendar text value with its escapes undone.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::schedule::Dependency;

    fn day(s: &str) -> Day {
        s.parse().unwrap()
    }

    fn span(start: &str, due: &str) -> Dates {
        Dates::new(Some(day(start)), Some(day(due)))
    }

    fn link(from: usize, to: usize, lag: i64) -> Dependency {
        Dependency {
            from,
            to,
            lag_days: lag,
        }
    }

    #[test]
    fn a_monday_to_friday_week_skips_the_weekend() {
        let week = Calendar::default();
        assert_eq!(week.per_week(), 5);
        assert!(week.is_working(day("2026-11-27")));
        assert!(!week.is_working(day("2026-11-28")));
        assert!(!week.is_working(day("2026-11-29")));
        assert_eq!(
            week.begin_index(day("2026-11-28")),
            week.begin_index(day("2026-11-30"))
        );
        assert_eq!(
            week.end_index(day("2026-11-29")),
            week.end_index(day("2026-11-27"))
        );
        assert_eq!(week.length(day("2026-11-23"), day("2026-12-04")), 10);
        assert_eq!(week.length(day("2026-11-28"), day("2026-11-29")), 1);
        assert_eq!(
            Calendar::first_days(7).length(day("2026-11-23"), day("2026-12-04")),
            12
        );
    }

    #[test]
    fn a_sunday_to_thursday_week() {
        use Weekday::*;
        let week = Calendar::new(&[Sunday, Monday, Tuesday, Wednesday, Thursday], []);
        // Friday 27 and Saturday 28 November 2026 are off.
        assert!(week.is_working(day("2026-11-26")));
        assert!(!week.is_working(day("2026-11-27")));
        assert!(!week.is_working(day("2026-11-28")));
        assert!(week.is_working(day("2026-11-29")));
        // Thursday to the next working day: Sunday.
        assert_eq!(
            week.earliest_begin(day("2026-11-26"), 0).unwrap(),
            day("2026-11-29")
        );
        // Sunday 22 to Thursday 3 December: ten working days.
        assert_eq!(week.length(day("2026-11-22"), day("2026-12-03")), 10);
        for d in 0..60 {
            let x = day("2026-10-01").add_days(d).unwrap();
            if week.is_working(x) {
                assert_eq!(week.day(week.begin_index(x)).unwrap(), x, "{x}");
                assert_eq!(week.begin_index(x), week.end_index(x));
            }
        }
    }

    #[test]
    fn holidays_are_days_off() {
        // Christmas Friday 25 December 2026.
        let cal = Calendar::default().with_holidays([day("2026-12-25"), day("2026-12-26")]);
        assert_eq!(cal.holiday_count(), 1, "Saturday's holiday changes nothing");
        assert!(!cal.is_working(day("2026-12-25")));
        assert!(cal.is_holiday(day("2026-12-25")));
        assert!(cal.is_working(day("2026-12-24")));
        assert_eq!(
            cal.earliest_begin(day("2026-12-24"), 0).unwrap(),
            day("2026-12-28")
        );
        // Monday 21 to Friday 1 January: nine working days, not ten.
        assert_eq!(cal.length(day("2026-12-21"), day("2027-01-01")), 9);
        for d in -400..400 {
            let x = day("2026-12-01").add_days(d).unwrap();
            if cal.is_working(x) {
                assert_eq!(cal.day(cal.begin_index(x)).unwrap(), x, "{x}");
            } else {
                // A day off begins on the next working day and ends on the
                // one before.
                assert_eq!(cal.begin_index(x), cal.end_index(x) + 1, "{x}");
            }
        }
        // Holidays before 1970 still count right.
        let old = Calendar::default().with_holidays([day("1969-12-31")]);
        assert!(!old.is_working(day("1969-12-31")));
        assert_eq!(
            old.day(old.begin_index(day("1970-01-05"))).unwrap(),
            day("1970-01-05")
        );
        assert_eq!(
            old.earliest_begin(day("1969-12-30"), 0).unwrap(),
            day("1970-01-01")
        );
    }

    #[test]
    fn moving_keeps_the_length_in_working_days() {
        let cal = Calendar::default().with_holidays([day("2026-12-25")]);
        // Wednesday 23 to Thursday 24: two days; moved to Thursday 24,
        // it ends on Monday 28 over Christmas and the weekend.
        let moved = cal.moved_to(&span("2026-12-23", "2026-12-24"), day("2026-12-24"));
        assert_eq!(moved.unwrap(), span("2026-12-24", "2026-12-28"));
        let only_due = Dates::new(None, Some(day("2026-12-01")));
        assert_eq!(
            cal.moved_to(&only_due, day("2026-12-25")).unwrap(),
            Dates::new(None, Some(day("2026-12-28")))
        );
    }

    /// A → B → C with lags of one and zero working days, on a week with
    /// Christmas off: moving A two days later moves B and C by working
    /// days, over the weekend and the holiday.
    #[test]
    fn a_chain_moves_by_working_days() {
        let cal = Calendar::default().with_holidays([day("2026-12-25")]);
        let g = Graph::new(3, [link(0, 1, 1), link(1, 2, 0)]);
        let mut dates = vec![
            span("2026-12-14", "2026-12-18"),
            span("2026-12-22", "2026-12-23"),
            span("2026-12-24", "2026-12-24"),
        ];
        // A now ends on Tuesday 22 instead of Friday 18.
        dates[0] = span("2026-12-16", "2026-12-22");
        let moves = reschedule(
            &g,
            &dates,
            &[0],
            &[Mobility::Moves; 3],
            |_| &cal,
            Rescheduling {
                every_blocker: false,
                earlier: false,
            },
        )
        .unwrap();
        // B: one working day after Tuesday 22 is Thursday 24, two days
        // long over Christmas: Thursday 24 and Monday 28.
        assert_eq!(moves[0].task, 1);
        assert_eq!(moves[0].dates, span("2026-12-24", "2026-12-28"));
        assert_eq!(moves[0].days, 2);
        // C follows on Tuesday 29.
        assert_eq!(moves[1].task, 2);
        assert_eq!(moves[1].dates, span("2026-12-29", "2026-12-29"));
    }

    #[test]
    fn a_pinned_task_refuses_and_others_stay() {
        let cal = Calendar::default();
        let g = Graph::new(3, [link(0, 1, 0), link(1, 2, 0)]);
        let dates = vec![
            span("2026-11-30", "2026-12-04"),
            span("2026-12-02", "2026-12-02"),
            span("2026-12-03", "2026-12-03"),
        ];
        let how = Rescheduling {
            every_blocker: false,
            earlier: false,
        };
        let pinned = [Mobility::Moves, Mobility::Pinned, Mobility::Moves];
        let err = reschedule(&g, &dates, &[0], &pinned, |_| &cal, how).unwrap_err();
        assert_eq!(
            err,
            RescheduleError::Pinned {
                task: 1,
                blocker: 0,
                earliest: day("2026-12-07"),
            }
        );
        // A task that stays (closed, say) pushes the ones after it by its
        // own dates only.
        let stays = [Mobility::Moves, Mobility::Stays, Mobility::Moves];
        assert!(
            reschedule(&g, &dates, &[0], &stays, |_| &cal, how)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn reschedule_all_can_pull_earlier_and_finds_loops() {
        let cal = Calendar::default();
        let g = Graph::new(2, [link(0, 1, 0)]);
        let dates = vec![
            span("2026-11-30", "2026-11-30"),
            span("2026-12-10", "2026-12-11"),
        ];
        let all = Rescheduling {
            every_blocker: true,
            earlier: false,
        };
        let m = [Mobility::Moves; 2];
        assert!(
            reschedule(&g, &dates, &[], &m, |_| &cal, all)
                .unwrap()
                .is_empty()
        );
        let earlier = Rescheduling {
            every_blocker: true,
            earlier: true,
        };
        let moves = reschedule(&g, &dates, &[], &m, |_| &cal, earlier).unwrap();
        assert_eq!(moves[0].dates, span("2026-12-01", "2026-12-02"));
        assert_eq!(moves[0].days, -9);

        let looped = Graph::new(2, [link(0, 1, 0), link(1, 0, 0)]);
        assert_eq!(
            reschedule(&looped, &dates, &[], &m, |_| &cal, all).unwrap_err(),
            RescheduleError::Loop { tasks: vec![0, 1] }
        );
    }

    #[test]
    fn holidays_from_an_ics_file() {
        let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\n\
DTSTART;VALUE=DATE:20261225\r\nDTEND;VALUE=DATE:20261227\r\nSUMMARY:Christmas\\,\r\n  and Boxing Day\r\n\
END:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270101T000000Z\r\nSUMMARY:New Year\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nDTSTART:nonsense\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let days = holidays_from_ics(ics, 100);
        assert_eq!(
            days,
            vec![
                (day("2026-12-25"), "Christmas, and Boxing Day".to_owned()),
                (day("2026-12-26"), "Christmas, and Boxing Day".to_owned()),
                (day("2027-01-01"), "New Year".to_owned()),
            ]
        );
        assert_eq!(holidays_from_ics(ics, 1).len(), 1);
    }

    #[test]
    fn twenty_thousand_tasks_reschedule_quickly() {
        let n = 20_000;
        let cal = Calendar::default()
            .with_holidays((0..200).map(|i| day("2026-01-01").add_days(i * 7).unwrap()));
        let deps = (0..n - 7).map(|i| link(i, i + 7, (i % 3) as i64));
        let g = Graph::new(n, deps);
        let dates: Vec<Dates> = (0..n)
            .map(|i| {
                let s = day("2026-01-05").add_days((i % 50) as i64).unwrap();
                Dates::new(Some(s), Some(s.add_days(2).unwrap()))
            })
            .collect();
        let m = vec![Mobility::Moves; n];
        let at = std::time::Instant::now();
        let moves = reschedule(
            &g,
            &dates,
            &[],
            &m,
            |_| &cal,
            Rescheduling {
                every_blocker: true,
                earlier: false,
            },
        )
        .unwrap();
        let took = at.elapsed();
        assert!(!moves.is_empty());
        assert!(took.as_millis() < 500, "{took:?}");
    }
}
