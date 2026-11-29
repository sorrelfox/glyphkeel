// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { FileInput, FolderOpen } from "lucide-react";
import { useEffect, useEffectEvent, useRef, useState } from "react";
import { Button, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { Dialog } from "../../components/Dialog";
import { Segmented } from "../../components/Segmented";
import { Select, type SelectOption } from "../../components/Select";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { useProjects } from "../../data/board";
import { engineText, useCall } from "../../data/hooks";
import { skippedReason, useFailureToast } from "../../data/safety";
import { type Category, type HeadingsAs, type PriorityMarks, type SectionsAs, type ToolImportResult, type ToolItem } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { useDayFormat } from "../list/cells";
import { chooseToolFile, choosesFiles, importTool, type ImportSource, type ToolImportOp, type ToolImportRequest } from "../../ipc/transfer";
import styles from "./CsvImport.module.css";
import own from "./ToolImport.module.css";

/** The tools whose exports can be imported. */
export type ToolKind = "trello" | "todoist" | "github" | "markdown";
const KINDS: readonly ToolKind[] = ["trello", "todoist", "github", "markdown"];
const OPS: Readonly<Record<ToolKind, ToolImportOp>> = {
  trello: "transfer.import_trello",
  todoist: "transfer.import_todoist",
  github: "transfer.import_github",
  markdown: "transfer.import_markdown",
};
const CATEGORIES: readonly Category[] = ["todo", "in_progress", "done", "cancelled"];
/** The project choice that makes a new project. */
const NEW = "\u0000new";
/** How long the check waits after a change before it runs again. */
const RECHECK_MS = 250;
/** Items listed in the preview; the rest are counted. */
const ITEMS_SHOWN = 300;

/** What the person set: the parts of the import's input the dialog changes. */
export interface ToolSettings {
  kind: ToolKind;
  /** A project's key, or {@link NEW}. */
  project: string;
  newKey: string;
  keepDates: boolean;
  archived: boolean;
  members: boolean;
  pullRequests: boolean;
  sectionsAs: SectionsAs;
  headingsAs: HeadingsAs;
  priorities: PriorityMarks;
  writeBack: boolean;
  statuses: Readonly<Record<string, string>>;
  categories: Readonly<Record<string, Category>>;
}

/** The import's input for `settings`, with the pasted text when there is no file. */
export function toolRequestOf(settings: ToolSettings, text: string | null, dryRun: boolean): ToolImportRequest {
  const kind = settings.kind;
  const statuses = Object.fromEntries(Object.entries(settings.statuses).filter(([, to]) => to.trim() !== ""));
  return {
    ...(settings.project === NEW ? (settings.newKey.trim() === "" ? {} : { new_key: settings.newKey.trim().toUpperCase() }) : { project: settings.project }),
    ...(text === null ? {} : { text }),
    ...(Object.keys(statuses).length > 0 ? { statuses } : {}),
    ...(Object.keys(settings.categories).length > 0 ? { categories: { ...settings.categories } } : {}),
    ...(kind === "trello" ? { archived: settings.archived, members: settings.members } : {}),
    ...(kind === "todoist" ? { sections_as: settings.sectionsAs } : {}),
    ...(kind === "github" ? { pull_requests: settings.pullRequests } : {}),
    ...(kind === "markdown" ? { headings_as: settings.headingsAs, priorities: settings.priorities, write_back: settings.writeBack && text === null && !dryRun } : {}),
    keep_dates: settings.keepDates,
    dry_run: dryRun,
  };
}

/** Where the items come from: a chosen file or folder, or pasted Markdown. */
type Origin = { kind: "file"; source: ImportSource } | { kind: "text"; text: string };
type Step = { kind: "choose" } | { kind: "preview"; origin: Origin } | { kind: "importing"; origin: Origin };

/**
 * Import from another tool: a Trello board's JSON, a Todoist backup, a
 * repository's issues as the GitHub command line lists them, or Markdown
 * notes (a file, a folder, or pasted text). Choose the kind, the project
 * (or a new one) and the file; the dialog then shows what the import
 * makes: the statuses the file's lists or sections become (each can go to
 * another status, and a new one gets a category), the counts, and every
 * item as a tree with its problems. Each change checks again. The import
 * runs as one change; its toast offers Undo. Nothing is read from the
 * other tool's service: only the file.
 */
export function ToolImportDialog({ project: initialProject, onClose }: { project?: string | undefined; onClose: () => void }) {
  const t = useT();
  const { locale } = useLocale();
  const call = useCall();
  const toasts = useToasts();
  const fail = useFailureToast();
  const projects = useProjects();
  const active = (projects.data?.items ?? []).filter((one) => one.state === "active");
  const [step, setStep] = useState<Step>({ kind: "choose" });
  const [name, setName] = useState("");
  const [pasted, setPasted] = useState("");
  const [result, setResult] = useState<ToolImportResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [settings, setSettings] = useState<ToolSettings>({
    kind: "trello",
    project: initialProject ?? "",
    newKey: "",
    keepDates: true,
    archived: false,
    members: false,
    pullRequests: false,
    sectionsAs: "statuses",
    headingsAs: "labels",
    priorities: "none",
    writeBack: false,
    statuses: {},
    categories: {},
  });
  const project = settings.project !== "" ? settings.project : (active[0]?.key ?? NEW);
  const current = { ...settings, project };
  const origin = step.kind === "choose" ? null : step.origin;
  const text = origin?.kind === "text" ? origin.text : null;
  const source = origin?.kind === "file" ? origin.source : null;
  const op = OPS[settings.kind];
  const request = toolRequestOf(current, text, true);
  const requestKey = JSON.stringify(request);
  const latest = useRef(0);
  const number = (n: number) => new Intl.NumberFormat(locale).format(n);

  const answered = useEffectEvent((run: number, checked: ToolImportResult | null, error: unknown) => {
    if (latest.current !== run) {
      return;
    }
    setChecking(false);
    if (checked !== null) {
      setResult(checked);
      return;
    }
    fail(error);
    if (result === null) {
      setStep({ kind: "choose" });
    }
  });
  useEffect(() => {
    if (origin === null || step.kind !== "preview") {
      return;
    }
    const run = latest.current + 1;
    latest.current = run;
    const wanted = JSON.parse(requestKey) as ToolImportRequest;
    const timer = window.setTimeout(() => {
      setChecking(true);
      importTool(call, op, source, wanted).then(
        (checked) => {
          answered(run, checked, null);
        },
        (error: unknown) => {
          answered(run, null, error);
        },
      );
    }, RECHECK_MS);
    return () => {
      window.clearTimeout(timer);
    };
  }, [origin, source, requestKey, step.kind, call, op]);

  const change = (patch: Partial<ToolSettings>) => {
    setSettings((now) => ({ ...now, ...patch }));
  };
  const chooseFile = (folder: boolean) => {
    chooseToolFile(folder).then((chosen) => {
      if (chosen !== null) {
        setResult(null);
        setStep({ kind: "preview", origin: { kind: "file", source: chosen } });
      }
    }, fail);
  };
  const run = () => {
    if (step.kind !== "preview" || result === null) {
      return;
    }
    const chosen = step.origin;
    setStep({ kind: "importing", origin: chosen });
    importTool(call, op, chosen.kind === "file" ? chosen.source : null, toolRequestOf(current, chosen.kind === "text" ? chosen.text : null, false)).then(
      (imported) => {
        const group = imported.group;
        toasts.show({
          tone: "info",
          text: t("tools-imported", { count: imported.counts.created + imported.counts.updated, projects: imported.projects.join(", ") }),
          action:
            group === undefined
              ? undefined
              : {
                  label: t("toast-undo"),
                  run: () => {
                    call("history.revert", { groups: [group] }).then((reverted) => {
                      const skipped = reverted.skipped[0];
                      if (skipped) {
                        toasts.show({ tone: "error", text: t("history-not-reverted"), detail: skippedReason(t, skipped) });
                      }
                    }, fail);
                  },
                },
        });
        onClose();
      },
      (error: unknown) => {
        fail(error);
        setStep({ kind: "preview", origin: chosen });
      },
    );
  };

  const kindOptions: SelectOption<ToolKind>[] = KINDS.map((kind) => ({ id: kind, label: t(`tools-kind-${kind}`) }));
  const projectOptions: SelectOption<string>[] = [
    ...active.map((one) => ({ id: one.key, label: t("csv-project-option", { key: one.key, name: one.name }) })),
    { id: NEW, label: t("tools-new-project") },
  ];
  const categoryOptions: SelectOption<Category>[] = CATEGORIES.map((category) => ({ id: category, label: t(`tools-category-${category}`) }));
  const busy = step.kind === "importing";
  const counts = result?.counts;
  const canImport = step.kind === "preview" && result !== null && !checking && counts !== undefined && counts.created + counts.updated > 0;
  const fileProblems = result?.problems ?? [];
  const items = result?.items ?? [];
  const startOver = () => {
    setResult(null);
    setStep({ kind: "choose" });
  };

  return (
    <Dialog
      title={initialProject === undefined ? t("tools-title") : t("tools-title-into", { project: initialProject })}
      isOpen
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      footer={
        <>
          <Button className="btn" onPress={onClose} isDisabled={busy}>
            {t("dialog-cancel")}
          </Button>
          {result && step.kind !== "choose" && (
            <Button className="btn primary" onPress={run} isDisabled={!canImport}>
              {t("tools-import-start", { count: (counts?.created ?? 0) + (counts?.updated ?? 0) })}
            </Button>
          )}
        </>
      }
    >
      <div className={styles.form} data-testid="tool-import">
        <div className={styles.settings}>
          <Select label={t("tools-kind")} options={kindOptions} value={settings.kind} onChange={(kind) => { change({ kind, statuses: {}, categories: {} }); startOver(); }} isDisabled={busy} />
          {initialProject === undefined && (
            <Select label={t("csv-project")} options={projectOptions} value={project} onChange={(key) => { change({ project: key, statuses: {}, categories: {} }); }} isDisabled={busy} />
          )}
          {project === NEW && (
            <span className="field">
              <input aria-label={t("tools-new-key")} placeholder={t("tools-new-key-auto")} value={settings.newKey} maxLength={10} onChange={(event) => { change({ newKey: event.target.value }); }} disabled={busy} />
            </span>
          )}
        </div>
        <p className="muted">{t(`tools-about-${settings.kind}`)}</p>
        {step.kind === "choose" && (
          <>
            {choosesFiles() ? (
              <div className={styles.row}>
                <Button className="btn" onPress={() => { chooseFile(false); }}>
                  <FileInput className="ic s" />
                  {t("tools-choose-file")}
                </Button>
                {settings.kind === "markdown" && (
                  <Button className="btn" onPress={() => { chooseFile(true); }}>
                    <FolderOpen className="ic s" />
                    {t("tools-choose-folder")}
                  </Button>
                )}
              </div>
            ) : (
              <form
                className={styles.row}
                onSubmit={(event) => {
                  event.preventDefault();
                  const file = name.trim();
                  if (file !== "") {
                    setStep({ kind: "preview", origin: { kind: "file", source: { path: file, name: file } } });
                  }
                }}
              >
                <span className="field grow">
                  <input aria-label={t("tools-file-name")} placeholder={t("tools-file-name")} value={name} onChange={(event) => { setName(event.target.value); }} />
                </span>
                <Button type="submit" className="btn" isDisabled={name.trim() === ""}>
                  {t("csv-check")}
                </Button>
              </form>
            )}
            {settings.kind === "markdown" && (
              <form
                className={own.paste}
                onSubmit={(event) => {
                  event.preventDefault();
                  if (pasted.trim() !== "") {
                    setStep({ kind: "preview", origin: { kind: "text", text: pasted } });
                  }
                }}
              >
                <label className={own.label} htmlFor="tool-import-paste">
                  {t("tools-paste")}
                </label>
                <span className="field">
                  <textarea id="tool-import-paste" rows={6} value={pasted} placeholder={t("tools-paste-placeholder")} onChange={(event) => { setPasted(event.target.value); }} />
                </span>
                <div>
                  <Button type="submit" className="btn" isDisabled={pasted.trim() === ""}>
                    {t("csv-check")}
                  </Button>
                </div>
              </form>
            )}
          </>
        )}
        {origin !== null && (
          <div className={styles.row}>
            <p className={classes("muted", styles.path)}>{origin.kind === "file" ? t("csv-file", { name: origin.source.name }) : t("tools-pasted")}</p>
            <Button className="btn flat sm" onPress={startOver} isDisabled={busy}>
              {t("tools-other-file")}
            </Button>
          </div>
        )}
        {(checking || busy) && (
          <div role="status" className={styles.row}>
            <div className="meter grow" role="progressbar" aria-label={t(busy ? "csv-importing" : "csv-checking")}>
              <i style={{ inlineSize: "100%" }} />
            </div>
          </div>
        )}
        {origin !== null && result && counts && (
          <>
            <div className={styles.settings}>
              <Switch isSelected={settings.keepDates} onChange={(keepDates) => { change({ keepDates }); }} isDisabled={busy}>
                {t("tools-keep-dates")}
              </Switch>
              {settings.kind === "trello" && (
                <>
                  <Switch isSelected={settings.archived} onChange={(archived) => { change({ archived }); }} isDisabled={busy}>
                    {t("tools-archived")}
                  </Switch>
                  <Switch isSelected={settings.members} onChange={(members) => { change({ members }); }} isDisabled={busy}>
                    {t("tools-card-people")}
                  </Switch>
                </>
              )}
              {settings.kind === "todoist" && (
                <Segmented<SectionsAs>
                  label={t("tools-sections-as")}
                  value={settings.sectionsAs}
                  onChange={(sectionsAs) => { change({ sectionsAs, statuses: {}, categories: {} }); }}
                  segments={[
                    { id: "statuses", label: t("tools-as-statuses") },
                    { id: "labels", label: t("tools-as-labels") },
                  ]}
                />
              )}
              {settings.kind === "github" && (
                <Switch isSelected={settings.pullRequests} onChange={(pullRequests) => { change({ pullRequests }); }} isDisabled={busy}>
                  {t("tools-pull-requests")}
                </Switch>
              )}
              {settings.kind === "markdown" && (
                <>
                  <Segmented<HeadingsAs>
                    label={t("tools-headings-as")}
                    value={settings.headingsAs}
                    onChange={(headingsAs) => { change({ headingsAs, statuses: {}, categories: {} }); }}
                    segments={[
                      { id: "labels", label: t("tools-as-labels") },
                      { id: "statuses", label: t("tools-as-statuses") },
                      { id: "nothing", label: t("tools-as-nothing") },
                    ]}
                  />
                  <Select<PriorityMarks>
                    label={t("tools-priorities")}
                    value={settings.priorities}
                    onChange={(priorities) => { change({ priorities }); }}
                    options={[
                      { id: "none", label: t("tools-priorities-none") },
                      { id: "bangs", label: t("tools-priorities-bangs") },
                      { id: "letters", label: t("tools-priorities-letters") },
                    ]}
                    isDisabled={busy}
                  />
                  {origin.kind === "file" && (
                    <Switch isSelected={settings.writeBack} onChange={(writeBack) => { change({ writeBack }); }} isDisabled={busy}>
                      {t("tools-write-back")}
                    </Switch>
                  )}
                </>
              )}
            </div>
            <section aria-label={t("tools-summary")} data-testid="tool-summary">
              <ul className={styles.summary}>
                <li>{t("tools-summary-items", { count: counts.items })}</li>
                <li>{t("tools-summary-created", { count: counts.created })}</li>
                {counts.updated > 0 && <li>{t("tools-summary-updated", { count: counts.updated })}</li>}
                {counts.unchanged > 0 && <li>{t("tools-summary-unchanged", { count: counts.unchanged })}</li>}
                <li>{t("tools-summary-skipped", { count: counts.skipped })}</li>
                <li>{t("tools-summary-subtasks", { count: counts.subtasks })}</li>
                <li>{t("tools-summary-comments", { count: counts.comments })}</li>
                {counts.dated > 0 && <li>{t("tools-summary-dated", { count: counts.dated })}</li>}
                {counts.recurring > 0 && <li>{t("tools-summary-recurring", { count: counts.recurring })}</li>}
                {(result.new_projects ?? []).map((key) => (
                  <li key={key}>{t("tools-summary-new-project", { key })}</li>
                ))}
              </ul>
            </section>
            {(result.statuses ?? []).length > 0 && (
              <section aria-label={t("tools-statuses")} className={styles.scroll}>
                <table className={styles.table}>
                  <thead>
                    <tr>
                      <th scope="col">{t(`tools-source-status-${settings.kind}`)}</th>
                      <th scope="col">{t("tools-status-here")}</th>
                      <th scope="col">{t("tools-status-category")}</th>
                      <th scope="col" className={styles.number}>{t("tools-status-items")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {(result.statuses ?? []).map((status) => (
                      <tr key={status.source} data-status={status.source}>
                        <td className="selectable">{status.source}</td>
                        <td>
                          <span className="field">
                            <input
                              aria-label={t("tools-status-here-of", { name: status.source })}
                              value={settings.statuses[status.source] ?? status.to}
                              maxLength={100}
                              onChange={(event) => { change({ statuses: { ...settings.statuses, [status.source]: event.target.value } }); }}
                              disabled={busy}
                            />
                          </span>
                          {status.new === true && <span className={classes("chip", own.newChip)}>{t("tools-status-new")}</span>}
                        </td>
                        <td>
                          {status.new === true ? (
                            <Select
                              label={t("tools-status-category-of", { name: status.source })}
                              options={categoryOptions}
                              value={settings.categories[status.source] ?? status.category}
                              onChange={(category) => { change({ categories: { ...settings.categories, [status.source]: category } }); }}
                              isDisabled={busy}
                            />
                          ) : (
                            <span className="muted">{t(`tools-category-${status.category}`)}</span>
                          )}
                        </td>
                        <td className={classes(styles.number, "num")}>{number(status.items)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </section>
            )}
            {fileProblems.length > 0 && (
              <ul className={own.problems} aria-label={t("tools-file-problems")}>
                {fileProblems.map((problem, index) => (
                  <li key={index}>{engineText(t, problem.message_id, problem.args, problem.message)}</li>
                ))}
              </ul>
            )}
            <section aria-label={t("tools-tree")} className={classes(styles.scroll, own.tree)} data-testid="tool-tree">
              {items.length === 0 ? (
                <p className="muted">{t("tools-tree-empty")}</p>
              ) : (
                <ul className={own.list}>
                  {items.slice(0, ITEMS_SHOWN).map((item, index) => (
                    <TreeItem key={`${item.source}-${String(index)}`} item={item} />
                  ))}
                </ul>
              )}
              {items.length > ITEMS_SHOWN && <p className="muted">{t("tools-tree-more", { count: items.length - ITEMS_SHOWN })}</p>}
            </section>
          </>
        )}
      </div>
    </Dialog>
  );
}

/** One item of the preview: its key, title, status and what it holds, with its problems. */
function TreeItem({ item }: { item: ToolItem }) {
  const t = useT();
  const day = useDayFormat();
  const problems = item.problems ?? [];
  const skipped = item.outcome === "skipped";
  const labels = item.labels ?? [];
  const checklist = item.checklist;
  return (
    <li className={classes(own.item, skipped && own.skipped)} style={{ paddingInlineStart: `${String(item.depth * 1.5)}rem` }} data-outcome={item.outcome} data-depth={item.depth}>
      <span className={own.line}>
        {item.depth > 0 && <span className={own.hidden}>{t("tools-item-level", { level: item.depth })}</span>}
        {item.key !== undefined && <span className="num muted">{item.key}</span>}
        <span className={classes("selectable", item.closed === true && own.closed)}>{item.title}</span>
        {item.status !== undefined && <span className="chip">{item.status}</span>}
        {item.outcome !== "created" && <span className="chip">{t(`tools-outcome-${item.outcome}`)}</span>}
        {labels.map((label) => (
          <span key={label} className="chip hue-grey">{label}</span>
        ))}
        {item.due_date !== undefined && <span className="muted">{t("tools-item-due", { date: day(item.due_date) })}</span>}
        {checklist !== undefined && checklist.length === 2 && <span className="muted">{t("tools-item-checklist", { done: checklist[0] ?? 0, total: checklist[1] ?? 0 })}</span>}
      </span>
      {problems.length > 0 && (
        <ul className={own.itemProblems}>
          {problems.map((problem, index) => (
            <li key={index} className={problem.severity === "error" ? styles.bad : undefined}>
              <span className={styles.severity}>{t(problem.severity === "error" ? "csv-problem-error" : "csv-problem-warning")}</span> {engineText(t, problem.message_id, problem.args, problem.message)}
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}
