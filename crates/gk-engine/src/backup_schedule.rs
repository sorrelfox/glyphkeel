// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! When an automatic backup is due.
//!
//! Without a time of day, a backup is due once a day (or a week) has passed
//! since the newest automatic one, as the first program to open the
//! workspace finds it. With a time, it is due at that local time (on the
//! chosen day for a weekly schedule): the scheduled moment that last passed
//! is the "slot", and a backup is due when the newest automatic one is
//! older than the slot. A slot that passed while no program had the
//! workspace open is caught up at the next start, as a missed run.

use gk_api::ops::backup::{BackupFrequency, BackupSchedule, BackupWeekday};
use gk_core::{Day, Weekday};

use crate::failure::Failure;
use crate::ops::settings::in_range;
use crate::time::{Zone, clock_minutes};

const DAY_MS: i64 = 86_400_000;
/// A run later than this after its slot counts as missed.
pub(crate) const MISSED_AFTER_MS: i64 = 15 * 60_000;

/// Whether a backup is due now, and when the next one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Due {
    /// A backup is due now.
    pub(crate) now: bool,
    /// It is due because its time passed while no program ran.
    pub(crate) missed: bool,
    /// When the next one is due (ms); `None` when the schedule is off. When
    /// one is due now, the moment it became due.
    pub(crate) next: Option<i64>,
}

/// Checks a schedule the person chose.
pub(crate) fn check(schedule: &BackupSchedule) -> Result<(), Failure> {
    if let Some(time) = &schedule.time
        && clock_minutes(time).is_none()
    {
        return Err(crate::messages::invalid(
            "schedule.time",
            "settings-not-a-time",
            &[("time", time.clone())],
        ));
    }
    in_range("schedule.keep_daily", schedule.keep_daily, 1, 366)?;
    let min_weekly = u32::from(schedule.frequency == BackupFrequency::Weekly);
    in_range(
        "schedule.keep_weekly",
        schedule.keep_weekly,
        min_weekly,
        260,
    )?;
    in_range("schedule.keep_monthly", schedule.keep_monthly, 0, 120)?;
    Ok(())
}

fn weekday(w: BackupWeekday) -> Weekday {
    match w {
        BackupWeekday::Monday => Weekday::Monday,
        BackupWeekday::Tuesday => Weekday::Tuesday,
        BackupWeekday::Wednesday => Weekday::Wednesday,
        BackupWeekday::Thursday => Weekday::Thursday,
        BackupWeekday::Friday => Weekday::Friday,
        BackupWeekday::Saturday => Weekday::Saturday,
        BackupWeekday::Sunday => Weekday::Sunday,
    }
}

/// The local day `n` days after `day`.
fn plus(day: Day, n: i64) -> Day {
    day.add_days(n).unwrap_or(day)
}

/// The scheduled moment at or before `now`, for a schedule with a time of
/// day.
fn slot(schedule: &BackupSchedule, minute: u32, zone: &Zone, now: i64) -> i64 {
    let today = zone.day_of(now);
    let mut day = match schedule.frequency {
        BackupFrequency::Weekly => {
            let mut d = today;
            while d.weekday() != weekday(schedule.weekday) {
                d = plus(d, -1);
            }
            d
        }
        _ => today,
    };
    let step = if schedule.frequency == BackupFrequency::Weekly {
        7
    } else {
        1
    };
    let mut at = zone.moment(day, minute);
    while at > now {
        day = plus(day, -step);
        at = zone.moment(day, minute);
    }
    at
}

/// The scheduled moment after `slot`.
fn next_slot(schedule: &BackupSchedule, minute: u32, zone: &Zone, slot: i64) -> i64 {
    let step = if schedule.frequency == BackupFrequency::Weekly {
        7
    } else {
        1
    };
    let mut day = plus(zone.day_of(slot), step);
    let mut at = zone.moment(day, minute);
    // A clock change can leave the next day's moment at or before this
    // one; move on until it is later.
    while at <= slot {
        day = plus(day, step);
        at = zone.moment(day, minute);
    }
    at
}

/// Whether an automatic backup is due at `now`, given when the newest one
/// was made.
pub(crate) fn due(schedule: &BackupSchedule, zone: &Zone, now: i64, newest: Option<i64>) -> Due {
    let period = match schedule.frequency {
        BackupFrequency::Off => {
            return Due {
                now: false,
                missed: false,
                next: None,
            };
        }
        BackupFrequency::Daily => DAY_MS,
        BackupFrequency::Weekly => 7 * DAY_MS,
    };
    let Some(minute) = schedule.time.as_deref().and_then(clock_minutes) else {
        return match newest {
            None => Due {
                now: true,
                missed: false,
                next: Some(now),
            },
            Some(t) => Due {
                now: now - t >= period,
                missed: false,
                next: Some(t + period),
            },
        };
    };
    let last = slot(schedule, minute, zone, now);
    if newest.is_none_or(|t| t < last) {
        return Due {
            now: true,
            missed: newest.is_some() && now - last > MISSED_AFTER_MS,
            next: Some(last),
        };
    }
    Due {
        now: false,
        missed: false,
        next: Some(next_slot(schedule, minute, zone, last)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-11-23T11:00:00Z, a Monday.
    const MONDAY_11: i64 = 1_795_431_600_000;
    const HOUR: i64 = 3_600_000;

    fn daily_at(time: &str) -> BackupSchedule {
        BackupSchedule {
            time: Some(time.to_owned()),
            ..BackupSchedule::default()
        }
    }

    #[test]
    fn without_a_time_a_day_must_pass() {
        let zone = Zone::new(Some("UTC"));
        let s = BackupSchedule::default();
        assert!(due(&s, &zone, MONDAY_11, None).now);
        let d = due(&s, &zone, MONDAY_11, Some(MONDAY_11 - 23 * HOUR));
        assert!(!d.now);
        assert_eq!(d.next, Some(MONDAY_11 + HOUR));
        assert!(due(&s, &zone, MONDAY_11, Some(MONDAY_11 - 24 * HOUR)).now);
    }

    #[test]
    fn a_daily_time_is_local() {
        // 13:30 in Berlin is 12:30 UTC in November.
        let zone = Zone::new(Some("Europe/Berlin"));
        let s = daily_at("13:30");
        let made_yesterday = MONDAY_11 - 20 * HOUR;
        let before = due(&s, &zone, MONDAY_11, Some(made_yesterday));
        assert!(!before.now);
        assert_eq!(before.next, Some(MONDAY_11 + HOUR + HOUR / 2));
        let at = due(&s, &zone, MONDAY_11 + 2 * HOUR, Some(made_yesterday));
        assert!(at.now && at.missed);
        let on_time = due(
            &s,
            &zone,
            MONDAY_11 + HOUR + HOUR / 2 + 5 * 60_000,
            Some(made_yesterday),
        );
        assert!(on_time.now && !on_time.missed);
        // Made at the slot: the next is tomorrow.
        let done = due(
            &s,
            &zone,
            MONDAY_11 + 2 * HOUR,
            Some(MONDAY_11 + HOUR + HOUR / 2),
        );
        assert!(!done.now);
        assert_eq!(done.next, Some(MONDAY_11 + 25 * HOUR + HOUR / 2));
    }

    #[test]
    fn a_slot_passed_while_closed_is_missed() {
        let zone = Zone::new(Some("UTC"));
        let s = daily_at("03:00");
        // Last made two days ago at 03:00; the app starts at 11:00.
        let d = due(&s, &zone, MONDAY_11, Some(MONDAY_11 - 56 * HOUR));
        assert!(d.now && d.missed);
        assert_eq!(d.next, Some(MONDAY_11 - 8 * HOUR));
        // On time (within a few minutes) is not missed.
        let on_time = due(
            &s,
            &zone,
            MONDAY_11 - 8 * HOUR + 60_000,
            Some(MONDAY_11 - 32 * HOUR),
        );
        assert!(on_time.now && !on_time.missed);
    }

    #[test]
    fn a_weekly_schedule_waits_for_its_day() {
        let zone = Zone::new(Some("UTC"));
        let s = BackupSchedule {
            frequency: BackupFrequency::Weekly,
            weekday: BackupWeekday::Wednesday,
            time: Some("09:00".to_owned()),
            ..BackupSchedule::default()
        };
        // Last Wednesday at 09:00 is 5 days and 2 hours before Monday 11:00.
        let last_wednesday = MONDAY_11 - (5 * 24 + 2) * HOUR;
        let d = due(&s, &zone, MONDAY_11, Some(last_wednesday));
        assert!(!d.now);
        assert_eq!(d.next, Some(last_wednesday + 7 * 24 * HOUR));
        assert!(due(&s, &zone, MONDAY_11, Some(last_wednesday - HOUR)).now);
    }

    #[test]
    fn across_a_clock_change_the_local_time_holds() {
        // Berlin leaves summer time on 2026-10-25: 03:00 local is 01:00 UTC
        // on the 24th and 02:00 UTC on the 25th.
        let zone = Zone::new(Some("Europe/Berlin"));
        let s = daily_at("03:00");
        let oct24 = 1_792_803_600_000; // 2026-10-24T01:00:00Z
        let d = due(&s, &zone, oct24 + HOUR, Some(oct24));
        assert_eq!(d.next, Some(oct24 + 25 * HOUR));
    }

    #[test]
    fn off_is_never_due_and_checks_hold() {
        let zone = Zone::new(None);
        let off = BackupSchedule {
            frequency: BackupFrequency::Off,
            ..BackupSchedule::default()
        };
        assert_eq!(
            due(&off, &zone, MONDAY_11, None),
            Due {
                now: false,
                missed: false,
                next: None
            }
        );
        assert!(check(&BackupSchedule::default()).is_ok());
        assert!(check(&daily_at("25:00")).is_err());
        let weekly_none = BackupSchedule {
            frequency: BackupFrequency::Weekly,
            keep_weekly: 0,
            ..BackupSchedule::default()
        };
        assert!(check(&weekly_none).is_err());
        let no_daily = BackupSchedule {
            keep_daily: 0,
            ..BackupSchedule::default()
        };
        assert!(check(&no_daily).is_err());
    }
}
