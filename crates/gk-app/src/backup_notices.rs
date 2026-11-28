// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! A desktop notification when an automatic backup fails: the backup
//! folder is missing (a drive that isn't mounted), full or can't be
//! written. The engine records the failure in the activity once per run
//! of failures, so a missing drive notifies once, not every hour.
//!
//! The notification says nothing about the workspace's data, so it is the
//! same while the app is locked.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

use gk_api::Changed;

use crate::messages::text;
use crate::reminders::{Notice, Notifier};

/// The kind of history row an automatic backup writes, and the field only
/// a failed one has.
const ENTITY: &str = "backup";
const FAILED: &str = "failed";

/// Whether `event` records a failed automatic backup.
fn failed(event: &Changed) -> bool {
    event
        .changes
        .iter()
        .any(|c| c.entity == ENTITY && c.fields.iter().any(|f| f == FAILED))
}

fn notice() -> Notice {
    Notice {
        title: text("notification-backup-failed", &[]),
        body: text("notification-backup-failed-body", &[]),
        task: None,
    }
}

/// Starts showing failed automatic backups from `events` through
/// `notifier`, on a thread of its own that ends with the engine's event
/// bus.
pub(crate) fn start(
    events: Receiver<Changed>,
    notifier: Arc<dyn Notifier>,
) -> Option<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("gk-app-backups".into())
        .spawn(move || {
            while let Ok(event) = events.recv() {
                if failed(&event) {
                    let n = notice();
                    notifier.show_private(&n, &n);
                }
            }
        })
        .inspect_err(|err| eprintln!("glyphkeel-app: cannot watch the backups: {err}"))
        .ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::sync::Mutex;

    use gk_api::ops::common::{Actor, ActorKind, Via};
    use gk_api::{EntityChange, Origin};

    use super::*;

    #[derive(Default)]
    struct Seen(Mutex<Vec<Notice>>);

    impl Notifier for Seen {
        fn show(&self, notice: &Notice) {
            self.0.lock().unwrap().push(notice.clone());
        }
    }

    fn event(entity: &str, fields: &[&str]) -> Changed {
        Changed {
            seq: 1,
            group: "g".to_owned(),
            origin: Origin {
                via: Via::App,
                actor: Actor {
                    kind: ActorKind::User,
                    name: "You".to_owned(),
                },
                session: None,
            },
            changes: vec![EntityChange {
                entity: entity.to_owned(),
                id: "b".to_owned(),
                project: None,
                fields: fields.iter().map(|f| (*f).to_owned()).collect(),
            }],
        }
    }

    #[test]
    fn only_a_failed_backup_notifies() {
        let (send, receive) = std::sync::mpsc::channel();
        let seen = Arc::new(Seen::default());
        let thread = start(receive, Arc::clone(&seen) as Arc<dyn Notifier>).unwrap();
        send.send(event("backup", &["kind", "name", "size"]))
            .unwrap();
        send.send(event("task", &["failed"])).unwrap();
        send.send(event("backup", &["failed"])).unwrap();
        drop(send);
        thread.join().unwrap();
        let shown = seen.0.lock().unwrap();
        assert_eq!(shown.len(), 1, "{shown:?}");
        assert_eq!(shown[0].title, text("notification-backup-failed", &[]));
        assert_ne!(shown[0].body, "notification-backup-failed-body");
        assert_eq!(shown[0].task, None);
    }
}
