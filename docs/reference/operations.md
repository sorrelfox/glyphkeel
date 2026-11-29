<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Generated from the operation catalog by `cargo xtask gen`. Do not edit. -->

# Operations

Everything Glyphkeel can do is an operation of one catalog. The desktop app, the `glyphkeel` command and the MCP server for agents are three views of it, so they offer the same operations with the same rules.

The safety class decides who may run an operation:

- `read` changes nothing;
- `write` creates or changes data and can be undone;
- `trash` moves data to the trash, from where it can be restored;
- `permanent` can't be undone in the app and is confirmed first;
- `app` changes the application itself and is never offered to agents.

| Operation | Class | Reachable from | MCP tool | Command |
|---|---|---|---|---|
| `workspace.get` | read | app, command line, MCP | `get_workspace` | `glyphkeel workspace` |
| `settings.get` | read | app, command line, MCP | `get_workspace` | `glyphkeel settings get` |
| `settings.update` | write | app, command line, MCP | `update_settings` | `glyphkeel settings set` |
| `search.query` | read | app, command line, MCP | `search` | `glyphkeel search <text>` |
| `project.list` | read | app, command line, MCP | `list_projects` | `glyphkeel project list` |
| `project.get` | read | app, command line, MCP | `get_project` | `glyphkeel project show <project>` |
| `project.create` | write | app, command line, MCP | `create_project` | `glyphkeel project create` |
| `project.update` | write | app, command line, MCP | `update_project` | `glyphkeel project edit <project>` |
| `project.move` | write | app, command line, MCP | `update_project` | `glyphkeel project move <project>` |
| `project.change_key` | write | app, command line, MCP | `update_project` | `glyphkeel project rekey <project>` |
| `project.archive` | write | app, command line, MCP | `update_project` | `glyphkeel project archive <project>` |
| `project.unarchive` | write | app, command line, MCP | `update_project` | `glyphkeel project unarchive <project>` |
| `project.delete` | trash | app, command line, MCP | `delete_project` | `glyphkeel project delete <project>` |
| `project.brief` | read | app, command line, MCP | `get_agent_brief` | `glyphkeel project brief <project>` |
| `folder.list` | read | app, command line, MCP | `list_folders` | `glyphkeel folder list` |
| `folder.create` | write | app, command line, MCP | `create_folder` | `glyphkeel folder create` |
| `folder.update` | write | app, command line, MCP | `update_folder` | `glyphkeel folder edit <folder>` |
| `folder.rename` | write | app, command line, MCP | `update_folder` | `glyphkeel folder rename <folder> <name>` |
| `folder.delete` | write | app, command line, MCP | `delete_folder` | `glyphkeel folder delete <folder>` |
| `folder.move` | write | app, command line, MCP | `move_project_to_folder` | `glyphkeel folder move <project>` |
| `status.create` | write | app, command line, MCP | `update_project` | `glyphkeel status add` |
| `status.update` | write | app, command line, MCP | `update_project` | `glyphkeel status edit` |
| `status.reorder` | write | app, command line, MCP | `update_project` | `glyphkeel status move` |
| `status.delete` | permanent | app, command line, MCP | `update_project` | `glyphkeel status delete` |
| `type.create` | write | app, command line, MCP | `update_project` | `glyphkeel type add` |
| `type.update` | write | app, command line, MCP | `update_project` | `glyphkeel type edit` |
| `type.delete` | permanent | app, command line, MCP | `update_project` | `glyphkeel type delete` |
| `label.create` | write | app, command line, MCP | `update_project` | `glyphkeel label add` |
| `label.update` | write | app, command line, MCP | `update_project` | `glyphkeel label edit` |
| `label.delete` | permanent | app, command line, MCP | `update_project` | `glyphkeel label delete` |
| `version.list` | read | app, command line, MCP | `list_versions` | `glyphkeel version list <project>` |
| `version.get` | read | app, command line, MCP | `get_version` | `glyphkeel version show <version>` |
| `version.create` | write | app, command line, MCP | `create_version` | `glyphkeel version create` |
| `version.update` | write | app, command line, MCP | `update_version` | `glyphkeel version edit <version>` |
| `version.delete` | write | app, command line, MCP | `delete_version` | `glyphkeel version delete <version>` |
| `sprint.list` | read | app, command line, MCP | `list_sprints` | `glyphkeel sprint list <project>` |
| `sprint.get` | read | app, command line, MCP | `get_sprint` | `glyphkeel sprint show <sprint>` |
| `sprint.create` | write | app, command line, MCP | `create_sprint` | `glyphkeel sprint create` |
| `sprint.update` | write | app, command line, MCP | `update_sprint` | `glyphkeel sprint edit <sprint>` |
| `sprint.delete` | write | app, command line, MCP | `delete_sprint` | `glyphkeel sprint delete <sprint>` |
| `sprint.start` | write | app, command line, MCP | `start_sprint` | `glyphkeel sprint start <sprint>` |
| `sprint.complete` | write | app, command line, MCP | `complete_sprint` | `glyphkeel sprint complete <sprint>` |
| `sprint.add_tasks` | write | app, command line, MCP | `add_tasks_to_sprint` | `glyphkeel sprint add <sprint>` |
| `sprint.remove_tasks` | write | app, command line, MCP | `remove_tasks_from_sprint` | `glyphkeel sprint remove` |
| `sprint.burndown` | read | app, command line, MCP | `get_sprint_burndown` | `glyphkeel sprint burndown <sprint>` |
| `field.list` | read | app, command line, MCP | `list_custom_fields` | `glyphkeel field list` |
| `field.create` | write | app, command line, MCP | `create_custom_field` | `glyphkeel field add` |
| `field.update` | write | app, command line, MCP | `update_custom_field` | `glyphkeel field edit` |
| `field.delete` | permanent | app, command line, MCP | `delete_custom_field` | `glyphkeel field delete` |
| `task.search` | read | app, command line, MCP | `search_tasks` | `glyphkeel task list` |
| `task.get` | read | app, command line, MCP | `get_task` | `glyphkeel task show <keys>` |
| `task.context` | read | app, command line, MCP | `get_task_context` | `glyphkeel task context <key>` |
| `task.create` | write | app, command line, MCP | `create_task` | `glyphkeel task create` |
| `task.update` | write | app, command line, MCP | `update_task` | `glyphkeel task edit <key>` |
| `task.move` | write | app, command line, MCP | `move_task` | `glyphkeel task move <key>` |
| `task.move_check` | read | app, command line, MCP | `check_move` | `glyphkeel task move-check <keys>` |
| `task.delete` | trash | app, command line, MCP | `delete_tasks` | `glyphkeel task delete <keys>` |
| `task.bulk_update` | write | app, command line, MCP | `bulk_update_tasks` | `glyphkeel task bulk` |
| `task.reorder_subtask` | write | app, command line, MCP | `reorder_subtask` | `glyphkeel task reorder-subtask <key>` |
| `task.resolve_conflict` | write | app, command line, MCP | `update_task` | `glyphkeel task resolve <key>` |
| `checklist.update` | write | app, command line, MCP | `update_checklist` | `glyphkeel task check <key>` |
| `task.duplicate` | write | app, command line, MCP | `duplicate_task` | `glyphkeel task duplicate <key>` |
| `task.claim` | write | app, command line, MCP | `claim_task` | `glyphkeel task claim <key>` |
| `task.release` | write | app, command line, MCP | `release_task` | `glyphkeel task release <key>` |
| `task.start` | write | app, command line, MCP | `start_task` | — |
| `task.finish` | write | app, command line, MCP | `finish_task` | — |
| `relation.add` | write | app, command line, MCP | `link_tasks` | `glyphkeel task link <key>` |
| `relation.remove` | write | app, command line, MCP | `unlink_tasks` | `glyphkeel task unlink <key>` |
| `recurrence.set` | write | app, command line, MCP | `set_recurrence` | `glyphkeel recurrence set <key>` |
| `recurrence.clear` | write | app, command line, MCP | `stop_recurrence` | `glyphkeel recurrence clear <key>` |
| `recurrence.skip` | write | app, command line, MCP | `skip_occurrence` | `glyphkeel recurrence skip <key>` |
| `recurrence.preview` | read | app, command line, MCP | `preview_recurrence` | `glyphkeel recurrence preview` |
| `recurrence.run` | write | app, command line | — | `glyphkeel recurrence run` |
| `template.list` | read | app, command line, MCP | `list_templates` | `glyphkeel template list` |
| `template.get` | read | app, command line, MCP | `get_template` | `glyphkeel template show <template>` |
| `template.create` | write | app, command line, MCP | `create_template` | `glyphkeel template create <name>` |
| `template.update` | write | app, command line, MCP | `update_template` | `glyphkeel template edit <template>` |
| `template.delete` | write | app, command line, MCP | `delete_template` | `glyphkeel template delete <template>` |
| `template.apply` | write | app, command line, MCP | `use_template` | `glyphkeel template use <template>` |
| `description.history` | read | app, command line, MCP | `get_task` | `glyphkeel description history` |
| `description.revision` | read | app, command line, MCP | `get_description_revision` | `glyphkeel description show <revision>` |
| `markdown.render` | read | app | — | — |
| `comment.list` | read | app, command line, MCP | `get_task` | `glyphkeel comment list <key>` |
| `comment.add` | write | app, command line, MCP | `add_comment` | `glyphkeel comment add <key>` |
| `comment.update` | write | app, command line, MCP | `update_comment` | `glyphkeel comment edit <comment>` |
| `comment.delete` | trash | app, command line, MCP | `delete_comment` | `glyphkeel comment delete <comment>` |
| `draft.get` | read | app | — | — |
| `draft.list` | read | app | — | — |
| `draft.save` | app | app | — | — |
| `draft.discard` | app | app | — | — |
| `time.log` | write | app, command line, MCP | `log_time` | `glyphkeel time log <key>` |
| `time.update` | write | app, command line, MCP | `update_time_entry` | `glyphkeel time edit <entry>` |
| `time.delete` | trash | app, command line, MCP | `delete_time_entry` | `glyphkeel time delete <entry>` |
| `time.report` | read | app, command line, MCP | `get_time_report` | `glyphkeel time report` |
| `work_kind.list` | read | app, command line, MCP | `list_work_kinds` | `glyphkeel work-kind list` |
| `work_kind.create` | write | app, command line, MCP | `create_work_kind` | `glyphkeel work-kind create` |
| `work_kind.update` | write | app, command line, MCP | `update_work_kind` | `glyphkeel work-kind edit <kind>` |
| `work_kind.delete` | write | app, command line, MCP | `delete_work_kind` | `glyphkeel work-kind delete <kind>` |
| `report.created_closed` | read | app, command line, MCP | `get_created_closed_report` | `glyphkeel report created-closed` |
| `report.cumulative_flow` | read | app, command line, MCP | `get_cumulative_flow` | `glyphkeel report flow` |
| `report.cycle_time` | read | app, command line, MCP | `get_cycle_time` | `glyphkeel report cycle-time` |
| `report.velocity` | read | app, command line, MCP | `get_velocity` | `glyphkeel report velocity <project>` |
| `report.burnup` | read | app, command line, MCP | `get_burnup` | `glyphkeel report burnup` |
| `report.estimates` | read | app, command line, MCP | `get_estimate_accuracy` | `glyphkeel report estimates` |
| `report.workload` | read | app, command line, MCP | `get_workload` | `glyphkeel report workload` |
| `timer.get` | read | app, command line, MCP | `get_workspace` | `glyphkeel timer status` |
| `timer.start` | write | app, command line, MCP | `start_timer` | `glyphkeel timer start <key>` |
| `timer.pause` | write | app, command line, MCP | `pause_timer` | `glyphkeel timer pause` |
| `timer.stop` | write | app, command line, MCP | `stop_timer` | `glyphkeel timer stop` |
| `reminder.set` | write | app, command line, MCP | `set_reminder` | `glyphkeel reminder set <key>` |
| `reminder.clear` | write | app, command line, MCP | `clear_reminder` | `glyphkeel reminder clear <key>` |
| `reminder.due` | read | app, command line, MCP | `get_reminders` | `glyphkeel reminder due` |
| `reminder.acknowledge` | write | app, command line, MCP | `acknowledge_reminders` | `glyphkeel reminder ack <ids>` |
| `today.get` | read | app, command line, MCP | `get_today` | `glyphkeel today` |
| `digest.get` | read | app, command line, MCP | `get_digest` | `glyphkeel digest show` |
| `digest.dismiss` | app | app, command line | — | `glyphkeel digest dismiss` |
| `board.get` | read | app, command line, MCP | `get_board` | `glyphkeel board <project>` |
| `board.get_across` | read | app, command line, MCP | `get_board_across` | `glyphkeel board all` |
| `layout.get` | read | app, command line, MCP | `get_board` | `glyphkeel board layout show <project>` |
| `layout.update` | write | app, command line, MCP | `set_board_layout` | `glyphkeel board layout set <project>` |
| `view.list` | read | app, command line, MCP | `list_views` | `glyphkeel view list` |
| `view.create` | write | app, command line, MCP | `create_view` | `glyphkeel view create` |
| `view.update` | write | app, command line, MCP | `update_view` | `glyphkeel view edit <view>` |
| `view.delete` | write | app, command line, MCP | `delete_view` | `glyphkeel view delete <view>` |
| `dashboard.list` | read | app, command line, MCP | `list_dashboards` | `glyphkeel dashboard list` |
| `dashboard.show` | read | app, command line, MCP | `get_dashboard` | `glyphkeel dashboard show <dashboard>` |
| `dashboard.widget` | read | app, command line, MCP | `get_dashboard_widget` | `glyphkeel dashboard widget <dashboard> <widget>` |
| `dashboard.create` | write | app, command line, MCP | `create_dashboard` | `glyphkeel dashboard create` |
| `dashboard.update` | write | app, command line, MCP | `update_dashboard` | `glyphkeel dashboard edit <dashboard>` |
| `dashboard.delete` | write | app, command line, MCP | `delete_dashboard` | `glyphkeel dashboard delete <dashboard>` |
| `dashboard.add_widget` | write | app, command line, MCP | `add_dashboard_widget` | `glyphkeel dashboard add-widget <dashboard>` |
| `dashboard.update_widget` | write | app, command line, MCP | `update_dashboard_widget` | `glyphkeel dashboard edit-widget <dashboard> <widget>` |
| `dashboard.remove_widget` | write | app, command line, MCP | `remove_dashboard_widget` | `glyphkeel dashboard remove-widget <dashboard> <widget>` |
| `list.layout.get` | read | app | — | — |
| `list.layout.update` | write | app | — | — |
| `query.parse` | read | app | — | — |
| `date.parse` | read | app | — | — |
| `schedule.get` | read | app, command line, MCP | `get_schedule` | `glyphkeel schedule` |
| `schedule.preview_move` | read | app | — | — |
| `gantt.layout.get` | read | app | — | — |
| `gantt.layout.update` | write | app | — | — |
| `baseline.list` | read | app, command line, MCP | `list_baselines` | `glyphkeel baseline list <project>` |
| `baseline.create` | write | app, command line, MCP | `create_baseline` | `glyphkeel baseline create <project>` |
| `baseline.rename` | write | app, command line, MCP | `update_baseline` | `glyphkeel baseline rename <project>` |
| `baseline.delete` | write | app, command line, MCP | `delete_baseline` | `glyphkeel baseline delete <project>` |
| `workdays.get` | read | app, command line, MCP | `get_work_calendar` | `glyphkeel workdays` |
| `holiday.add` | write | app, command line, MCP | `add_holiday` | `glyphkeel holiday add` |
| `holiday.delete` | write | app, command line, MCP | `delete_holiday` | `glyphkeel holiday delete` |
| `holiday.import` | write | app, command line, MCP | `import_holidays` | `glyphkeel holiday import` |
| `schedule.reschedule` | write | app, command line, MCP | `reschedule_project` | `glyphkeel reschedule <project>` |
| `git.get` | read | app, command line, MCP | `get_git_settings` | `glyphkeel git show <project>` |
| `git.repo_add` | write | app, command line | — | `glyphkeel git repo add <project>` |
| `git.repo_update` | write | app, command line | — | `glyphkeel git repo update <project>` |
| `git.repo_remove` | write | app, command line | — | `glyphkeel git repo remove <project>` |
| `git.branch_template` | write | app, command line | — | `glyphkeel git branch-template <project>` |
| `git.scan` | write | app, command line, MCP | `scan_repositories` | `glyphkeel git scan` |
| `git.commits` | read | app, command line, MCP | `list_commits` | `glyphkeel git commits <task>` |
| `wiki.list` | read | app, command line, MCP | `list_wiki_pages` | `glyphkeel wiki list` |
| `wiki.search` | read | app, command line, MCP | `search_wiki_pages` | `glyphkeel wiki search <text>` |
| `wiki.get` | read | app, command line, MCP | `get_wiki_page` | `glyphkeel wiki get <page>` |
| `wiki.create` | write | app, command line, MCP | `create_wiki_page` | `glyphkeel wiki new` |
| `wiki.update` | write | app, command line, MCP | `update_wiki_page` | `glyphkeel wiki put <page>` |
| `wiki.move` | write | app, command line, MCP | `update_wiki_page` | `glyphkeel wiki move <page>` |
| `wiki.delete` | trash | app, command line, MCP | `delete_wiki_page` | `glyphkeel wiki delete <page>` |
| `wiki.history` | read | app, command line, MCP | `get_wiki_history` | `glyphkeel wiki history <page>` |
| `wiki.export` | write | app, command line, MCP | `export_wiki_page` | `glyphkeel wiki export <page>` |
| `wiki.import` | write | app, command line, MCP | `import_wiki_pages` | `glyphkeel wiki import <path>` |
| `wiki.related_tasks` | read | app, command line, MCP | `get_wiki_page` | `glyphkeel wiki related <page>` |
| `wiki.templates` | read | app, command line, MCP | `list_wiki_templates` | `glyphkeel wiki templates <project>` |
| `wiki.mirror.get` | read | app, command line | — | `glyphkeel wiki mirror-status <project>` |
| `wiki.mirror.update` | app | app, command line | — | `glyphkeel wiki mirror <project>` |
| `wiki.mirror.remove` | app | app, command line | — | `glyphkeel wiki unmirror <project>` |
| `wiki.sync` | app | app, command line | — | `glyphkeel wiki sync <project>` |
| `wiki.backlinks` | read | app, command line, MCP | `get_wiki_page` | `glyphkeel wiki backlinks <page>` |
| `wiki.references` | read | app, command line, MCP | `get_wiki_page` | `glyphkeel wiki references <page>` |
| `task.backlinks` | read | app, command line, MCP | `get_task` | `glyphkeel task backlinks <key>` |
| `task.references` | read | app, command line, MCP | `get_task` | `glyphkeel task references <key>` |
| `file.get` | read | app, command line, MCP | `read_attachment` | `glyphkeel file show <attachment>` |
| `file.read` | read | app, command line, MCP | `read_attachment` | `glyphkeel file cat <attachment>` |
| `file.thumbnail` | read | app | — | — |
| `file.attach` | write | app, command line, MCP | `attach_file` | `glyphkeel file attach` |
| `file.delete` | trash | app, command line, MCP | `delete_attachment` | `glyphkeel file delete <attachment>` |
| `file.cover` | write | app, command line, MCP | `set_card_cover` | `glyphkeel file cover <task>` |
| `file.versions` | read | app, command line, MCP | `read_attachment` | `glyphkeel file versions <attachment>` |
| `file.upload_version` | write | app, command line, MCP | `attach_file` | `glyphkeel file upload-version <attachment>` |
| `file.restore_version` | write | app, command line, MCP | `restore_file_version` | `glyphkeel file restore-version <attachment> <version>` |
| `file.delete_version` | permanent | app, command line, MCP | `delete_file_version` | `glyphkeel file delete-version <attachment> <version>` |
| `file.index_status` | read | app | — | — |
| `file.reindex` | write | app | — | — |
| `agent.sessions` | read | app, command line, MCP | `get_activity` | `glyphkeel agents sessions` |
| `agent.policy.update` | app | app, command line | — | `glyphkeel agents policy` |
| `agent.limits.update` | app | app | — | — |
| `proposal.list` | read | app, command line, MCP | `get_proposals` | `glyphkeel proposals list` |
| `proposal.get` | read | app, command line, MCP | `get_proposals` | `glyphkeel proposals show <id>` |
| `proposal.approve` | write | app, command line | — | `glyphkeel proposals approve <ids>` |
| `proposal.reject` | write | app, command line | — | `glyphkeel proposals reject <ids>` |
| `rules.update` | app | app, command line | — | `glyphkeel project rules <project>` |
| `automation.list` | read | app, command line, MCP | `list_automations` | `glyphkeel automation list` |
| `automation.get` | read | app, command line, MCP | `get_automation` | `glyphkeel automation show <rule>` |
| `automation.create` | write | app, command line, MCP | `create_automation` | `glyphkeel automation create` |
| `automation.update` | write | app, command line, MCP | `update_automation` | `glyphkeel automation edit <rule>` |
| `automation.delete` | write | app, command line, MCP | `delete_automation` | `glyphkeel automation delete <rule>` |
| `automation.runs` | read | app, command line, MCP | `get_automation_runs` | `glyphkeel automation runs` |
| `automation.test` | write | app, command line, MCP | `test_automation` | `glyphkeel automation test <task>` |
| `automation.run` | write | app, command line | — | `glyphkeel automation run` |
| `history.feed` | read | app, command line, MCP | `get_activity` | `glyphkeel activity` |
| `history.revert` | write | app, command line, MCP | `revert_changes` | `glyphkeel revert` |
| `history.undo` | app | app | — | — |
| `history.redo` | app | app | — | — |
| `trash.list` | read | app, command line, MCP | `list_trash` | `glyphkeel trash list` |
| `trash.restore` | write | app, command line, MCP | `restore_from_trash` | `glyphkeel trash restore <items>` |
| `trash.purge` | permanent | app, command line, MCP | `purge_trash` | `glyphkeel trash purge <items>` |
| `backup.create` | write | app, command line, MCP | `create_backup` | `glyphkeel backup create` |
| `backup.list` | read | app, command line, MCP | `list_backups` | `glyphkeel backup list` |
| `backup.verify` | read | app, command line, MCP | `verify_backup` | `glyphkeel backup verify <name>` |
| `backup.restore` | app | app, command line | — | `glyphkeel backup restore <name>` |
| `backup.delete` | permanent | app, command line | — | `glyphkeel backup delete <name>` |
| `backup.folder.update` | app | app | — | — |
| `backup.schedule.update` | app | app | — | — |
| `backup.run` | app | app, command line | — | `glyphkeel backup run` |
| `transfer.export` | write | app, command line, MCP | `export_data` | `glyphkeel export` |
| `transfer.import` | write | app, command line, MCP | `import_data` | `glyphkeel import <path>` |
| `transfer.import_csv` | write | app, command line, MCP | `import_csv` | `glyphkeel import csv <path>` |
| `csv_preset.list` | read | app, command line, MCP | `list_csv_presets` | `glyphkeel csv-preset list` |
| `csv_preset.save` | write | app, command line, MCP | `save_csv_preset` | `glyphkeel csv-preset save <name>` |
| `csv_preset.delete` | write | app, command line, MCP | `delete_csv_preset` | `glyphkeel csv-preset delete <name>` |
| `transfer.import_trello` | write | app, command line, MCP | `import_trello` | `glyphkeel import trello <path>` |
| `transfer.import_todoist` | write | app, command line, MCP | `import_todoist` | `glyphkeel import todoist <path>` |
| `transfer.import_github` | write | app, command line, MCP | `import_github_issues` | `glyphkeel import github <path>` |
| `transfer.import_markdown` | write | app, command line, MCP | `import_markdown` | `glyphkeel import markdown <path>` |
| `calendar.export` | read | app, command line | — | `glyphkeel calendar export` |
| `calendar.feed.list` | read | app | — | — |
| `calendar.feed.save` | app | app | — | — |
| `calendar.feed.delete` | app | app | — | — |

## `workspace.get`

The open workspace: its name and ID, the schema and program versions, who is asking with which rights, the settings, the limits on agents and a short guide.

Input: `WorkspaceGetInput`. Output: `WorkspaceInfo`. Schemas: [catalog.schema.json](catalog.schema.json).

## `settings.get`

Read the workspace settings.

Input: `SettingsGetInput`. Output: `Settings`. Schemas: [catalog.schema.json](catalog.schema.json).

## `settings.update`

Change workspace settings that are not about agents: trash retention, reminder time, working hours and days, the working days of the week, first day of the week, the timer reminder, the recently closed cards a Done column shows.

Input: `SettingsPatch`. Output: `SettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `search.query`

Search task titles and descriptions, comments, wiki pages, file names and the text inside attached files for words and fragments, ranked, with the matches marked; a task key finds that task.

Input: `SearchInput`. Output: `SearchResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.list`

The project tree in sidebar order, with keys, names and open-task counts; archived projects on request.

Input: `ProjectListInput`. Output: `ProjectList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.get`

One project with its statuses (board order, category, WIP limit), task types, labels, modules, sub-projects and counts.

Input: `ProjectRef`. Output: `Project`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.create`

Create a project, optionally in a folder, or a sub-project that copies its parent's statuses, types and labels; without a colour it gets one its sibling projects don't use yet.

Input: `ProjectCreateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.update`

Change a project: name, description, colour, icon, modules, key, place in the tree, archived; add, change, reorder or remove statuses, types and labels, all in one change.

Input: `ProjectUpdateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.move`

Move a project under another one (at most 3 levels), to the top level, or among its siblings.

Input: `ProjectMoveInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.change_key`

Give a project a new key; the old key and the old task keys keep working.

Input: `ProjectRekeyInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.archive`

Archive a project and its sub-projects: they become read-only and leave the sidebar.

Input: `ProjectRef`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.unarchive`

Unarchive a project and its sub-projects.

Input: `ProjectRef`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.delete`

Move a project and its sub-projects, with everything in them, to the trash. Agents need the full profile.

Input: `ProjectDeleteInput`. Output: `ProjectDeleted`. Schemas: [catalog.schema.json](catalog.schema.json).

## `project.brief`

The project's instructions for agents: the wiki page marked as the brief, else the project's description.

Input: `ProjectRef`. Output: `AgentBrief`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.list`

The project folders in sidebar order, each with its projects and their open tasks.

Input: `FolderListInput`. Output: `FolderList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.create`

Make a folder to group top-level projects in the sidebar.

Input: `FolderCreateInput`. Output: `FolderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.update`

Rename a folder, change its colour or move it among the folders.

Input: `FolderUpdateInput`. Output: `FolderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.rename`

Rename a folder.

Input: `FolderRenameInput`. Output: `FolderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.delete`

Delete a folder; its projects stay and go back to the top level. Revert brings it back.

Input: `FolderRef`. Output: `FolderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `folder.move`

Put a top-level project into a folder or take it out, or move it within its folder.

Input: `FolderMoveInput`. Output: `FolderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `status.create`

Add a status (a board column) to a project.

Input: `StatusCreateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `status.update`

Rename or recolour a status, change its category or its WIP limit.

Input: `StatusUpdateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `status.reorder`

Move a status in the project's board order.

Input: `StatusReorderInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `status.delete`

Delete a status; its tasks move to the status named. Can't be undone.

Input: `StatusDeleteInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `type.create`

Add a task type to a project.

Input: `TypeCreateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `type.update`

Rename, reshape, recolour or reorder a task type, or make it the default.

Input: `TypeUpdateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `type.delete`

Delete a task type; its tasks get another type. Can't be undone.

Input: `TypeDeleteInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `label.create`

Add a label to a project; without a colour it gets the first palette colour the project's labels don't use yet.

Input: `LabelCreateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `label.update`

Rename or recolour a label.

Input: `LabelUpdateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `label.delete`

Delete a label and take it off every task. Can't be undone.

Input: `LabelDeleteInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `version.list`

The versions of a project and those its ancestors share with it, with status, dates and progress; with their tasks for the roadmap.

Input: `VersionListInput`. Output: `VersionList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `version.get`

One version with its progress and its tasks.

Input: `VersionGetInput`. Output: `Version`. Schemas: [catalog.schema.json](catalog.schema.json).

## `version.create`

Create a version of a project: name, description, status, start and due dates, and whether its sub-projects can use it.

Input: `VersionCreateInput`. Output: `VersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `version.update`

Rename a version, change its description, dates, sharing or status, or close it and move its open tasks to another version.

Input: `VersionUpdateInput`. Output: `VersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `version.delete`

Delete a version; its tasks are planned for no version. Revert brings both back.

Input: `VersionDeleteInput`. Output: `VersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.list`

The sprints of a project with their state, dates and progress; with their tasks and the backlog for the sprints page.

Input: `SprintListInput`. Output: `SprintList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.get`

One sprint with its progress and its tasks.

Input: `SprintGetInput`. Output: `Sprint`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.create`

Plan a sprint in a project: name, goal, start and end dates, and tasks to put in it.

Input: `SprintCreateInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.update`

Rename a sprint or change its goal or dates.

Input: `SprintUpdateInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.delete`

Delete a planned or closed sprint; its tasks go back to the backlog. Revert brings both back.

Input: `SprintDeleteInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.start`

Start a planned sprint, with its dates; a project has one active sprint at a time.

Input: `SprintStartInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.complete`

Complete the active sprint and move its open tasks to a planned sprint or back to the backlog.

Input: `SprintCompleteInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.add_tasks`

Put tasks in a planned or active sprint of their project, moving them from any other sprint.

Input: `SprintAddTasksInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.remove_tasks`

Take tasks out of their sprint, back to the backlog.

Input: `SprintRemoveTasksInput`. Output: `SprintChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `sprint.burndown`

The burndown of an active or closed sprint: its open and total tasks and estimates at the end of each day.

Input: `SprintBurndownInput`. Output: `SprintBurndown`. Schemas: [catalog.schema.json](catalog.schema.json).

## `field.list`

The custom fields of a project (its own and those of every project) or of the whole workspace: name, query name, kind, options, default, task types, required, and how many tasks have a value.

Input: `CustomFieldListInput`. Output: `CustomFieldList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `field.create`

Add a custom field to a project, or to every project: text, Markdown, whole number, decimal, date, yes/no, select, multi-select or link; with options, a default, the task types it shows for, and whether it is required.

Input: `CustomFieldCreateInput`. Output: `CustomFieldChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `field.update`

Rename a custom field, rename, add, reorder or remove its options, change its default, task types or whether it is required, or move it; saved queries keep up with renames.

Input: `CustomFieldUpdateInput`. Output: `CustomFieldChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `field.delete`

Delete a custom field with its values on every task; saved queries lose their conditions on it. Can't be undone.

Input: `CustomFieldDeleteInput`. Output: `CustomFieldChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.search`

List the tasks matching a query (is:open due<+7d label:bug sort:due), a page at a time, with totals of estimates and logged time.

Input: `TaskSearchInput`. Output: `TaskSearchResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.get`

One to 20 tasks by key, with their fields, description, labels and version; subtasks, links, comments and files on request.

Input: `TaskGetInput`. Output: `TaskList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.context`

Everything needed to work on one task, in one read within a size: the task with its checklist, fields, sprint and version, its parents, subtasks and links, the recent comments and changes, the status rules, the project's agent brief, the wiki pages it links to, and waiting proposals; says what was trimmed.

Input: `TaskContextInput`. Output: `TaskContext`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.create`

Create a task from a title alone or with its fields; it gets the project's next key.

Input: `TaskCreateInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.update`

Change a task's title, description (whole, with a base revision, or by targeted edits), type, priority, labels, parent, dates, estimate or progress.

Input: `TaskUpdateInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.move`

Move a task to another status or place in its column, or to another project (new key; the old one forwards); closing it can close its duplicates too.

Input: `TaskMoveInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.move_check`

What moving tasks to another project would do: their new keys, and which of their statuses, types and labels the target project has no match for.

Input: `TaskMoveCheckInput`. Output: `MoveCheck`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.delete`

Move tasks to the trash, each with its subtasks; they can be restored from there.

Input: `TaskDeleteInput`. Output: `TrashChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.bulk_update`

Make the same change to many tasks chosen by key or query (status, type, priority, labels, parent, dates set or shifted, estimate, custom fields, project), previewed first, as one change for Undo and revert.

Input: `BulkUpdateInput`. Output: `BulkResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.reorder_subtask`

Move a subtask to another place among its parent's subtasks (before or after another one, first or last); returns the parent with its subtasks in the new order.

Input: `SubtaskReorderInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.resolve_conflict`

Resolve a conflict copy of a task's description: keep the description, use the copy, or save a combined text.

Input: `TaskResolveInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `checklist.update`

Tick, clear, add or remove checklist items in a task's description, a comment or a wiki page, by number plus expected text.

Input: `ChecklistUpdateInput`. Output: `ChecklistChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.duplicate`

Copy a task with its subtasks (in order), labels, checklist and files; the copy is linked as a clone.

Input: `TaskDuplicateInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.claim`

Claim a task for your agent session for a while, so other agents leave it alone; moves it into progress.

Input: `TaskClaimInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.release`

Give up a claim on a task, optionally moving it and adding a comment.

Input: `TaskReleaseInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.start`

Start work on a task in one step: move it to the first in-progress status and start the timer on it; an agent claims it instead of starting the timer.

Input: `TaskStartInput`. Output: `TaskStarted`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.finish`

Finish work on a task in one step: stop its timer (not for an agent) and move it to a done status, or the status given.

Input: `TaskFinishInput`. Output: `TaskFinished`. Schemas: [catalog.schema.json](catalog.schema.json).

## `relation.add`

Link two tasks (blocks, with an optional lag in days; relates, duplicates, clones; or make one a subtask of the other).

Input: `RelationInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `relation.remove`

Remove a link between two tasks, or a subtask from its parent.

Input: `RelationInput`. Output: `TaskChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `recurrence.set`

Make a task recurring, change its rule, or (`update_details`) make its current details those of the occurrences to come.

Input: `RecurrenceSetInput`. Output: `RecurrenceChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `recurrence.clear`

Stop a task repeating: it stays, and no more occurrences are made.

Input: `RecurrenceTaskInput`. Output: `RecurrenceChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `recurrence.skip`

Pass over a recurring task's current occurrence: its dates move to the next date of the rule.

Input: `RecurrenceTaskInput`. Output: `RecurrenceChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `recurrence.preview`

Read a recurrence rule, in words or by fields, and list its next dates.

Input: `RulePreviewInput`. Output: `RecurrencePreview`. Schemas: [catalog.schema.json](catalog.schema.json).

## `recurrence.run`

Make the occurrences of series that are made ahead whose day has come; the app does this by itself.

Input: `RecurrenceRunInput`. Output: `RecurrenceRun`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Housekeeping that the app and the command line run on a schedule; agents' changes already make occurrences as tasks close.

## `template.list`

The project templates and the task templates of a project or of every project.

Input: `TemplateListInput`. Output: `TemplateList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `template.get`

One template with its content.

Input: `TemplateRef`. Output: `Template`. Schemas: [catalog.schema.json](catalog.schema.json).

## `template.create`

Make a task template (from a task, or given) or a project template (from a project, or given).

Input: `TemplateCreateInput`. Output: `TemplateChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `template.update`

Change a template's name, description or content.

Input: `TemplateUpdateInput`. Output: `TemplateChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `template.delete`

Delete a template; it can be brought back with revert. What was made from it stays.

Input: `TemplateRef`. Output: `TemplateChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `template.apply`

Use a template: a task template makes a task with its subtasks; a project template makes a project with its set-up, pages and tasks.

Input: `TemplateApplyInput`. Output: `TemplateApplied`. Schemas: [catalog.schema.json](catalog.schema.json).

## `description.history`

List the revisions of a task's or project's description, newest first, conflict copies included.

Input: `DescriptionHistoryInput`. Output: `RevisionList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `description.revision`

One description revision with its text, and the differences from another revision on request.

Input: `DescriptionRevisionInput`. Output: `RevisionDetail`. Schemas: [catalog.schema.json](catalog.schema.json).

## `markdown.render`

Render descriptions, comments or editor text to the reader's sanitized HTML, with numbered checkboxes and linked task keys.

Input: `RenderInput`. Output: `RenderOutput`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It produces HTML for the app's reader; agents and the command line read the Markdown itself.

## `comment.list`

A task's comments, oldest first, optionally with their earlier texts.

Input: `CommentListInput`. Output: `CommentList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `comment.add`

Add a Markdown comment to a task, optionally answering another.

Input: `CommentAddInput`. Output: `CommentChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `comment.update`

Change a comment's text; the earlier text is kept and can be viewed.

Input: `CommentUpdateInput`. Output: `CommentChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `comment.delete`

Move a comment to the trash.

Input: `CommentRef`. Output: `CommentChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `draft.get`

The person's unsaved text of one editor (a description, a comment, a new comment or a wiki page), kept from earlier.

Input: `DraftRef`. Output: `DraftOutput`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: A draft is the person's own unsaved text in an editor of the app, not the workspace's data; agents and scripts save text through the operations that change it.

## `draft.list`

The person's kept drafts, most recently saved first; or only those about one task.

Input: `DraftListInput`. Output: `DraftList`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: A draft is the person's own unsaved text in an editor of the app, not the workspace's data; agents and scripts save text through the operations that change it.

## `draft.save`

Keep the unsaved text of an editor, replacing the person's earlier draft of it. Drafts are not history and expire after 30 days.

Input: `DraftSaveInput`. Output: `DraftOutput`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: A draft is the person's own unsaved text in an editor of the app, not the workspace's data; agents and scripts save text through the operations that change it.

## `draft.discard`

Forget the person's unsaved text of an editor.

Input: `DraftRef`. Output: `DraftDiscarded`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: A draft is the person's own unsaved text in an editor of the app, not the workspace's data; agents and scripts save text through the operations that change it.

## `time.log`

Log time on a task: a duration, the day of the work (default today), a note and a kind of work.

Input: `TimeLogInput`. Output: `TimeEntryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `time.update`

Change a time entry's duration, day, note or kind of work.

Input: `TimeUpdateInput`. Output: `TimeEntryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `time.delete`

Move a time entry to the trash.

Input: `TimeEntryRef`. Output: `TimeEntryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `time.report`

Logged time over a range of days, grouped by day, week, month, task, project, person or kind of work, with totals in the workspace's units and optional CSV.

Input: `TimeReportInput`. Output: `TimeReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `work_kind.list`

The workspace's kinds of work for logged time (Development, Design, Meeting…), by name, with how many entries use each.

Input: `WorkKindListInput`. Output: `WorkKindList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `work_kind.create`

Add a kind of work that time entries can be marked with.

Input: `WorkKindCreateInput`. Output: `WorkKindChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `work_kind.update`

Rename a kind of work, or archive it so it is no longer offered while its entries keep it.

Input: `WorkKindUpdateInput`. Output: `WorkKindChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `work_kind.delete`

Delete a kind of work that no time entry names; archive one that is in use.

Input: `WorkKindDeleteInput`. Output: `WorkKindChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.created_closed`

Tasks created against tasks closed and reopened per day, week or month, with the open tasks at the end of each period; from the history, with optional CSV.

Input: `FlowReportInput`. Output: `CreatedClosedReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.cumulative_flow`

How many tasks were in each status (or category) at the end of each day, week or month; from the history, with optional CSV.

Input: `FlowReportInput`. Output: `CumulativeFlowReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.cycle_time`

Cycle time (first move into progress to the last close) and lead time (creation to the last close) of the tasks closed over a range of days, with percentiles per period; optional task list and CSV.

Input: `FlowReportInput`. Output: `CycleTimeReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.velocity`

The velocity of a project's completed sprints: the work each took on at its start against the work it completed, in tasks, estimated hours or a number field, with the average of the last three and the work planned for the sprints to come.

Input: `VelocityInput`. Output: `VelocityReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.burnup`

A burn-up of a version or a sprint: the work planned for it and the part completed at the end of each day, from the history, with a forecast of when the two meet.

Input: `BurnupInput`. Output: `BurnupReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.estimates`

Estimate accuracy: for tasks closed over a range of days with an estimate and logged time, the median ratio of spent to estimated time, the share within 20 %, and the outliers, overall and by type, label, project, kind of work or month.

Input: `EstimatesInput`. Output: `EstimatesReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `report.workload`

The workload per week: the remaining estimated work of open tasks, spread over the working days from their start to their due date, against the capacity of each week (hours per day on its working days), with the weeks over capacity, the tasks in each week, and the unscheduled and overdue work apart.

Input: `WorkloadInput`. Output: `WorkloadReport`. Schemas: [catalog.schema.json](catalog.schema.json).

## `timer.get`

The workspace's timer: its task, whether it runs and the time so far.

Input: `TimerGetInput`. Output: `TimerStatus`. Schemas: [catalog.schema.json](catalog.schema.json).

## `timer.start`

Start the timer on a task, or start the paused timer again; a timer on another task is stopped and its time logged.

Input: `TimerStartInput`. Output: `TimerChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `timer.pause`

Pause the running timer; it keeps its time.

Input: `TimerPauseInput`. Output: `TimerChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `timer.stop`

Stop the timer and log its time as an entry on its task.

Input: `TimerStopInput`. Output: `TimerChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `reminder.set`

Set a task's personal reminder: a moment, or a number of days before its due date.

Input: `ReminderSetInput`. Output: `ReminderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `reminder.clear`

Remove a task's personal reminder.

Input: `ReminderClearInput`. Output: `ReminderChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `reminder.due`

The reminders, deadline alerts and timer reminders that are due and not acknowledged, with those missed marked, and when the next one comes.

Input: `ReminderDueInput`. Output: `DueReminders`. Schemas: [catalog.schema.json](catalog.schema.json).

## `reminder.acknowledge`

Acknowledge reminders that were shown, so they don't come due again.

Input: `ReminderAckInput`. Output: `ReminderAcknowledged`. Schemas: [catalog.schema.json](catalog.schema.json).

## `today.get`

What needs attention today across projects: overdue tasks, tasks due today, tasks in progress, today's reminders, agents' claims, recent changes and the timer, with counts for the sidebar.

Input: `TodayInput`. Output: `Today`. Schemas: [catalog.schema.json](catalog.schema.json).

## `digest.get`

What changed without the person since a moment (by default since they last looked): agent sessions with their changes and tasks, automation rules with their runs and failures, reminders and tasks that came due, and changes through the command line (for an agent, also the person's changes in the app), with counts.

Input: `DigestInput`. Output: `Digest`. Schemas: [catalog.schema.json](catalog.schema.json).

## `digest.dismiss`

Mark the digest as seen up to a moment, so that the next one starts there.

Input: `DigestDismissInput`. Output: `DigestDismissed`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It moves the person's own marker of what they have seen; an agent that moved it would hide its changes from the person.

## `board.get`

A project's board as the person sees it: columns in the personal order with hidden ones flagged, WIP state, compact cards and the swimlanes with their counts.

Input: `BoardGetInput`. Output: `Board`. Schemas: [catalog.schema.json](catalog.schema.json).

## `board.get_across`

The open work of every active project on one board: a column for each status category (to do, in progress, recently done), cards with their project and real status, filtered by a query or a folder, in swimlanes by project by default.

Input: `BoardAcrossInput`. Output: `BoardAcross`. Schemas: [catalog.schema.json](catalog.schema.json).

## `layout.get`

The person's layout of a project's board: column order, hidden and collapsed columns, sort modes, card fields, card colours, covers and swimlanes.

Input: `LayoutGetInput`. Output: `LayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `layout.update`

Hide, show, collapse or reorder board columns, set sort modes, card fields, card colours (by type, priority, label or ordered query rules), covers, swimlanes and older closed cards, or reset to the project's layout.

Input: `LayoutUpdateInput`. Output: `LayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `view.list`

The saved views of a project or of the whole workspace: name, query, columns, order, grouping, totals and which is the default.

Input: `ViewListInput`. Output: `ViewList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `view.create`

Save a query as a named view of a project or of the whole workspace, with its columns, order, grouping and totals.

Input: `ViewCreateInput`. Output: `ViewChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `view.update`

Rename a saved view, change its query, columns, order, grouping or totals, or make it the default.

Input: `ViewUpdateInput`. Output: `ViewChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `view.delete`

Delete a saved view; it can be brought back with revert.

Input: `ViewDeleteInput`. Output: `ViewChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.list`

The dashboards of the whole workspace or of a project, with their widgets and settings.

Input: `DashboardListInput`. Output: `DashboardList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.show`

One dashboard with what each of its widgets shows now: counts, tasks, report figures, burndown, versions, changes, failed automation runs and notes.

Input: `DashboardRef`. Output: `DashboardShow`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.widget`

What one widget of a dashboard shows now.

Input: `DashboardWidgetInput`. Output: `WidgetValue`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.create`

Make a dashboard for the whole workspace or pinned to a project, empty, with the starter widgets or with the widgets given.

Input: `DashboardCreateInput`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.update`

Rename a dashboard or change its description.

Input: `DashboardUpdateInput`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.delete`

Delete a dashboard; it can be brought back with revert.

Input: `DashboardRef`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.add_widget`

Add a widget to a dashboard, at the end or at a given place.

Input: `DashboardAddWidgetInput`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.update_widget`

Change a widget's title or settings, make it wider or narrower, or move it to another place in the grid.

Input: `DashboardUpdateWidgetInput`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `dashboard.remove_widget`

Remove a widget from a dashboard.

Input: `DashboardRemoveWidgetInput`. Output: `DashboardChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `list.layout.get`

The person's layout of a project's list, or of the whole workspace's: column order and widths, and the folded groups.

Input: `ListLayoutGetInput`. Output: `ListLayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It holds how the person's own list screen looks (the order and widths of its columns), not the workspace's data; agents and scripts choose columns in saved views.

## `list.layout.update`

Reorder the columns of a list, change their widths, fold or unfold its groups, or go back to the default layout.

Input: `ListLayoutUpdateInput`. Output: `ListLayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It changes how the person's own list screen looks (the order and widths of its columns), not the workspace's data; agents and scripts choose columns in saved views.

## `query.parse`

Read a task query for the query field: highlighted pieces, the chips of the condition builder, the normal form and the first mistake with its place.

Input: `QueryParseInput`. Output: `ParsedQuery`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It serves the app's query field as the person types; agents and scripts run queries with task.search, which reports the same mistakes.

## `date.parse`

Read a date typed in words (fri, next mon, in 3d, +3d, dec 1, end of month, 2026-12-31) as the day it means, the way every date field reads it. Words that are no date fail with message date-invalid.

Input: `DateParseInput`. Output: `ParsedDate`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It shows the app's date fields which day the words mean while they are typed; agents and scripts pass the same words to the date fields themselves, which read them the same way.

## `schedule.get`

The schedule of a project, several projects, a folder or a query for the Gantt chart: dated tasks as a tree with summary ranges for parents, milestones, the tasks without dates, blocks links as finish-to-start dependencies, problems such as a task starting before its blocker ends, each task's slack on the critical path, and its slip against a baseline.

Input: `ScheduleInput`. Output: `Schedule`. Schemas: [catalog.schema.json](catalog.schema.json).

## `schedule.preview_move`

The tasks that "also move dependents" would move, and their new dates, if a task got the given dates; nothing is changed.

Input: `SchedulePreviewInput`. Output: `SchedulePreview`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It previews a drag in the Gantt chart while the pointer moves; agents and scripts change dates with update_task and move_dependents, whose answer lists the tasks that moved.

## `gantt.layout.get`

The person's layout of a project's Gantt chart: zoom level, table and column widths, grouping, and whether moving a task also moves its dependents.

Input: `GanttLayoutGetInput`. Output: `GanttLayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It holds how the person's own Gantt chart looks, not the workspace's data; agents and scripts read the schedule itself.

## `gantt.layout.update`

Change the zoom level, table or column widths, grouping or the "also move dependents" switch of a project's Gantt chart, or go back to the default layout.

Input: `GanttLayoutUpdateInput`. Output: `GanttLayoutChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It changes how the person's own Gantt chart looks, not the workspace's data; agents and scripts read the schedule itself.

## `baseline.list`

A project's schedule baselines, newest first: each one's name, how many tasks it holds, and who saved it when.

Input: `BaselineListInput`. Output: `BaselineList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `baseline.create`

Save a project's current plan as a named baseline: every dated task's start and due date. Compare with it through the schedule's baseline and the query field slip.

Input: `BaselineCreateInput`. Output: `BaselineChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `baseline.rename`

Rename a baseline of a project.

Input: `BaselineRenameInput`. Output: `BaselineChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `baseline.delete`

Delete a baseline of a project; the tasks stay as they are. Revert brings it back.

Input: `BaselineRef`. Output: `BaselineChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `workdays.get`

The working days of the week and the holidays of the workspace, or of a project (its own working days, or the workspace's, and its holidays with the workspace's), and whether the project schedules automatically.

Input: `WorkCalendarInput`. Output: `WorkCalendar`. Schemas: [catalog.schema.json](catalog.schema.json).

## `holiday.add`

Add a holiday, a day off, to the workspace's calendar or to a project's.

Input: `HolidayAddInput`. Output: `HolidayChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `holiday.delete`

Remove a holiday from the workspace's calendar or from a project's. Revert brings it back.

Input: `HolidayDeleteInput`. Output: `HolidayChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `holiday.import`

Add the days of the events in a local iCalendar (.ics) file as holidays of the workspace or of a project, without the network; days that are holidays already are left alone.

Input: `HolidayImportInput`. Output: `HolidayChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `schedule.reschedule`

Move a project's tasks so that each begins after its blockers end, plus the link's lag, on working days, keeping their lengths in working days; a task scheduled by hand that would have to move refuses the whole change. With dry_run, only say what would move.

Input: `RescheduleInput`. Output: `RescheduleResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `git.get`

A project's git setting: the local repositories linked to it, with their web home and last scan, and its branch name template.

Input: `GitGetInput`. Output: `GitSettings`. Schemas: [catalog.schema.json](catalog.schema.json).

## `git.repo_add`

Link a git repository on this computer to a project, so its commits that mention tasks are shown with them.

Input: `RepositoryAddInput`. Output: `RepositoryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Which folders of this computer are read is the person's choice: agents work in checkouts of their own and must not point the app at others.

## `git.repo_update`

Change a linked repository's folder or its web home (Forgejo, Gitea, GitLab or GitHub, and its address).

Input: `RepositoryUpdateInput`. Output: `RepositoryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Which folders of this computer are read is the person's choice: agents work in checkouts of their own and must not point the app at others.

## `git.repo_remove`

Unlink a repository from a project; the commits read from it are forgotten. The repository itself is not touched.

Input: `RepositoryRef`. Output: `RepositoryChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Which folders of this computer are read is the person's choice: agents work in checkouts of their own and must not point the app at others.

## `git.branch_template`

Set the template of a project's branch names, such as {type}/{key}-{slug}; without one, the default.

Input: `BranchTemplateInput`. Output: `GitSettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Which folders of this computer are read is the person's choice: agents work in checkouts of their own and must not point the app at others.

## `git.scan`

Read the linked repositories' new commits on every local branch and keep those that mention tasks. Runs git locally; nothing is fetched.

Input: `GitScanInput`. Output: `GitScan`. Schemas: [catalog.schema.json](catalog.schema.json).

## `git.commits`

A task's commits from the linked repositories, newest first, and its branches, with links when a repository has a web home.

Input: `GitCommitsInput`. Output: `TaskCommits`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.list`

A project's wiki pages as a tree: titles, slugs, nesting and when each changed.

Input: `WikiListInput`. Output: `WikiTree`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.search`

Find wiki pages by title, heading or text, for example to link one; `Page#Heading` lists a page's headings.

Input: `WikiSearchInput`. Output: `WikiSearchResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.get`

One wiki page with its text, revision, headings, place in the tree and, on request, what links to it; or an older revision of it.

Input: `WikiGetInput`. Output: `WikiPage`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.create`

Create a wiki page with a title unique in its project, optionally inside another page and with its text or a template's.

Input: `WikiCreateInput`. Output: `WikiChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.update`

Change a wiki page: its text (whole, with a base revision, or by targeted edits), title, parent or place, whether it is the home page or a template; or resolve a conflict copy.

Input: `WikiUpdateInput`. Output: `WikiChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.move`

Move a wiki page, with the pages inside it, into another parent page or to the top, and to a place among its siblings; refuses moves into itself; links to it keep working.

Input: `WikiMoveInput`. Output: `WikiChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.delete`

Move a wiki page, with the pages inside it, to the trash; links to it stop resolving until it is restored.

Input: `WikiDeleteInput`. Output: `TrashChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.history`

List the revisions of a wiki page, newest first, conflict copies included; read one with wiki.get and its revision.

Input: `WikiHistoryInput`. Output: `RevisionList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.export`

Export a wiki page, optionally with the pages inside it, or a project's whole wiki, as Markdown files or web pages with their attachments, in a .zip file or a folder; links between the exported pages and to the attachments become relative links.

Input: `WikiExportInput`. Output: `WikiExportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.import`

Import a folder of Markdown files as wiki pages: sub-folders become pages inside pages, relative links between the files and `[[…]]` links become wiki links, and linked images and files are attached to their pages; one change that Undo takes back.

Input: `WikiImportInput`. Output: `WikiImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.related_tasks`

The tasks connected to a wiki page, in three groups: those whose description or comments link to it, those its text names by key, and those its {{tasks}} macros list; closed tasks are counted, and listed on request.

Input: `WikiRelatedInput`. Output: `WikiRelatedTasks`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.templates`

The templates a new wiki page of a project can start from, with their text: the project's pages marked as templates, then the templates that come with the program (meeting notes, decision, runbook, retro).

Input: `WikiTemplatesInput`. Output: `WikiTemplateList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.mirror.get`

Where a project's wiki is mirrored as Markdown files and how it stands: two-way or not, the last time it was in step, conflicts and files deleted outside.

Input: `WikiMirrorRef`. Output: `WikiMirror`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The folder is on the person's computer, outside the workspace and outside the folders agents may use: only the person chooses it and starts writing or reading it.

## `wiki.mirror.update`

Mirror a project's wiki to a folder of Markdown files, one per page with front matter, the tree as sub-folders and links as relative links; two-way, edits to the files come back as page revisions. Writes the folder at once.

Input: `WikiMirrorInput`. Output: `WikiSyncResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The folder is on the person's computer, outside the workspace and outside the folders agents may use: only the person chooses it and starts writing or reading it.

## `wiki.mirror.remove`

Stop mirroring a project's wiki; the files written so far stay in the folder.

Input: `WikiMirrorRef`. Output: `WikiMirror`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The folder is on the person's computer, outside the workspace and outside the folders agents may use: only the person chooses it and starts writing or reading it.

## `wiki.sync`

Bring a project's mirrored folder in step now: two-way, read the edited, new and deleted files first; then write the pages that changed. For scripts and hooks; the app does it on its own.

Input: `WikiSyncInput`. Output: `WikiSyncResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The folder is on the person's computer, outside the workspace and outside the folders agents may use: only the person chooses it and starts writing or reading it.

## `wiki.backlinks`

The wiki pages, task descriptions and comments that link to a wiki page, by its title, slug, an old slug or its ID.

Input: `WikiLinksInput`. Output: `BacklinkList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `wiki.references`

The pages and tasks a wiki page's text links to, in order, each resolved now; links that find nothing are marked.

Input: `WikiLinksInput`. Output: `ReferenceList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.backlinks`

The wiki pages, other tasks' descriptions and comments that mention a task by its key (current or old).

Input: `TaskLinksInput`. Output: `BacklinkList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `task.references`

The pages and tasks a task's description and comments link to, in order, each resolved now; links that find nothing are marked.

Input: `TaskLinksInput`. Output: `ReferenceList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.get`

An attached file's name, type, size and owner.

Input: `FileRef`. Output: `Attachment`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.read`

An attached file's content: text for text files, Base64 for images, otherwise only its details.

Input: `FileReadInput`. Output: `FileContent`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.thumbnail`

A small PNG of an attached PNG, JPEG, GIF or WebP image, at most 256 pixels wide and high, from the workspace's cache; made when the image is attached, and again when the cache has lost it.

Input: `FileRef`. Output: `Thumbnail`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It gives a path in the workspace's cache, which the app serves to its pages; agents and the command line read images with file.read.

## `file.attach`

Attach a local file, or Base64 data with a name, to a task, a comment or a wiki page.

Input: `FileAttachInput`. Output: `FileChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.delete`

Move an attached file to the trash.

Input: `FileRef`. Output: `FileChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.cover`

Choose the PNG, JPEG, GIF or WebP image attached to a task that its board card shows as its cover, or choose none; boards show covers when their layout's covers setting is on.

Input: `FileCoverInput`. Output: `FileCoverChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.versions`

An attached file's versions outside the trash, newest first: number, size, type, who uploaded each and when.

Input: `FileRef`. Output: `FileVersions`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.upload_version`

Upload a new version of an attached file, from a local file or Base64 data; the earlier versions are kept, the oldest beyond the workspace's file_versions_max go to the trash, and content the same as the current version changes nothing.

Input: `FileUploadVersionInput`. Output: `FileVersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.restore_version`

Make an earlier version of an attached file current again, as a new version: no version is lost.

Input: `FileVersionRef`. Output: `FileVersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.delete_version`

Delete one earlier version of an attached file for good, with its content when nothing else uses it. The current version can't be deleted. Can't be undone.

Input: `FileVersionRef`. Output: `FileVersionChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `file.index_status`

How far reading the text inside attached files for search has come: files in use, read, waiting, with text and skipped.

Input: `FileIndexInput`. Output: `FileIndexStatus`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Upkeep of the search index, shown in the app's preferences; agents search the text with search.query.

## `file.reindex`

Read the text inside every attached file again, in the background, keeping the text found so far until each file is read.

Input: `FileIndexInput`. Output: `FileIndexStatus`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Upkeep of the search index, started from the app's preferences; it changes no data of the workspace.

## `agent.sessions`

List agent sessions, newest first, with their client, profile, times and counts of reads, writes and reads refused by the read limits.

Input: `AgentSessionsInput`. Output: `AgentSessionList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `agent.policy.update`

Set the most an agent may do, whatever profile it asks for, whether agents may ask the person to allow one change beyond it, and which of their changes wait for the person's approval.

Input: `AgentPolicyPatch`. Output: `SettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It sets the rights of agents; an agent that could call it would raise its own rights beyond what the person allowed.

## `agent.limits.update`

Change the limits on agent sessions: changes a minute, new tasks a day, items moved to the trash per call and per hour, and reads (at once, a minute, megabytes a minute). Each is a number or no limit.

Input: `AgentLimitsPatch`. Output: `SettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It sets how much agents may do; an agent that could call it would raise its own limits beyond what the person allowed.

## `proposal.list`

List changes agents proposed, newest first, with their status, a preview of what each changes, the fields changed since and the person's decision. An agent sees its own.

Input: `ProposalListInput`. Output: `ProposalList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `proposal.get`

One proposed change: what it runs, its preview, the fields changed since and the decision.

Input: `ProposalGetInput`. Output: `Proposal`. Schemas: [catalog.schema.json](catalog.schema.json).

## `proposal.approve`

Approve proposed changes, by ID or every waiting one of an agent session: each runs as the agent, and history records that the person approved it.

Input: `ProposalApproveInput`. Output: `ProposalApproveResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The person decides on what agents propose; an agent that could call it would approve its own changes.

## `proposal.reject`

Reject proposed changes, by ID or every waiting one of an agent session, with a reason the agent can read.

Input: `ProposalRejectInput`. Output: `ProposalRejectResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: The person decides on what agents propose; an agent that could call it would decide on proposals instead of the person.

## `rules.update`

Change a project's status rules (fields set, cleared or required when a task enters a status, fields read-only in it, the timer and claims) and its rules for agents (statuses they may not move tasks into, fields they may not change).

Input: `RulesUpdateInput`. Output: `ProjectChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: It sets what agents may do; an agent that could call it would lift the rules the person set for agents.

## `automation.list`

The automation rules of a project and of the workspace, each with its trigger, condition, actions and latest run.

Input: `AutomationListInput`. Output: `AutomationList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.get`

One automation rule with its last runs.

Input: `AutomationRef`. Output: `AutomationRule`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.create`

Make an automation rule: when a trigger happens to a task that matches a query, set fields, change labels, move it, comment, create a subtask or linked task, or leave a notification.

Input: `AutomationCreateInput`. Output: `AutomationChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.update`

Change an automation rule: its name, trigger, condition or actions, or switch it on or off.

Input: `AutomationUpdateInput`. Output: `AutomationChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.delete`

Delete an automation rule; revert brings it back.

Input: `AutomationRef`. Output: `AutomationChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.runs`

The run log of automation rules, newest first: what set each run off, the task, the changes and any error.

Input: `AutomationRunsInput`. Output: `AutomationRunList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.test`

A dry run of an automation rule, saved or not, against one task: whether it matches and the changes the actions would make. Nothing is changed.

Input: `AutomationTestInput`. Output: `AutomationTestResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `automation.run`

Run the scheduled and due date automation rules whose time has come; the app does this by itself.

Input: `AutomationRunInput`. Output: `AutomationTick`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Housekeeping that the app runs on its own schedule; agents' changes already set rules off as they happen.

## `history.feed`

The activity log, newest first: who changed what, when and through which program; optionally the agent sessions.

Input: `ActivityQuery`. Output: `ActivityPage`. Schemas: [catalog.schema.json](catalog.schema.json).

## `history.revert`

Revert history groups or everything an agent session changed. Groups that something changed since are skipped and listed.

Input: `RevertInput`. Output: `RevertResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `history.undo`

Undo the last change made in this run of the app.

Input: `UndoInput`. Output: `UndoResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Undo walks the app's own stack of changes made in this run; agents and the command line revert named groups instead.

## `history.redo`

Redo the change the last Undo took back.

Input: `UndoInput`. Output: `UndoResult`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: Redo walks the app's own stack of changes made in this run; agents and the command line revert named groups instead.

## `trash.list`

The trash: deleted items with what went with them, who deleted them and when they will be purged, newest first.

Input: `TrashListInput`. Output: `TrashList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `trash.restore`

Bring items back out of the trash, with everything that was deleted with them.

Input: `TrashRestoreInput`. Output: `TrashChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `trash.purge`

Delete items in the trash for good, and their text from the history. Can't be undone.

Input: `TrashPurgeInput`. Output: `TrashChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `backup.create`

Make a backup of the workspace now: a checked copy of the database and its stored files.

Input: `BackupCreateInput`. Output: `Backup`. Schemas: [catalog.schema.json](catalog.schema.json).

## `backup.list`

The workspace's backups, newest first, with their kind and size.

Input: `BackupListInput`. Output: `BackupList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `backup.verify`

Check a backup: the database copy's integrity and every stored file it needs.

Input: `BackupRef`. Output: `BackupCheck`. Schemas: [catalog.schema.json](catalog.schema.json).

## `backup.restore`

Replace the workspace with a backup, after backing up the current state. Other programs with the workspace open must restart.

Input: `BackupRef`. Output: `BackupRestored`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: it replaces the whole workspace, including every agent's own work, so only the person may do it

## `backup.delete`

Delete a backup and the stored files only it used.

Input: `BackupRef`. Output: `BackupDeleted`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: backups are the person's safety net outside the workspace, so agents never remove them

## `backup.folder.update`

Move the backup folder to another place, or back to the default; backups already made stay where they are.

Input: `BackupFolderPatch`. Output: `SettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: it decides where copies of all the person's data are written, so only the person may set it, in the app

## `backup.schedule.update`

Change when automatic backups are made and how many are kept, or go back to the default.

Input: `BackupSchedulePatch`. Output: `SettingsChange`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: it decides when copies of all the person's data are written and how long they are kept, so only the person may set it, in the app

## `backup.run`

Make the automatic backup into the backup folder now, or only when the schedule says one is due; the result appears in the activity.

Input: `BackupRunInput`. Output: `BackupRun`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: it runs the person's backup schedule from their own timer, writing to the folder they chose, so it is for the app and the command line only

## `transfer.export`

Export projects, or the whole workspace, to an archive of JSON and Markdown files with the attachments.

Input: `ExportInput`. Output: `ExportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import`

Import an archive as new projects; checks it completely first and never changes existing data.

Input: `ImportInput`. Output: `ImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import_csv`

Import tasks from a CSV file into a project, with a column mapping or a preset (Jira and Redmine exports are built in); a dry run reports every row's outcome, and the import is one change that Undo takes back. Status rules hold for each task as for task.create; repeating tasks are not imported.

Input: `CsvImportInput`. Output: `CsvImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `csv_preset.list`

List the CSV import presets: the built-in ones for Jira and Redmine, and the workspace's own.

Input: `CsvPresetListInput`. Output: `CsvPresetList`. Schemas: [catalog.schema.json](catalog.schema.json).

## `csv_preset.save`

Save a CSV import mapping as a preset of the workspace, replacing one with the same name.

Input: `CsvPresetSaveInput`. Output: `CsvPresetChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `csv_preset.delete`

Delete a CSV import preset of the workspace.

Input: `CsvPresetDeleteInput`. Output: `CsvPresetChange`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import_trello`

Import a Trello board from its JSON export (Menu, Print and export, Export as JSON): lists become statuses, cards tasks with their labels, checklists, comments and dates; attachments become links. A dry run reports every card's outcome; the import is one change that Undo takes back. The file is read offline.

Input: `ToolImportInput`. Output: `ToolImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import_todoist`

Import Todoist projects from a backup (the .zip of Settings, Backups) or one project's .csv export: sections become statuses or labels, tasks keep their nesting, priorities, labels, dates, repeats and notes. A dry run lists dates and repeats it couldn't read; the import is one change that Undo takes back.

Input: `ToolImportInput`. Output: `ToolImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import_github`

Import a repository's issues from the JSON file `gh issue list --json` writes: labels, milestones as versions, comments, dates and a "GitHub #" field. Importing the file again updates the tasks it made instead of making new ones. The file is read offline; the import is one change that Undo takes back.

Input: `ToolImportInput`. Output: `ToolImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `transfer.import_markdown`

Import tasks from Markdown notes (a file, a folder of them, or pasted text): checklist items and outline items become tasks, nesting subtasks, #tags labels, headings labels or statuses, and due dates, priorities and repeats as Obsidian's Tasks plugin writes them are read. A dry run shows the tree; the import is one change that Undo takes back.

Input: `ToolImportInput`. Output: `ToolImportResult`. Schemas: [catalog.schema.json](catalog.schema.json).

## `calendar.export`

The dates of the tasks a query finds as iCalendar text, for a calendar program or a script.

Input: `CalendarExportInput`. Output: `CalendarExport`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: the text is meant for calendar programs and the person's own scripts; agents read the same dates with search_tasks

## `calendar.feed.list`

The caller's calendar feeds, with each one's file and when it was last written.

Input: `CalendarFeedListInput`. Output: `CalendarFeedList`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: a feed writes the person's tasks to a file in a folder they chose, outside the workspace, so only the person sets one up, in the app

## `calendar.feed.save`

Make a calendar feed, or change one: a query whose tasks' dates are written to an .ics file a calendar program subscribes to.

Input: `CalendarFeedSaveInput`. Output: `CalendarFeedOutput`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: a feed writes the person's tasks to a file in a folder they chose, outside the workspace, so only the person sets one up, in the app

## `calendar.feed.delete`

Delete a calendar feed and the file it wrote.

Input: `CalendarFeedRef`. Output: `CalendarFeedDeleted`. Schemas: [catalog.schema.json](catalog.schema.json).

Not available to agents: a feed writes the person's tasks to a file in a folder they chose, outside the workspace, so only the person sets one up, in the app
