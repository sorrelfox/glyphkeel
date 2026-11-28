// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Calendar feeds over a real workspace: the iCalendar text checked
//! against the rules of RFC 5545, stable UIDs, all-day and multi-day
//! events, escaping, alarms in UTC, the query and the closed-task window,
//! the feed file rewritten a few seconds after a change, and encrypted
//! workspaces.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use gk_api::ops::common::Via;
use gk_api::{ErrorCode, Profile};
use gk_engine::{Confirmation, Context, Engine, EngineConfig, Role, SessionStart};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// 2026-11-23T11:00:00Z, a Monday.
const START: i64 = 1_795_431_600_000;
const SECOND: i64 = 1_000;
const DAY: i64 = 86_400_000;

struct Ws {
    engine: Engine,
    clock: Arc<AtomicI64>,
    layout: WorkspaceLayout,
}

fn open_in(dir: &TempDir, clock: Arc<AtomicI64>, zone: &str) -> Ws {
    let tick = Arc::clone(&clock);
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(move || tick.load(Ordering::SeqCst));
    config.time_zone = Some(zone.to_owned());
    let layout = WorkspaceLayout::new(dir.path().join("Personal"));
    Ws {
        engine: Engine::open(&layout, config).unwrap(),
        clock,
        layout,
    }
}

fn setup(dir: &TempDir) -> Ws {
    let ws = open_in(dir, Arc::new(AtomicI64::new(START)), "Europe/Berlin");
    ws.call("project.create", json!({ "name": "Garden", "key": "TM" }));
    ws
}

fn app() -> Context {
    Context::user(Via::App).with_confirmation(Confirmation::Given)
}

impl Ws {
    fn call(&self, op: &str, input: Value) -> Value {
        self.engine
            .call(&app(), op, input)
            .unwrap_or_else(|err| panic!("{op}: {err:?}"))
    }

    fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    fn task(&self, title: &str, extra: Value) -> String {
        let key =
            self.call("task.create", json!({ "project": "TM", "title": title }))["task"]["key"]
                .as_str()
                .unwrap()
                .to_owned();
        if extra.as_object().is_some_and(|o| !o.is_empty()) {
            let mut input = extra;
            input["key"] = json!(key);
            self.call("task.update", input);
        }
        key
    }

    fn export(&self, input: Value) -> String {
        self.call("calendar.export", input)["ics"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

// ---------------------------------------------------------------------
// An offline check of RFC 5545

/// One content line, unfolded: its name, parameters and value.
#[derive(Debug, Clone)]
struct Line {
    name: String,
    params: BTreeMap<String, String>,
    value: String,
}

/// One component: its name, properties and the components inside it.
#[derive(Debug, Clone, Default)]
struct Component {
    name: String,
    props: Vec<Line>,
    children: Vec<Component>,
}

impl Component {
    fn get(&self, name: &str) -> Option<&Line> {
        self.props.iter().find(|p| p.name == name)
    }

    fn count(&self, name: &str) -> usize {
        self.props.iter().filter(|p| p.name == name).count()
    }
}

fn is_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
}

/// Checks `text` against the rules of RFC 5545 this test can check
/// offline, and parses it.
fn parse(text: &str) -> Component {
    // 3.1: lines end in CRLF; no bare CR or LF; at most 75 octets each.
    assert!(text.ends_with("\r\n"), "the text ends with CRLF");
    let physical: Vec<&str> = text[..text.len() - 2].split("\r\n").collect();
    for line in &physical {
        assert!(
            !line.contains('\r') && !line.contains('\n'),
            "bare CR or LF in {line:?}"
        );
        assert!(line.len() <= 75, "{} octets: {line:?}", line.len());
        // 3.3.11: no control characters other than HTAB in values.
        assert!(
            !line.chars().any(|c| c.is_control() && c != '\t'),
            "control character in {line:?}"
        );
    }
    // Unfolding: a line that starts with a space or tab continues the one
    // before.
    let mut logical: Vec<String> = Vec::new();
    for line in physical {
        if let Some(rest) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            logical
                .last_mut()
                .expect("a continuation needs a line")
                .push_str(rest);
        } else {
            logical.push(line.to_owned());
        }
    }
    let lines: Vec<Line> = logical
        .iter()
        .map(|l| {
            // 3.1: name *(";" param) ":" value; a colon inside a quoted
            // parameter value doesn't end the name.
            let mut quoted = false;
            let colon = l
                .char_indices()
                .find(|(_, c)| {
                    if *c == '"' {
                        quoted = !quoted;
                    }
                    *c == ':' && !quoted
                })
                .map(|(i, _)| i)
                .unwrap_or_else(|| panic!("no colon in {l:?}"));
            let (head, value) = (&l[..colon], &l[colon + 1..]);
            let mut parts = head.split(';');
            let name = parts.next().unwrap().to_owned();
            assert!(is_name(&name), "bad property name {name:?}");
            let params = parts
                .map(|p| {
                    let (k, v) = p
                        .split_once('=')
                        .unwrap_or_else(|| panic!("bad parameter {p:?}"));
                    assert!(is_name(k), "bad parameter name {k:?}");
                    (k.to_owned(), v.to_owned())
                })
                .collect();
            Line {
                name,
                params,
                value: value.to_owned(),
            }
        })
        .collect();
    // 3.4, 3.6: BEGIN and END nest and match.
    let mut stack: Vec<Component> = Vec::new();
    let mut done = None;
    for line in lines {
        match line.name.as_str() {
            "BEGIN" => stack.push(Component {
                name: line.value.clone(),
                ..Component::default()
            }),
            "END" => {
                let c = stack.pop().expect("END without BEGIN");
                assert_eq!(c.name, line.value, "END:{} closes {}", line.value, c.name);
                match stack.last_mut() {
                    Some(parent) => parent.children.push(c),
                    None => done = Some(c),
                }
            }
            _ => stack
                .last_mut()
                .expect("a property outside any component")
                .props
                .push(line),
        }
    }
    assert!(stack.is_empty(), "unclosed components");
    let cal = done.expect("a VCALENDAR");
    assert_eq!(cal.name, "VCALENDAR");
    // 3.6: VERSION and PRODID exactly once, VERSION 2.0.
    assert_eq!(cal.count("PRODID"), 1);
    assert_eq!(cal.count("VERSION"), 1);
    assert_eq!(cal.get("VERSION").unwrap().value, "2.0");
    assert_eq!(cal.get("CALSCALE").unwrap().value, "GREGORIAN");
    for event in &cal.children {
        assert_eq!(event.name, "VEVENT");
        check_event(event);
    }
    cal
}

fn is_date(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_utc_time(s: &str) -> bool {
    let b = s.as_bytes();
    s.len() == 16
        && is_date(&s[..8])
        && b[8] == b'T'
        && s[9..15].bytes().all(|b| b.is_ascii_digit())
        && b[15] == b'Z'
}

/// 3.6.1: UID and DTSTAMP once each; DTSTART once; DTEND after DTSTART
/// and of the same value type; TEXT values escaped.
fn check_event(e: &Component) {
    for once in ["UID", "DTSTAMP", "DTSTART", "SUMMARY"] {
        assert_eq!(e.count(once), 1, "{once} in {e:?}");
    }
    assert!(is_utc_time(&e.get("DTSTAMP").unwrap().value));
    let start = e.get("DTSTART").unwrap();
    let end = e.get("DTEND").expect("all-day events have an end");
    assert_eq!(start.params.get("VALUE").map(String::as_str), Some("DATE"));
    assert_eq!(end.params.get("VALUE").map(String::as_str), Some("DATE"));
    assert!(is_date(&start.value) && is_date(&end.value));
    assert!(
        end.value > start.value,
        "DTEND {} after DTSTART {}",
        end.value,
        start.value
    );
    for text in ["SUMMARY", "DESCRIPTION"] {
        if let Some(l) = e.get(text) {
            check_text(&l.value);
        }
    }
    for alarm in &e.children {
        assert_eq!(alarm.name, "VALARM");
        assert_eq!(alarm.get("ACTION").unwrap().value, "DISPLAY");
        assert!(
            alarm.get("DESCRIPTION").is_some(),
            "DISPLAY alarms describe"
        );
        let trigger = alarm.get("TRIGGER").unwrap();
        assert_eq!(
            trigger.params.get("VALUE").map(String::as_str),
            Some("DATE-TIME")
        );
        assert!(is_utc_time(&trigger.value), "{}", trigger.value);
    }
}

/// 3.3.11: `;` and `,` are escaped, and a backslash only escapes
/// `\`, `;`, `,`, `n` or `N`.
fn check_text(v: &str) {
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => assert!(
                matches!(chars.next(), Some('\\' | ';' | ',' | 'n' | 'N')),
                "bad escape in {v:?}"
            ),
            ';' | ',' => panic!("unescaped {c:?} in {v:?}"),
            _ => {}
        }
    }
}

fn unescape(v: &str) -> String {
    let mut out = String::new();
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn events(cal: &Component) -> BTreeMap<String, Component> {
    cal.children
        .iter()
        .map(|e| (unescape(&e.get("SUMMARY").unwrap().value), e.clone()))
        .collect()
}

// ---------------------------------------------------------------------

#[test]
fn the_text_follows_rfc_5545_with_all_day_and_multi_day_events() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let tricky = "Prune, water; then \\ rest and a very long title that goes past the seventy-five octets of one line — ünïcödé";
    let one = ws.task("Mow", json!({ "due_date": "2026-11-27" }));
    let span = ws.task(
        "Build the shed",
        json!({ "start_date": "2026-11-24", "due_date": "2026-11-28" }),
    );
    let odd = ws.task(
        tricky,
        json!({ "due_date": "2026-12-01", "priority": "high" }),
    );
    let _undated = ws.task("Someday", json!({}));

    let plain = ws.export(json!({}));
    let cal = parse(&plain);
    assert_eq!(cal.children.len(), 3, "the task without a date is left out");
    let by = events(&cal);
    let mow = &by[&format!("{one} Mow")];
    assert_eq!(mow.get("DTSTART").unwrap().value, "20261127");
    assert_eq!(mow.get("DTEND").unwrap().value, "20261128");
    // Without spans, a task with both dates is an event on its due date.
    let shed = &by[&format!("{span} Build the shed")];
    assert_eq!(shed.get("DTSTART").unwrap().value, "20261128");
    // Escaping survives the round trip.
    let tricky_event = &by[&format!("{odd} {tricky}")];
    assert!(unescape(&tricky_event.get("DESCRIPTION").unwrap().value).contains("Priority: high"));
    assert_eq!(
        tricky_event.get("URL").unwrap().value,
        format!("glyphkeel://open/{odd}")
    );

    // With spans: one event over the whole span, the end exclusive.
    let cal = parse(&ws.export(json!({ "spans": true })));
    let shed = &events(&cal)[&format!("{span} Build the shed")];
    assert_eq!(shed.get("DTSTART").unwrap().value, "20261124");
    assert_eq!(shed.get("DTEND").unwrap().value, "20261129");

    // A month boundary and a year boundary for the exclusive end.
    let new_year = ws.task("Fireworks", json!({ "due_date": "2026-12-31" }));
    let cal = parse(&ws.export(json!({})));
    let fireworks = &events(&cal)[&format!("{new_year} Fireworks")];
    assert_eq!(fireworks.get("DTEND").unwrap().value, "20270101");
}

#[test]
fn uids_stay_the_same_across_regenerations_and_changes() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let key = ws.task("Mow", json!({ "due_date": "2026-11-27" }));
    let first = ws.export(json!({}));
    ws.advance(DAY);
    // Nothing changed: the same text, byte for byte.
    assert_eq!(ws.export(json!({})), first);
    let uid = |text: &str| -> (String, String) {
        let cal = parse(text);
        let e = &cal.children[0];
        (
            e.get("UID").unwrap().value.clone(),
            e.get("SEQUENCE").unwrap().value.clone(),
        )
    };
    let (uid1, seq1) = uid(&first);
    ws.call(
        "task.update",
        json!({ "key": key, "title": "Mow the lawn", "due_date": "2026-11-29" }),
    );
    let (uid2, seq2) = uid(&ws.export(json!({})));
    assert_eq!(uid1, uid2);
    assert!(seq2.parse::<i64>().unwrap() > seq1.parse::<i64>().unwrap());
}

#[test]
fn hidden_titles_versions_sprints_milestones_and_alarms() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let key = ws.task("Secret plan", json!({ "due_date": "2026-11-30" }));
    // 2 days before the due date at 09:00 Berlin (UTC+1): 08:00 UTC.
    ws.call(
        "reminder.set",
        json!({ "key": key, "days_before_due": 2, "time": "09:00" }),
    );
    ws.call(
        "version.create",
        json!({ "project": "TM", "name": "Spring", "due_date": "2027-03-01" }),
    );
    ws.call(
        "sprint.create",
        json!({ "project": "TM", "name": "One", "start_date": "2026-11-23", "end_date": "2026-12-04" }),
    );

    let hidden = ws.export(json!({ "hide_titles": true, "versions": true, "sprints": true }));
    assert!(
        !hidden.contains("Secret") && !hidden.contains("Spring"),
        "{hidden}"
    );
    let cal = parse(&hidden);
    let by = events(&cal);
    assert!(by.contains_key(&format!("Task {key} due")), "{by:?}");
    assert!(by.contains_key("Version due in TM"));
    assert!(by.contains_key("Sprint in TM"));
    assert!(by[&format!("Task {key} due")].get("DESCRIPTION").is_none());

    let shown = ws.export(json!({ "versions": true, "sprints": true, "alarms": true }));
    let cal = parse(&shown);
    let by = events(&cal);
    let sprint = &by["Sprint One (TM)"];
    assert_eq!(sprint.get("DTSTART").unwrap().value, "20261123");
    assert_eq!(sprint.get("DTEND").unwrap().value, "20261205");
    assert_eq!(
        by["Version Spring (TM)"].get("DTSTART").unwrap().value,
        "20270301"
    );
    let task = &by[&format!("{key} Secret plan")];
    let alarm = &task.children[0];
    assert_eq!(alarm.get("TRIGGER").unwrap().value, "20261128T080000Z");

    // A milestone the query doesn't find is added with its option.
    let types = ws.call("project.get", json!({ "project": "TM" }));
    let milestone_type = types["types"]
        .as_array()
        .or_else(|| types["project"]["types"].as_array())
        .cloned()
        .map(Value::Array)
        .unwrap_or_default()
        .as_array()
        .and_then(|t| t.iter().find(|t| t["glyph"] == "milestone").cloned())
        .map(|t| t["name"].as_str().unwrap().to_owned());
    assert!(milestone_type.is_some(), "{types}");
    if let Some(kind) = milestone_type {
        let m = ws.task("Opening", json!({ "due_date": "2026-12-10", "type": kind }));
        let only_mow = ws.export(json!({ "query": "title:nothing-matches", "milestones": true }));
        let by = events(&parse(&only_mow));
        assert!(by.keys().any(|k| k.contains(&m)), "{by:?}");
    }
}

#[test]
fn the_query_picks_the_tasks_and_closed_ones_drop_off() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let open = ws.task(
        "Open one",
        json!({ "due_date": "2026-11-27", "priority": "urgent" }),
    );
    let low = ws.task(
        "Low one",
        json!({ "due_date": "2026-11-27", "priority": "low" }),
    );
    let done = ws.task("Done one", json!({ "due_date": "2026-11-26" }));
    ws.call("task.move", json!({ "key": done, "status": "Done" }));

    let titles =
        |input: Value| -> Vec<String> { events(&parse(&ws.export(input))).into_keys().collect() };
    let urgent = titles(json!({ "query": "has:due priority:urgent" }));
    assert_eq!(urgent, [format!("{open} Open one")]);
    // The default query is open tasks with a due date.
    let default = titles(json!({}));
    assert_eq!(default.len(), 2, "{default:?}");
    assert!(!default.iter().any(|t| t.contains(&done)));
    let _ = low;

    // A query that finds closed tasks keeps them for N days.
    let window = json!({ "query": "has:due", "closed_days": 3 });
    assert!(titles(window.clone()).iter().any(|t| t.contains(&done)));
    ws.advance(4 * DAY);
    assert!(!titles(window).iter().any(|t| t.contains(&done)));
    assert!(
        !titles(json!({ "query": "has:due" }))
            .iter()
            .any(|t| t.contains(&done))
    );

    // A query with a mistake is refused, saying what is wrong.
    let err = ws
        .engine
        .call(&app(), "calendar.export", json!({ "query": "status:" }))
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid, "{err:?}");
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn a_feed_file_is_rewritten_seconds_after_a_change() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let key = ws.task("Mow", json!({ "due_date": "2026-11-27" }));
    let saved = ws.call(
        "calendar.feed.save",
        json!({ "name": "Garden dates", "query": "is:open has:due" }),
    );
    let feed = &saved["feed"];
    let file = feed["file"].as_str().unwrap().to_owned();
    assert!(file.ends_with("exports/garden-dates.ics"), "{file}");
    // Saving writes the file at once.
    assert!(
        read(&file).contains("DTSTART;VALUE=DATE:20261127"),
        "{}",
        read(&file)
    );
    let listed = ws.call("calendar.feed.list", json!({}));
    assert_eq!(listed["items"][0]["name"], "Garden dates");
    assert!(listed["items"][0]["written_at"].is_string(), "{listed}");
    assert_eq!(listed["encrypted"], false);

    // A new due date: the next turns of the background jobs, two seconds
    // apart, write it.
    ws.call(
        "task.update",
        json!({ "key": key, "due_date": "2026-11-30" }),
    );
    ws.engine.jobs_tick().unwrap();
    assert!(
        read(&file).contains("20261127"),
        "not yet: the change settles first"
    );
    ws.advance(3 * SECOND);
    ws.engine.jobs_tick().unwrap();
    let text = read(&file);
    assert!(text.contains("DTSTART;VALUE=DATE:20261130"), "{text}");
    parse(&text);

    // Nothing changed: the file is not written again.
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    ws.advance(10 * SECOND);
    ws.engine.jobs_tick().unwrap();
    ws.advance(10 * SECOND);
    ws.engine.jobs_tick().unwrap();
    assert_eq!(
        std::fs::metadata(&file).unwrap().modified().unwrap(),
        before
    );

    // A disabled feed is left alone; deleting the feed removes its file,
    // never a file that isn't one of ours.
    let id = feed["id"].as_str().unwrap();
    let deleted = ws.call("calendar.feed.delete", json!({ "id": id }));
    assert_eq!(deleted["file_removed"], true);
    assert!(!std::path::Path::new(&file).exists());

    let folder = dir.path().join("Calendars");
    std::fs::create_dir_all(&folder).unwrap();
    let saved = ws.call(
        "calendar.feed.save",
        json!({ "name": "Mine", "query": "has:due", "folder": folder.to_string_lossy() }),
    );
    let path = saved["feed"]["file"].as_str().unwrap().to_owned();
    assert_eq!(path, folder.join("mine.ics").to_string_lossy());
    std::fs::write(&path, "not a calendar of ours").unwrap();
    let deleted = ws.call("calendar.feed.delete", json!({ "id": saved["feed"]["id"] }));
    assert_eq!(deleted["file_removed"], false);
    assert_eq!(read(&path), "not a calendar of ours");

    // A folder that doesn't exist, or inside the workspace, is refused.
    for bad in [
        dir.path().join("missing").to_string_lossy().into_owned(),
        ws.layout
            .root()
            .join("files")
            .to_string_lossy()
            .into_owned(),
        "relative/folder".to_owned(),
    ] {
        std::fs::create_dir_all(ws.layout.root().join("files")).unwrap();
        let err = ws
            .engine
            .call(
                &app(),
                "calendar.feed.save",
                json!({ "name": "Bad", "query": "has:due", "folder": bad }),
            )
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::Invalid, "{bad}: {err:?}");
    }
}

#[test]
fn feeds_are_the_persons_own_and_set_up_in_the_app_only() {
    let dir = TempDir::new().unwrap();
    let ws = setup(&dir);
    let session = ws
        .engine
        .start_session(&SessionStart {
            name: "Helper".into(),
            client_id: None,
            client_version: None,
            profile: Profile::Full,
        })
        .unwrap();
    let agent = Context::agent("Helper", session, Profile::Full);
    for (op, input) in [
        (
            "calendar.feed.save",
            json!({ "name": "A", "query": "has:due" }),
        ),
        ("calendar.feed.list", json!({})),
        ("calendar.export", json!({})),
    ] {
        let err = ws.engine.call(&agent, op, input).unwrap_err();
        assert_eq!(err.code, ErrorCode::Forbidden, "{op}");
    }
    // The command line exports, but doesn't set up feeds.
    let cli = Context::user(Via::Cli);
    assert!(ws.engine.call(&cli, "calendar.export", json!({})).is_ok());
    let err = ws
        .engine
        .call(
            &cli,
            "calendar.feed.save",
            json!({ "name": "A", "query": "has:due" }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Forbidden);
}

#[test]
fn an_encrypted_workspace_asks_before_a_feed_with_titles() {
    if !gk_store::encryption_available() {
        return;
    }
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(START));
    let ws = open_in(&dir, Arc::clone(&clock), "UTC");
    ws.call("project.create", json!({ "name": "Garden", "key": "TM" }));
    ws.task("Hidden title", json!({ "due_date": "2026-11-27" }));
    let plain = ws.call(
        "calendar.feed.save",
        json!({ "name": "Before", "query": "has:due" }),
    );
    let before_file = plain["feed"]["file"].as_str().unwrap().to_owned();
    assert!(read(&before_file).contains("Hidden title"));
    let layout = ws.layout.clone();
    ws.engine.close();

    let pass = gk_store::Passphrase::new("calendar feed passphrase").unwrap();
    gk_engine::encryption::change(
        &layout,
        None,
        &gk_engine::encryption::Change::Encrypt(pass.clone()),
        START + 1_000,
        "test",
    )
    .unwrap();
    gk_store::remember_passphrase(&pass);
    let ws = open_in(&dir, clock, "UTC");
    let listed = ws.call("calendar.feed.list", json!({}));
    assert_eq!(listed["encrypted"], true);
    assert_eq!(listed["items"][0]["held_back"], true, "{listed}");
    // The feed with titles is held back, and its old plain file goes.
    ws.advance(DAY);
    ws.engine.jobs_tick().unwrap();
    ws.advance(3 * SECOND);
    ws.engine.jobs_tick().unwrap();
    assert!(!std::path::Path::new(&before_file).exists());

    // A new feed with titles needs the person's consent; one with hidden
    // titles doesn't.
    let err = ws
        .engine
        .call(
            &app(),
            "calendar.feed.save",
            json!({ "name": "Titles", "query": "has:due" }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
    assert_eq!(
        err.details["message_id"], "calendar-feed-plaintext",
        "{err:?}"
    );
    let hidden = ws.call(
        "calendar.feed.save",
        json!({ "name": "Hidden", "query": "has:due", "options": { "hide_titles": true } }),
    );
    let text = read(hidden["feed"]["file"].as_str().unwrap());
    assert!(
        text.contains("Task TM-1 due") && !text.contains("Hidden title"),
        "{text}"
    );
    let allowed = ws.call(
        "calendar.feed.save",
        json!({ "name": "Titles", "query": "has:due", "allow_plaintext": true }),
    );
    assert_eq!(allowed["feed"]["plaintext_allowed"], true);
    assert!(read(allowed["feed"]["file"].as_str().unwrap()).contains("Hidden title"));
    ws.engine.close();
    gk_store::forget_passphrases();
}
