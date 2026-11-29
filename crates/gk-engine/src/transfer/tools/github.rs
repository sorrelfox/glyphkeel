// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! A repository's issues as the GitHub command line lists them:
//!
//! ```text
//! gh issue list --state all --limit 10000 \
//!   --json number,title,body,state,labels,milestone,createdAt,closedAt,comments,assignees,url
//! ```
//!
//! A JSON array, one object per issue. Open issues go to the project's
//! first to-do status and closed ones to its first done status; milestones
//! become versions with their due dates; each task keeps the issue's
//! number in the field "GitHub #" and its address as a link at the top of
//! its description. Pull requests (an address with `/pull/`) are left out
//! unless asked for. The program never calls GitHub.

use gk_api::OpError;
use gk_api::ops::common::Category;
use serde::Deserialize;

use super::{
    Item, ReadOptions, Skip, Source, SourceComment, SourceLabel, SourceProject, SourceStatus,
    SourceVersion, bad_json, clean_title, day_of, nearest_hue, rfc3339_ms,
};
use crate::messages;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Issue {
    number: Option<i64>,
    title: String,
    body: String,
    state: String,
    labels: Vec<Label>,
    milestone: Option<Milestone>,
    created_at: Option<String>,
    closed_at: Option<String>,
    updated_at: Option<String>,
    comments: Vec<Comment>,
    url: String,
    is_pull_request: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Label {
    name: String,
    color: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Milestone {
    title: String,
    description: String,
    due_on: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Comment {
    author: Option<Author>,
    body: String,
    created_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Author {
    login: String,
}

/// The file's states: GitHub's open and closed.
const OPEN: &str = "Open";
const CLOSED: &str = "Closed";

/// Whether an address is one this program writes into a link.
fn web_address(url: &str) -> bool {
    url.starts_with("https://") && !url.contains(char::is_whitespace) && !url.contains(')')
}

/// Reads the list of issues.
pub(crate) fn read(bytes: &[u8], o: &ReadOptions<'_>) -> Result<Source, OpError> {
    let issues: Vec<Issue> = serde_json::from_slice(bytes).map_err(|e| bad_json(&e))?;
    if issues.len() > o.max_items {
        return Err(messages::with(
            "import-too-many-items",
            &[("max", o.max_items.to_string())],
            |m| OpError::limit(m, o.max_items as u64),
        ));
    }
    let mut labels: Vec<SourceLabel> = Vec::new();
    let mut versions: Vec<SourceVersion> = Vec::new();
    let mut items = Vec::with_capacity(issues.len());
    let mut repo: Option<String> = None;
    // Oldest first, so the tasks' numbers follow the issues'.
    let mut issues = issues;
    issues.sort_by_key(|i| i.number.unwrap_or(i64::MAX));
    for issue in issues {
        for l in &issue.labels {
            let name = clean_title(&l.name);
            if !name.is_empty()
                && !labels
                    .iter()
                    .any(|x| gk_core::fold(&x.name) == gk_core::fold(&name))
            {
                labels.push(SourceLabel {
                    name,
                    hue: l.color.as_deref().and_then(nearest_hue),
                });
            }
        }
        if let Some(m) = &issue.milestone {
            let name = clean_title(&m.title);
            if !name.is_empty()
                && !versions
                    .iter()
                    .any(|v| gk_core::fold(&v.name) == gk_core::fold(&name))
            {
                versions.push(SourceVersion {
                    name,
                    description: m.description.clone(),
                    due: m.due_on.as_deref().and_then(day_of),
                });
            }
        }
        if repo.is_none() && web_address(&issue.url) {
            // https://github.com/owner/name/issues/12
            let parts: Vec<&str> = issue.url.split('/').collect();
            if parts.len() >= 5 {
                repo = Some(parts[4].to_owned());
            }
        }
        let closed = issue.state.eq_ignore_ascii_case("closed");
        let pull = issue.is_pull_request || issue.url.contains("/pull/");
        let mut description = String::new();
        if web_address(&issue.url) {
            let label = match issue.number {
                Some(n) => {
                    messages::ENGINE.text("import-github-link", &[("number", n.to_string())])
                }
                None => issue.url.clone(),
            };
            description.push_str(&format!("[{label}]({})", issue.url));
        }
        let body = issue.body.trim();
        if !body.is_empty() {
            if !description.is_empty() {
                description.push_str("\n\n");
            }
            description.push_str(body);
        }
        let mut item = Item {
            source: issue
                .number
                .map_or_else(|| issue.url.clone(), |n| format!("#{n}")),
            title: issue.title.clone(),
            description,
            status: Some(if closed { CLOSED } else { OPEN }.to_owned()),
            closed,
            labels: issue
                .labels
                .iter()
                .map(|l| clean_title(&l.name))
                .filter(|l| !l.is_empty())
                .collect(),
            version: issue.milestone.as_ref().map(|m| clean_title(&m.title)),
            number: issue.number.filter(|n| *n > 0),
            created: issue.created_at.as_deref().and_then(rfc3339_ms),
            closed_at: issue.closed_at.as_deref().and_then(rfc3339_ms),
            updated: issue.updated_at.as_deref().and_then(rfc3339_ms),
            ..Item::default()
        };
        if pull && !o.input.pull_requests {
            item.skip = Some(Skip::PullRequest);
        }
        item.comments = issue
            .comments
            .iter()
            .take(super::MAX_COMMENTS)
            .map(|c| SourceComment {
                author: c.author.as_ref().map(|a| a.login.clone()),
                at: c.created_at.as_deref().and_then(rfc3339_ms),
                body: c.body.clone(),
            })
            .collect();
        items.push(item);
    }
    Ok(Source {
        projects: vec![SourceProject {
            name: repo.unwrap_or_else(|| "GitHub".to_owned()),
            statuses: vec![
                SourceStatus {
                    name: OPEN.to_owned(),
                    category: Some(Category::Todo),
                    by_category: true,
                },
                SourceStatus {
                    name: CLOSED.to_owned(),
                    category: Some(Category::Done),
                    by_category: true,
                },
            ],
            labels,
            versions,
            items,
        }],
        problems: Vec::new(),
        files: Vec::new(),
    })
}
