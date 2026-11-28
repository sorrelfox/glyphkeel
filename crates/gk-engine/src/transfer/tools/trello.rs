// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! A Trello board as its JSON export writes it (Menu, Print and export,
//! Export as JSON): the board, its lists, labels, members, cards,
//! checklists and actions.
//!
//! Lists in their order become statuses; cards become tasks with their
//! description, dates, labels and checklists (as Markdown checklists, one
//! heading per checklist). Comments are the `commentCard` actions, and the
//! `updateCard` actions that moved a card between lists are its past. A
//! card's creation time is the timestamp in the first eight hexadecimal
//! digits of its ID. Attachments become links: files would need the
//! network. Fields this program doesn't know are ignored.

use std::collections::HashMap;

use gk_api::ops::common::Category;
use serde::Deserialize;

use super::{
    Item, ReadOptions, Skip, Source, SourceComment, SourceLabel, SourceProject, SourceStatus,
    bad_json, clean_title, day_of, nearest_hue, rfc3339_ms,
};
use crate::messages;
use gk_api::OpError;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Board {
    name: String,
    lists: Vec<List>,
    labels: Vec<Label>,
    cards: Vec<Card>,
    checklists: Vec<Checklist>,
    actions: Vec<Action>,
    members: Vec<Member>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct List {
    id: String,
    name: String,
    closed: bool,
    pos: f64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Label {
    id: String,
    name: String,
    color: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Card {
    id: String,
    name: String,
    desc: String,
    closed: bool,
    id_list: String,
    id_labels: Vec<String>,
    id_members: Vec<String>,
    due: Option<String>,
    start: Option<String>,
    due_complete: bool,
    pos: f64,
    date_last_activity: Option<String>,
    attachments: Vec<Attachment>,
    short_url: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Attachment {
    name: String,
    url: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Checklist {
    name: String,
    id_card: String,
    pos: f64,
    check_items: Vec<CheckItem>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct CheckItem {
    name: String,
    state: String,
    pos: f64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Action {
    #[serde(rename = "type")]
    kind: String,
    date: String,
    data: ActionData,
    member_creator: Option<Member>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ActionData {
    text: String,
    card: Option<Ref>,
    list_after: Option<Ref>,
    list: Option<Ref>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Ref {
    id: String,
    name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Member {
    id: String,
    full_name: String,
    username: String,
}

/// The moment in a Trello ID: its first eight hexadecimal digits are
/// seconds since 1970.
fn id_time(id: &str) -> Option<i64> {
    let head = id.get(..8)?;
    i64::from_str_radix(head, 16).ok().map(|s| s * 1000)
}

/// A Markdown list item's text on one line, without what would start a
/// checkbox or a heading.
fn line_text(text: &str) -> String {
    clean_title(text)
}

/// Reads a board.
pub(crate) fn read(bytes: &[u8], o: &ReadOptions<'_>) -> Result<Source, OpError> {
    let board: Board = serde_json::from_slice(bytes).map_err(|e| bad_json(&e))?;
    if board.lists.is_empty() && board.cards.is_empty() {
        return Err(messages::invalid_at(
            "path",
            "import-trello-not-a-board",
            &[],
        ));
    }
    if board.cards.len() > o.max_items {
        return Err(messages::with(
            "import-too-many-items",
            &[("max", o.max_items.to_string())],
            |m| OpError::limit(m, o.max_items as u64),
        ));
    }
    let archived = o.input.archived;

    let mut lists: Vec<&List> = board.lists.iter().collect();
    lists.sort_by(|a, b| a.pos.total_cmp(&b.pos));
    let list_name: HashMap<&str, &List> = lists.iter().map(|l| (l.id.as_str(), *l)).collect();
    let mut statuses: Vec<SourceStatus> = Vec::new();
    for l in &lists {
        if l.closed && !archived {
            continue;
        }
        let name = clean_title(&l.name);
        if name.is_empty()
            || statuses
                .iter()
                .any(|s| gk_core::fold(&s.name) == gk_core::fold(&name))
        {
            continue;
        }
        let category = (["done", "complete", "completed", "finished"]
            .contains(&gk_core::fold(&name).as_str()))
        .then_some(Category::Done);
        statuses.push(SourceStatus {
            name,
            category,
            by_category: false,
        });
    }
    let labels: HashMap<&str, &Label> = board.labels.iter().map(|l| (l.id.as_str(), l)).collect();
    let label_name = |l: &Label| {
        let n = clean_title(&l.name);
        if n.is_empty() {
            // Trello allows labels with a colour only.
            l.color.clone().map(|c| clean_title(&c)).unwrap_or_default()
        } else {
            n
        }
    };
    let members: HashMap<&str, &Member> =
        board.members.iter().map(|m| (m.id.as_str(), m)).collect();

    let mut checklists: HashMap<&str, Vec<&Checklist>> = HashMap::new();
    for c in &board.checklists {
        checklists.entry(c.id_card.as_str()).or_default().push(c);
    }
    let mut comments: HashMap<&str, Vec<SourceComment>> = HashMap::new();
    let mut moves: HashMap<&str, Vec<(i64, String)>> = HashMap::new();
    for a in &board.actions {
        let Some(card) = a.data.card.as_ref() else {
            continue;
        };
        let at = rfc3339_ms(&a.date);
        match a.kind.as_str() {
            "commentCard" => {
                let author = a
                    .member_creator
                    .as_ref()
                    .map(|m| {
                        if m.full_name.trim().is_empty() {
                            m.username.clone()
                        } else {
                            m.full_name.clone()
                        }
                    })
                    .filter(|n| !n.trim().is_empty());
                comments
                    .entry(card.id.as_str())
                    .or_default()
                    .push(SourceComment {
                        author,
                        at,
                        body: a.data.text.clone(),
                    });
            }
            "updateCard" | "createCard" | "moveCardToBoard" => {
                let list = a.data.list_after.as_ref().or(a.data.list.as_ref());
                if let (Some(l), Some(at)) = (list, at) {
                    let name = list_name
                        .get(l.id.as_str())
                        .map_or_else(|| clean_title(&l.name), |x| clean_title(&x.name));
                    if !name.is_empty() {
                        moves.entry(card.id.as_str()).or_default().push((at, name));
                    }
                }
            }
            _ => {}
        }
    }

    let mut cards: Vec<&Card> = board.cards.iter().collect();
    cards.sort_by(|a, b| {
        let la = lists.iter().position(|l| l.id == a.id_list);
        let lb = lists.iter().position(|l| l.id == b.id_list);
        la.cmp(&lb).then(a.pos.total_cmp(&b.pos))
    });
    let mut items = Vec::with_capacity(cards.len());
    for c in cards {
        let list = list_name.get(c.id_list.as_str());
        let mut item = Item {
            source: c.short_url.clone().unwrap_or_else(|| c.id.clone()),
            title: c.name.clone(),
            status: list.map(|l| clean_title(&l.name)),
            created: id_time(&c.id),
            updated: c.date_last_activity.as_deref().and_then(rfc3339_ms),
            due: c.due.as_deref().and_then(day_of),
            start: c.start.as_deref().and_then(day_of),
            ..Item::default()
        };
        if c.closed || list.is_some_and(|l| l.closed) {
            if archived {
                item.closed = true;
                item.closed_at = item.updated;
            } else {
                item.skip = Some(Skip::Archived);
            }
        }
        if c.due_complete {
            item.closed = true;
            item.closed_at = item.updated;
        }
        if let (Some(s), Some(d)) = (item.start, item.due)
            && s > d
        {
            item.start = None;
        }
        item.labels = c
            .id_labels
            .iter()
            .filter_map(|id| labels.get(id.as_str()))
            .map(|l| label_name(l))
            .filter(|n| !n.is_empty())
            .collect();
        item.members = c
            .id_members
            .iter()
            .filter_map(|id| members.get(id.as_str()))
            .map(|m| {
                if m.full_name.trim().is_empty() {
                    m.username.clone()
                } else {
                    m.full_name.clone()
                }
            })
            .collect();

        // The description: the card's text, its checklists, its links.
        let mut parts: Vec<String> = Vec::new();
        let desc = c.desc.trim();
        if !desc.is_empty() {
            parts.push(desc.to_owned());
        }
        let mut done = 0u32;
        let mut total = 0u32;
        if let Some(mut lists) = checklists.remove(c.id.as_str()) {
            lists.sort_by(|a, b| a.pos.total_cmp(&b.pos));
            for cl in lists {
                let mut entries: Vec<&CheckItem> = cl.check_items.iter().collect();
                entries.sort_by(|a, b| a.pos.total_cmp(&b.pos));
                let mut block = format!("### {}\n", line_text(&cl.name));
                for e in entries {
                    let checked = e.state == "complete";
                    total += 1;
                    done += u32::from(checked);
                    block.push_str(&format!(
                        "\n- [{}] {}",
                        if checked { "x" } else { " " },
                        line_text(&e.name)
                    ));
                }
                parts.push(block);
            }
        }
        if total > 0 {
            item.checklist = Some([done, total]);
        }
        let links: Vec<String> = c
            .attachments
            .iter()
            .filter(|a| a.url.starts_with("https://") || a.url.starts_with("http://"))
            .map(|a| {
                let name = line_text(&a.name);
                let name = if name.is_empty() { a.url.clone() } else { name };
                format!(
                    "- [{}]({})",
                    name.replace(['[', ']'], ""),
                    a.url.replace([' ', ')'], "")
                )
            })
            .collect();
        if !links.is_empty() {
            let heading = messages::ENGINE.text("import-attachments-heading", &[]);
            parts.push(format!("### {heading}\n\n{}", links.join("\n")));
        }
        item.description = parts.join("\n\n");
        let mut cs = comments.remove(c.id.as_str()).unwrap_or_default();
        cs.sort_by_key(|c| c.at);
        item.comments = cs;
        let mut ms = moves.remove(c.id.as_str()).unwrap_or_default();
        ms.sort_by_key(|(at, _)| *at);
        item.moves = ms;
        if item.closed && item.closed_at.is_none() {
            item.closed_at = item.moves.last().map(|(at, _)| *at);
        }
        items.push(item);
    }

    let label_list: Vec<SourceLabel> = board
        .labels
        .iter()
        .map(|l| SourceLabel {
            name: label_name(l),
            hue: l.color.as_deref().and_then(nearest_hue),
        })
        .filter(|l| !l.name.is_empty())
        .collect();
    let name = clean_title(&board.name);
    Ok(Source {
        projects: vec![SourceProject {
            name,
            statuses,
            labels: label_list,
            versions: Vec::new(),
            items,
        }],
        problems: Vec::new(),
        files: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::id_time;

    #[test]
    fn card_ids_hold_their_creation_time() {
        assert_eq!(id_time("5f8d0d55b54764421b7156c3"), Some(1_603_079_509_000));
        assert_eq!(id_time("zz"), None);
        assert_eq!(id_time("nothexxx00000"), None);
    }
}
