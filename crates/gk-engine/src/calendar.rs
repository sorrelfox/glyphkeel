// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Calendar feeds: tasks' dates as iCalendar text (RFC 5545), and the
//! files of the feeds kept up to date.
//!
//! Every date is an all-day event (`VALUE=DATE`, the end exclusive), so no
//! time zone is involved; a reminder becomes an alarm at its moment in UTC.
//! Each event's `UID` comes from the item's ID and never changes, so a
//! calendar program updates an event instead of adding it again;
//! `DTSTAMP` and `LAST-MODIFIED` are the item's last change, so the text of
//! a feed changes only when its items do. Lines end in CRLF and are folded
//! at 75 octets.
//!
//! The program running the background jobs writes each enabled feed's file
//! a few seconds after anything changed (any new history row, or a change
//! to the feeds), and on each new day, so closed tasks drop off. A file is
//! written under a temporary name and renamed, and only when its text
//! changed. The feed of an encrypted workspace is plain text: one with
//! titles is written only when the person allowed it, else it is held
//! back.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use gk_api::OpError;
use gk_api::ops::calendar::{CalendarFeed, CalendarOptions};
use gk_core::{Day, Id};
use gk_store::rusqlite::{OptionalExtension, Transaction, params};

use crate::engine::Engine;
use crate::failure::Failure;
use crate::ops::lookup::{b, id_at};
use crate::time::{Zone, rfc3339};

/// The `PRODID` of every calendar Glyphkeel writes; a file that starts with
/// it is one of ours.
pub(crate) const PRODID: &str = "-//Glyphkeel//Calendar feed//EN";
const DAY_MS: i64 = 86_400_000;
/// How long the feeds wait after a change before they are written, so a
/// burst of changes writes once.
const DEBOUNCE_MS: i64 = 2_000;
/// The most events one calendar holds.
const MAX_EVENTS: usize = 5_000;

/// What one calendar holds.
#[derive(Debug, Clone)]
pub(crate) struct Spec {
    /// The calendar's name.
    pub(crate) name: String,
    /// The query that picks the tasks.
    pub(crate) query: String,
    /// What else it holds, and how.
    pub(crate) options: CalendarOptions,
}

/// One event.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Event {
    uid: String,
    start: Day,
    /// The last day, inclusive.
    end: Day,
    summary: String,
    description: Vec<String>,
    url: Option<String>,
    categories: Vec<String>,
    changed_at: i64,
    sequence: i64,
    alarm: Option<i64>,
}

/// Escapes a TEXT value (RFC 5545, 3.3.11).
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            // Other control characters are not allowed in a TEXT value.
            c if c.is_control() && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

/// Folds one content line at 75 octets without splitting a character, and
/// ends it (and each piece) with CRLF (RFC 5545, 3.1).
pub(crate) fn fold(line: &str, out: &mut String) {
    let mut width = 0;
    for c in line.chars() {
        let n = c.len_utf8();
        // The first line holds 75 octets; the others 74 after their space.
        if width + n > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += n;
    }
    out.push_str("\r\n");
}

fn date(day: Day) -> String {
    format!("{:04}{:02}{:02}", day.year(), day.month(), day.day())
}

/// A UTC DATE-TIME: `20261123T090000Z`.
fn utc(ms: i64) -> String {
    let t = rfc3339(ms);
    // 2026-11-23T09:00:00.000Z
    format!(
        "{}{}{}T{}{}{}Z",
        &t[0..4],
        &t[5..7],
        &t[8..10],
        &t[11..13],
        &t[14..16],
        &t[17..19]
    )
}

fn text(id: &str, args: &[(&str, String)]) -> String {
    crate::messages::ENGINE.text(id, args)
}

/// The calendar as text, and how many events it holds.
fn render(name: &str, mut events: Vec<Event>) -> (String, u32) {
    events.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.uid.cmp(&b.uid)));
    events.truncate(MAX_EVENTS);
    let mut out = String::new();
    for line in [
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        format!("PRODID:{PRODID}"),
        "CALSCALE:GREGORIAN".to_owned(),
        "METHOD:PUBLISH".to_owned(),
        format!("NAME:{}", escape(name)),
        format!("X-WR-CALNAME:{}", escape(name)),
    ] {
        fold(&line, &mut out);
    }
    for e in &events {
        let end = e.end.add_days(1).unwrap_or(e.end);
        let mut lines = vec![
            "BEGIN:VEVENT".to_owned(),
            format!("UID:{}", e.uid),
            format!("DTSTAMP:{}", utc(e.changed_at)),
            format!("LAST-MODIFIED:{}", utc(e.changed_at)),
            format!("SEQUENCE:{}", e.sequence.max(0)),
            format!("DTSTART;VALUE=DATE:{}", date(e.start)),
            format!("DTEND;VALUE=DATE:{}", date(end)),
            format!("SUMMARY:{}", escape(&e.summary)),
            "TRANSP:TRANSPARENT".to_owned(),
        ];
        if !e.description.is_empty() {
            lines.push(format!("DESCRIPTION:{}", escape(&e.description.join("\n"))));
        }
        if !e.categories.is_empty() {
            let list: Vec<String> = e.categories.iter().map(|c| escape(c)).collect();
            lines.push(format!("CATEGORIES:{}", list.join(",")));
        }
        if let Some(url) = &e.url {
            lines.push(format!("URL:{url}"));
        }
        if let Some(at) = e.alarm {
            lines.extend([
                "BEGIN:VALARM".to_owned(),
                "ACTION:DISPLAY".to_owned(),
                format!("DESCRIPTION:{}", escape(&e.summary)),
                format!("TRIGGER;VALUE=DATE-TIME:{}", utc(at)),
                "END:VALARM".to_owned(),
            ]);
        }
        lines.push("END:VEVENT".to_owned());
        for line in lines {
            fold(&line, &mut out);
        }
    }
    fold("END:VCALENDAR", &mut out);
    (out, u32::try_from(events.len()).unwrap_or(u32::MAX))
}

/// The link that opens a task in the app.
fn task_link(key: &str) -> String {
    format!("glyphkeel://open/{key}")
}

fn day_of(text: Option<String>) -> Option<Day> {
    text.and_then(|t| t.parse().ok())
}

/// The calendar `spec` describes, at `now`, and how many events it holds.
pub(crate) fn build(
    tx: &Transaction<'_>,
    zone: &Zone,
    now: i64,
    spec: &Spec,
) -> Result<(String, u32), Failure> {
    let opts = &spec.options;
    let (_, checked) = crate::ops::query::compile(tx, zone, now, &spec.query, "query")?;
    let compiled = gk_query::Compiled::new(
        &checked,
        &gk_query::SqlEnv {
            now,
            scope: None,
            default_sort: Vec::new(),
        },
    );
    let compiled = crate::ops::query::with_schedule(tx, &checked, compiled)?;
    let mut ids = crate::ops::query::matching_ids(tx, &compiled)?;
    let mut seen: HashSet<Id> = ids.iter().copied().collect();
    if opts.milestones {
        let mut stmt = tx.prepare_cached(
            "SELECT t.id FROM tasks t
               JOIN task_types tt ON tt.id = t.type_id
               JOIN projects p ON p.id = t.project_id
              WHERE tt.glyph = 'milestone' AND t.deleted_at IS NULL AND t.closed_at IS NULL
                AND p.deleted_at IS NULL AND p.state = 'active'
                AND (t.due_date IS NOT NULL OR t.start_date IS NOT NULL)",
        )?;
        let more = stmt
            .query_map([], |r| id_at(r, 0))?
            .collect::<Result<Vec<_>, _>>()?;
        for id in more {
            if seen.insert(id) && crate::ops::lookup::task_by_id(tx, id)?.is_some() {
                ids.push(id);
            }
        }
    }
    let mut events = Vec::new();
    for id in ids {
        if let Some(e) = task_event(tx, zone, now, id, opts)? {
            events.push(e);
        }
    }
    if opts.versions {
        events.extend(version_events(tx, opts.hide_titles)?);
    }
    if opts.sprints {
        events.extend(sprint_events(tx, opts.hide_titles)?);
    }
    Ok(render(&spec.name, events))
}

fn task_event(
    tx: &Transaction<'_>,
    zone: &Zone,
    now: i64,
    id: Id,
    opts: &CalendarOptions,
) -> Result<Option<Event>, Failure> {
    let row = tx
        .query_row(
            "SELECT p.key || '-' || t.number, t.title, t.start_date, t.due_date, t.closed_at,
                    s.name, t.priority, t.updated_at, t.version, tt.glyph, p.id
               FROM tasks t
               JOIN projects p ON p.id = t.project_id
               JOIN statuses s ON s.id = t.status_id
               JOIN task_types tt ON tt.id = t.type_id
              WHERE t.id = ?1 AND t.deleted_at IS NULL",
            [b(id)],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, String>(9)?,
                    id_at(r, 10)?,
                ))
            },
        )
        .optional()?;
    let Some((key, title, start, due, closed, status, priority, updated, version, glyph, project)) =
        row
    else {
        return Ok(None);
    };
    if !crate::scope::sees(project) && crate::scope::active() {
        return Ok(None);
    }
    if let Some(closed) = closed {
        let keep = i64::from(opts.closed_days) * DAY_MS;
        if opts.closed_days == 0 || now - closed > keep {
            return Ok(None);
        }
    }
    let (start, due) = (day_of(start), day_of(due));
    let (first, last) = match (start, due) {
        (Some(s), Some(d)) if opts.spans => (s, d),
        (_, Some(d)) => (d, d),
        (Some(s), None) => (s, s),
        (None, None) => return Ok(None),
    };
    let milestone = glyph == "milestone";
    let summary = if opts.hide_titles {
        text("calendar-event-hidden", &[("key", key.clone())])
    } else if milestone {
        text(
            "calendar-event-milestone",
            &[("key", key.clone()), ("title", title)],
        )
    } else {
        text(
            "calendar-event-task",
            &[("key", key.clone()), ("title", title)],
        )
    };
    let mut description = Vec::new();
    let mut categories = Vec::new();
    let mut url = None;
    if !opts.hide_titles {
        description.push(text("calendar-description-status", &[("status", status)]));
        let priority = crate::ops::fields::priority_name(priority);
        if priority != "none" {
            description.push(text(
                "calendar-description-priority",
                &[("priority", priority.to_owned())],
            ));
        }
        for label in crate::ops::task::task_labels(tx, id)? {
            description.push(text(
                "calendar-description-label",
                &[("label", label.name.clone())],
            ));
            categories.push(label.name);
        }
        let link = task_link(&key);
        description.push(text("calendar-description-open", &[("link", link.clone())]));
        url = Some(link);
    }
    let alarm = if opts.alarms {
        crate::ops::reminder::of_task(tx, id, zone)?
            .and_then(|r| r.at)
            .and_then(|at| zone.parse_moment(&at))
    } else {
        None
    };
    Ok(Some(Event {
        uid: format!("task-{id}@glyphkeel"),
        start: first,
        end: last,
        summary,
        description,
        url,
        categories,
        changed_at: updated,
        sequence: version,
        alarm,
    }))
}

fn version_events(tx: &Transaction<'_>, hide: bool) -> Result<Vec<Event>, Failure> {
    let mut stmt = tx.prepare_cached(
        "SELECT v.id, p.key, v.name, v.due_date, v.updated_at, p.id
           FROM versions v JOIN projects p ON p.id = v.project_id
          WHERE p.deleted_at IS NULL AND p.state = 'active' AND v.due_date IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                id_at(r, 0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, i64>(4)?,
                id_at(r, 5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for (id, project, name, due, updated, project_id) in rows {
        let Some(due) = day_of(due) else { continue };
        if crate::scope::active() && !crate::scope::sees(project_id) {
            continue;
        }
        let summary = if hide {
            text("calendar-event-version-hidden", &[("project", project)])
        } else {
            text(
                "calendar-event-version",
                &[("project", project), ("name", name)],
            )
        };
        out.push(Event {
            uid: format!("version-{id}@glyphkeel"),
            start: due,
            end: due,
            summary,
            description: Vec::new(),
            url: None,
            categories: Vec::new(),
            changed_at: updated,
            sequence: 0,
            alarm: None,
        });
    }
    Ok(out)
}

fn sprint_events(tx: &Transaction<'_>, hide: bool) -> Result<Vec<Event>, Failure> {
    let mut stmt = tx.prepare_cached(
        "SELECT s.id, p.key, s.name, s.start_date, s.end_date, s.updated_at, p.id
           FROM sprints s JOIN projects p ON p.id = s.project_id
          WHERE p.deleted_at IS NULL AND p.state = 'active'
            AND s.start_date IS NOT NULL AND s.end_date IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                id_at(r, 0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, i64>(5)?,
                id_at(r, 6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for (id, project, name, start, end, updated, project_id) in rows {
        let (Some(start), Some(end)) = (day_of(start), day_of(end)) else {
            continue;
        };
        if crate::scope::active() && !crate::scope::sees(project_id) {
            continue;
        }
        let summary = if hide {
            text("calendar-event-sprint-hidden", &[("project", project)])
        } else {
            text(
                "calendar-event-sprint",
                &[("project", project), ("name", name)],
            )
        };
        out.push(Event {
            uid: format!("sprint-{id}@glyphkeel"),
            start,
            end,
            summary,
            description: Vec::new(),
            url: None,
            categories: Vec::new(),
            changed_at: updated,
            sequence: 0,
            alarm: None,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// The feeds' files

/// One stored feed.
#[derive(Debug, Clone)]
pub(crate) struct StoredFeed {
    pub(crate) id: Id,
    pub(crate) name: String,
    pub(crate) query: String,
    pub(crate) options: CalendarOptions,
    pub(crate) folder: Option<String>,
    pub(crate) file_name: String,
    pub(crate) enabled: bool,
    pub(crate) plaintext_ok: bool,
}

impl StoredFeed {
    /// The full path of the feed's file.
    pub(crate) fn path(&self, layout: &gk_store::WorkspaceLayout) -> PathBuf {
        self.folder
            .as_ref()
            .map_or_else(|| layout.exports_dir(), PathBuf::from)
            .join(&self.file_name)
    }

    /// Whether the feed of an encrypted workspace is held back: it has
    /// titles and the person didn't allow them.
    pub(crate) fn held_back(&self, encrypted: bool) -> bool {
        encrypted && !self.options.hide_titles && !self.plaintext_ok
    }

    pub(crate) fn spec(&self) -> Spec {
        Spec {
            name: self.name.clone(),
            query: self.query.clone(),
            options: self.options.clone(),
        }
    }
}

pub(crate) const COLUMNS: &str =
    "id, name, query, options, folder, file_name, enabled, plaintext_ok";

pub(crate) fn feed_row(r: &gk_store::rusqlite::Row<'_>) -> gk_store::rusqlite::Result<StoredFeed> {
    let options: String = r.get(3)?;
    Ok(StoredFeed {
        id: id_at(r, 0)?,
        name: r.get(1)?,
        query: r.get(2)?,
        options: serde_json::from_str(&options).unwrap_or_default(),
        folder: r.get(4)?,
        file_name: r.get(5)?,
        enabled: r.get(6)?,
        plaintext_ok: r.get(7)?,
    })
}

/// Every stored feed, of every person.
fn all_feeds(tx: &Transaction<'_>) -> Result<Vec<StoredFeed>, Failure> {
    let mut stmt = tx.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM calendar_feeds ORDER BY created_at, id"
    ))?;
    let feeds = stmt
        .query_map([], feed_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(feeds)
}

/// Whether the file at `path` is one Glyphkeel wrote.
pub(crate) fn is_ours(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 256];
    let n = fs::File::open(path)
        .and_then(|mut f| f.read(&mut head))
        .unwrap_or(0);
    String::from_utf8_lossy(&head[..n]).contains(&format!("PRODID:{PRODID}"))
}

/// What the feeds were last written from, and how the last writes went.
#[derive(Debug, Default)]
pub(crate) struct FeedState {
    /// The state they were last written from.
    written: Option<Fingerprint>,
    /// A newer state seen, and when it was first seen.
    pending: Option<(Fingerprint, i64)>,
    /// Why a feed's file was not written last time.
    errors: HashMap<Id, String>,
}

impl FeedState {
    pub(crate) fn error(&self, feed: Id) -> Option<String> {
        self.errors.get(&feed).cloned()
    }
}

/// What a feed's text depends on, cheaply read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fingerprint {
    /// The newest history row.
    seq: i64,
    /// The feeds: how many, and their newest change.
    feeds: (i64, i64),
    /// Today, for closed tasks that drop off.
    day: Day,
    encrypted: bool,
}

/// Writes `text` to `path` under a temporary name and renames it, unless
/// the file already holds it. Returns whether it wrote.
fn write_file(path: &Path, text: &str) -> std::io::Result<bool> {
    if fs::read(path).is_ok_and(|now| now == text.as_bytes()) {
        return Ok(false);
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Two programs may write the same feed: each has its own temporary
    // name.
    let tmp = path.with_file_name(format!(".{name}.{}.part", std::process::id()));
    fs::write(&tmp, text.as_bytes())?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    Ok(true)
}

impl Engine {
    fn feed_fingerprint(&self) -> Result<Fingerprint, OpError> {
        let (seq, feeds) = self
            .store
            .read(|tx| {
                let seq: i64 =
                    tx.query_row("SELECT coalesce(max(seq), 0) FROM activity", [], |r| {
                        r.get(0)
                    })?;
                let feeds: (i64, i64) = tx.query_row(
                    "SELECT count(*), coalesce(max(updated_at), 0) FROM calendar_feeds",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                Ok::<_, Failure>((seq, feeds))
            })
            .map_err(OpError::from)?;
        Ok(Fingerprint {
            seq,
            feeds,
            day: self.env.zone.day_of(self.now_ms()),
            encrypted: self.is_encrypted(),
        })
    }

    /// Whether the workspace's database is encrypted.
    pub(crate) fn is_encrypted(&self) -> bool {
        gk_store::encryption_of(&self.store.layout().database())
            .is_ok_and(|e| e == gk_store::Encryption::Encrypted)
    }

    /// Writes the calendar feeds' files when something changed since they
    /// were last written and the change has settled for two seconds, or
    /// at once with `now`. Returns how many files were written.
    pub(crate) fn write_calendar_feeds(&self, now: bool) -> Result<u32, OpError> {
        let at = self.now_ms();
        let print = self.feed_fingerprint()?;
        {
            let mut state = self
                .feeds
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !now {
                if state.written.as_ref() == Some(&print) {
                    state.pending = None;
                    return Ok(0);
                }
                match &state.pending {
                    Some((seen, since)) if *seen == print => {
                        if at - since < DEBOUNCE_MS && at >= *since {
                            return Ok(0);
                        }
                    }
                    _ => {
                        state.pending = Some((print, at));
                        return Ok(0);
                    }
                }
            }
        }
        let layout = self.store.layout().clone();
        let zone = self.env.zone.clone();
        let encrypted = print.encrypted;
        let results = self
            .store
            .read(|tx| {
                let mut results = Vec::new();
                for feed in all_feeds(tx)? {
                    if !feed.enabled {
                        continue;
                    }
                    let path = feed.path(&layout);
                    if feed.held_back(encrypted) {
                        results.push((feed.id, path, Err(None)));
                        continue;
                    }
                    let built = build(tx, &zone, at, &feed.spec());
                    results.push((
                        feed.id,
                        path,
                        built
                            .map(|(text, _)| text)
                            .map_err(|e| Some(OpError::from(e).message)),
                    ));
                }
                Ok::<_, Failure>(results)
            })
            .map_err(OpError::from)?;
        let mut written = 0;
        let mut errors = HashMap::new();
        let exports = layout.exports_dir();
        for (id, path, text) in results {
            match text {
                Ok(text) => {
                    if path.parent() == Some(exports.as_path()) {
                        let _ = fs::create_dir_all(&exports);
                    }
                    match write_file(&path, &text) {
                        Ok(true) => written += 1,
                        Ok(false) => {}
                        Err(e) => {
                            errors.insert(id, e.to_string());
                        }
                    }
                }
                // Held back: a file written before the workspace was
                // encrypted goes, as it holds titles in plain text.
                Err(None) => {
                    if path.is_file() && is_ours(&path) {
                        let _ = fs::remove_file(&path);
                    }
                }
                Err(Some(message)) => {
                    errors.insert(id, message);
                }
            }
        }
        let mut state = self
            .feeds
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.written = Some(print);
        state.pending = None;
        state.errors = errors;
        Ok(written)
    }

    /// The feed's details as outputs show them.
    pub(crate) fn public_feed(&self, feed: &StoredFeed) -> CalendarFeed {
        let layout = self.store.layout();
        let path = feed.path(layout);
        let written_at = fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_millis()).ok())
            .map(rfc3339);
        let error = self
            .feeds
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .error(feed.id);
        CalendarFeed {
            id: feed.id.to_string(),
            name: feed.name.clone(),
            query: feed.query.clone(),
            options: feed.options.clone(),
            folder: feed.folder.clone(),
            file: path.to_string_lossy().into_owned(),
            enabled: feed.enabled,
            plaintext_allowed: feed.plaintext_ok,
            written_at,
            error,
            held_back: feed.enabled && feed.held_back(self.is_encrypted()),
        }
    }
}

/// Reads one stored feed of `actor`.
pub(crate) fn find(
    tx: &Transaction<'_>,
    actor: (&str, &str),
    id: Id,
) -> Result<Option<StoredFeed>, Failure> {
    Ok(tx
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM calendar_feeds
                  WHERE id = ?1 AND actor_kind = ?2 AND actor_name = ?3"
            ),
            params![b(id), actor.0, actor.1],
            feed_row,
        )
        .optional()?)
}

/// A file name for a feed called `name`: its letters and digits, joined by
/// hyphens, and `.ics`.
pub(crate) fn file_name_for(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let mut stem = out.trim_end_matches('-').to_owned();
    if stem.is_empty() {
        stem.push_str("calendar");
    }
    // Keep file names short.
    let mut cut = String::new();
    for c in stem.chars() {
        if cut.len() + c.len_utf8() > 60 {
            break;
        }
        cut.push(c);
    }
    let _ = write!(cut, ".ics");
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped() {
        assert_eq!(escape("a,b;c\\d\ne"), "a\\,b\\;c\\\\d\\ne");
        assert_eq!(escape("bell\u{7}\r"), "bell");
    }

    #[test]
    fn long_lines_fold_at_75_octets_between_characters() {
        let mut out = String::new();
        let line = format!("SUMMARY:{}", "é".repeat(80));
        fold(&line, &mut out);
        for piece in out.split("\r\n").filter(|p| !p.is_empty()) {
            assert!(piece.len() <= 75, "{} octets", piece.len());
        }
        let unfolded = out.trim_end_matches("\r\n").replace("\r\n ", "");
        assert_eq!(unfolded, line);
    }

    #[test]
    fn file_names_come_from_the_name() {
        assert_eq!(file_name_for("Work: due dates"), "work-due-dates.ics");
        assert_eq!(file_name_for("..."), "calendar.ics");
        assert_eq!(file_name_for("Сроки"), "сроки.ics");
        assert!(file_name_for(&"x".repeat(200)).len() <= 64);
    }

    #[test]
    fn utc_times_are_basic_format() {
        assert_eq!(utc(1_795_431_600_000), "20261123T110000Z");
    }
}
