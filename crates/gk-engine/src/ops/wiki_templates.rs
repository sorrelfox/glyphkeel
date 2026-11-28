// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Templates for new wiki pages.
//!
//! - A project's templates are its pages marked as templates; ordinary
//!   lists and searches leave them out (and the pages inside them), so they
//!   live in a section of their own, edited, kept in history and exported
//!   like any page.
//! - The program comes with four more: meeting notes, a decision, a runbook
//!   and a retrospective. They aren't stored: their title and text come
//!   from the message file, in the program's language, when they are used.
//!   A page of the same name wins when a template is named.
//! - A new page made from a template gets the template's text with
//!   `{{date}}` (today, `YYYY-MM-DD`), `{{title}}` (the new page's title),
//!   `{{project}}` (the project's name) and `{{version}}` (the project's
//!   next version that isn't closed) filled in. Any other `{{…}}` stays as
//!   written, so macros such as `{{toc}}` keep working; so does
//!   `{{version}}` when the project has no such version.

use gk_api::ops::wiki::{WikiTemplate, WikiTemplateList, WikiTemplates, WikiTemplatesInput};
use gk_core::Id;
use gk_store::rusqlite::{OptionalExtension, Transaction};

use super::description::{self, Owner};
use super::lookup::{self, ProjectRow, b};
use super::{desc, wiki};
use crate::failure::Failure;
use crate::messages;
use crate::registry::Registry;

/// The templates that come with the program: their name, and the IDs of
/// their title and text in the message file.
const BUILT_IN: &[(&str, &str, &str)] = &[
    (
        "meeting-notes",
        "wiki-template-meeting-notes",
        "wiki-template-meeting-notes-body",
    ),
    (
        "decision",
        "wiki-template-decision",
        "wiki-template-decision-body",
    ),
    (
        "runbook",
        "wiki-template-runbook",
        "wiki-template-runbook-body",
    ),
    ("retro", "wiki-template-retro", "wiki-template-retro-body"),
];

/// The placeholders a template's text can hold.
const PLACEHOLDERS: &[&str] = &["date", "title", "project", "version"];

pub(super) fn register(r: &mut Registry) {
    r.query::<WikiTemplates, _>(desc::<WikiTemplates>(), |q, input: WikiTemplatesInput| {
        let project = lookup::project(q.tx, "project", &input.project)?;
        list(q.tx, &project)
    });
}

/// The text of a built-in template: placeholders as `{{name}}`, as a page
/// would hold them.
fn built_in_body(id: &str) -> String {
    let args: Vec<(&str, String)> = PLACEHOLDERS
        .iter()
        .map(|name| (*name, format!("{{{{{name}}}}}")))
        .collect();
    messages::ENGINE.text(id, &args)
}

/// The built-in template `name` (any case), as its title and text.
pub(crate) fn built_in(name: &str) -> Option<(String, String)> {
    let name = name.trim();
    BUILT_IN
        .iter()
        .find(|(n, _, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, title, body)| (messages::ENGINE.text(title, &[]), built_in_body(body)))
}

fn list(tx: &Transaction<'_>, project: &ProjectRow) -> Result<WikiTemplateList, Failure> {
    let mut items = Vec::new();
    let mut stmt = tx.prepare_cached(
        "SELECT id FROM wiki_pages
          WHERE project_id = ?1 AND deleted_at IS NULL AND is_template = 1
          ORDER BY title_fold, id",
    )?;
    let ids = stmt
        .query_map([b(project.id)], |r| lookup::id_at(r, 0))?
        .collect::<Result<Vec<Id>, _>>()?;
    for id in ids {
        let Some(page) = wiki::by_id(tx, id)? else {
            continue;
        };
        let (body, _) = description::current_text(tx, Owner::Wiki(id))?;
        items.push(WikiTemplate {
            name: id.to_string(),
            title: page.title.clone(),
            built_in: false,
            page: Some(wiki::page_ref(&page)),
            body,
        });
    }
    for (name, title, body) in BUILT_IN {
        items.push(WikiTemplate {
            name: (*name).to_owned(),
            title: messages::ENGINE.text(title, &[]),
            built_in: true,
            page: None,
            body: built_in_body(body),
        });
    }
    Ok(WikiTemplateList {
        total: items.len() as u64,
        items,
    })
}

/// What the placeholders of a new page's text stand for.
pub(crate) struct Fill<'a> {
    pub(crate) date: String,
    pub(crate) title: &'a str,
    pub(crate) project: &'a str,
    pub(crate) version: Option<String>,
}

impl Fill<'_> {
    fn value(&self, name: &str) -> Option<&str> {
        match name {
            "date" => Some(&self.date),
            "title" => Some(self.title),
            "project" => Some(self.project),
            "version" => self.version.as_deref(),
            _ => None,
        }
    }
}

/// `body` with its placeholders filled in; unknown ones, and `\{{…}}`,
/// stay as written. Placeholder names are matched ignoring case and
/// surrounding spaces (`{{ Date }}`).
pub(crate) fn fill(body: &str, with: &Fill<'_>) -> String {
    let mut out = String::with_capacity(body.len() + 32);
    let mut rest = body;
    while let Some(open) = rest.find("{{") {
        let escaped = rest[..open].ends_with('\\');
        out.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = after[..close].trim().to_ascii_lowercase();
        match with.value(&name).filter(|_| !escaped && !name.is_empty()) {
            Some(value) => out.push_str(value),
            None => out.push_str(&rest[open..open + 2 + close + 2]),
        }
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    out
}

/// The name of project `project`'s next version that isn't closed: the
/// earliest due, then the first in order.
pub(crate) fn next_version(tx: &Transaction<'_>, project: Id) -> Result<Option<String>, Failure> {
    Ok(tx
        .query_row(
            "SELECT name FROM versions WHERE project_id = ?1 AND status <> 'closed'
              ORDER BY due_date IS NULL, due_date, rank LIMIT 1",
            [b(project)],
            |r| r.get(0),
        )
        .optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with() -> Fill<'static> {
        Fill {
            date: "2026-11-28".into(),
            title: "Weekly",
            project: "Task Manager",
            version: None,
        }
    }

    #[test]
    fn known_placeholders_are_filled_and_others_stay() {
        assert_eq!(
            fill(
                "{{date}} {{ Title }} {{project}}\n{{toc}}\n{{tasks status:open}}\n{{version}}",
                &with()
            ),
            "2026-11-28 Weekly Task Manager\n{{toc}}\n{{tasks status:open}}\n{{version}}"
        );
        assert_eq!(fill("\\{{date}} {{", &with()), "\\{{date}} {{");
        assert_eq!(fill("{{}}", &with()), "{{}}");
    }

    #[test]
    fn built_in_templates_hold_their_placeholders() {
        for (name, _, _) in BUILT_IN {
            let (title, body) = built_in(name).unwrap();
            assert!(!title.is_empty() && !title.starts_with("wiki-template"));
            assert!(body.contains("{{date}}"), "{name}: {body}");
            assert!(
                body.contains("\n\n"),
                "{name} keeps its blank lines: {body:?}"
            );
            assert!(gk_core::check_markdown("body", &body).is_ok());
        }
        assert!(built_in("Meeting-Notes").is_some());
        assert!(built_in("weather").is_none());
    }
}
