// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The timeline: several projects on one Gantt chart. The person picks the
// projects (or a folder's), the rows go project by project under headers
// that fold, the bars take their project's colour, and links between
// projects are drawn. It keeps as a saved view of the workspace's chart.
// Dates change as on a project's chart, as one change Undo takes back.

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { getRouteApi, useNavigate } from "@tanstack/react-router";
import { ChevronDown, ChevronLeft, ChevronRight, Download, Folder } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { Button, Menu, MenuItem, MenuTrigger, Popover, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { type MenuEntry } from "../../components/ContextMenu";
import { Segmented } from "../../components/Segmented";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { useProjects } from "../../data/board";
import { useFolders } from "../../data/folders";
import { failureText, useCall, useCommand, useUndo } from "../../data/hooks";
import { useSavedViews } from "../../data/list";
import { opKey } from "../../data/queries";
import { type OpFailure } from "../../data/transport";
import { type ReadOnlyReason, type SavedView, type Schedule, type ScheduleDependency, type ScheduleInput } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { useStatus } from "../../shell/context";
import { isoDay } from "../board/model";
import { MenuButton } from "../board/Toolbar";
import { asDate, type Day } from "../calendar/model";
import { QueryInput } from "../list/QueryInput";
import { SaveControls, useViewCommands, ViewPicker } from "../list/ViewMenu";
import { TaskPanel } from "../task/TaskPanel";
import { DEFAULT_TABLE, Gantt, type GanttHandle, type Movable } from "./Gantt";
import { datesUpdate, type Dates } from "./model";
import { ZOOMS, chartSpan, type Zoom } from "./scale";
import { useChartExport } from "./useExport";
import styles from "./Gantt.module.css";

const route = getRouteApi("/shell/timeline");

/** How long typing rests before the chart reads the query. */
const TYPING_MS = 300;

/** What the timeline shows: a folder's projects, or projects by key. */
interface Picked {
  folder: string | undefined;
  projects: readonly string[];
}

/** The engine's input for the timeline's schedule; null when nothing is picked. */
export function timelineInput(picked: Picked, query: string, includeSubprojects: boolean, critical: boolean): ScheduleInput | null {
  if (picked.folder === undefined && picked.projects.length === 0) {
    return null;
  }
  return {
    ...(picked.projects.length > 0 ? { projects: [...picked.projects] } : {}),
    ...(picked.folder === undefined ? {} : { folder: picked.folder }),
    include_subprojects: includeSubprojects,
    ...(query.trim() === "" ? {} : { query }),
    ...(critical ? { critical: true } : {}),
  };
}

/** The timeline, with the open task's panel docked on the right. */
export function TimelineScreen() {
  const search = route.useSearch();
  const navigate = useNavigate();
  const { views } = useSavedViews(undefined, "gantt");
  if (views === undefined) {
    return <div className={styles.screen} aria-busy="true" />;
  }
  const active = search.view === undefined ? undefined : views.find((view) => view.id === search.view);
  const open = (task: string | undefined) => {
    const rest = { ...(search.folder === undefined ? {} : { folder: search.folder }), ...(search.projects === undefined ? {} : { projects: search.projects }), ...(search.view === undefined ? {} : { view: search.view }) };
    void navigate({ to: "/timeline", search: task === undefined ? rest : { ...rest, task } });
  };
  return (
    <div className={styles.layout}>
      <Timeline
        key={active === undefined ? `${search.folder ?? ""}:${search.projects ?? ""}` : `${active.id}:${active.updated_at}`}
        view={active}
        views={views}
        folder={active?.folder ?? search.folder}
        projects={active?.projects ?? (search.projects ?? "").split(",").filter((key) => key !== "")}
        openTask={search.task}
        onOpen={open}
        onChooseView={(view) => {
          void navigate({ to: "/timeline", search: view === undefined ? {} : { view: view.id } });
        }}
      />
      {search.task !== undefined && (
        <TaskPanel
          key={search.task}
          taskKey={search.task}
          onClose={() => {
            open(undefined);
          }}
          onOpenTask={open}
          onOpenWindow={(other) => void navigate({ to: "/task/$key", params: { key: other } })}
        />
      )}
    </div>
  );
}

interface TimelineProps {
  view: SavedView | undefined;
  views: readonly SavedView[];
  folder: string | undefined;
  projects: readonly string[];
  openTask: string | undefined;
  onOpen: (key: string) => void;
  onChooseView: (view: SavedView | undefined) => void;
}

function Timeline({ view, views, folder: firstFolder, projects: firstProjects, openTask, onOpen, onChooseView }: TimelineProps) {
  const t = useT();
  const { locale } = useLocale();
  const call = useCall();
  const toasts = useToasts();
  const { undo } = useUndo();
  const chart = useRef<GanttHandle>(null);
  const [picked, setPicked] = useState<Picked>({ folder: firstFolder, projects: firstProjects });
  const [zoom, setZoom] = useState<Zoom>("week");
  const [table, setTable] = useState(DEFAULT_TABLE);
  const [widths, setWidths] = useState<Partial<Record<string, number>>>({});
  const [includeSubprojects, setIncludeSubprojects] = useState(false);
  const [critical, setCritical] = useState(false);
  const [typed, setTyped] = useState(view?.query ?? "");
  const [query, setQuery] = useState(typed);
  useEffect(() => {
    const timer = setTimeout(() => {
      setQuery(typed);
    }, TYPING_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [typed]);

  const input = timelineInput(picked, query, includeSubprojects, critical);
  const result = useQuery<Schedule, OpFailure>({
    queryKey: opKey("schedule.get", input ?? { projects: [] }),
    queryFn: () => call("schedule.get", input ?? { projects: [] }),
    enabled: input !== null,
    placeholderData: keepPreviousData,
  });
  const schedule = input === null ? undefined : result.data;
  const shownProjects = schedule?.projects;
  const groupOrder = useMemo(() => ({ statuses: new Map<string, number>(), hues: new Map(), compare: new Intl.Collator(locale).compare, projects: shownProjects ?? [] }), [locale, shownProjects]);
  const span = schedule ? chartSpan(schedule.range, schedule.today, zoom) : undefined;

  const projects = useProjects();
  const folders = useFolders();
  const active = (projects.data?.items ?? []).filter((project) => project.state === "active");
  const pickedNames = picked.folder !== undefined ? picked.folder : picked.projects.join(", ");
  useStatus({
    summary: schedule ? t("timeline-status", { projects: schedule.projects?.length ?? 0, tasks: schedule.tasks.length }) : t("timeline-status-none"),
  });

  const [range, setRange] = useState<{ from: Day; to: Day } | null>(null);
  const rangeFormat = new Intl.DateTimeFormat(locale, { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
  const rangeText = range ? rangeFormat.formatRange(asDate(range.from), asDate(range.to)) : "";

  // ---------- changes ----------

  const update = useCommand("task.update");
  const relate = useCommand("relation.add");
  const unrelate = useCommand("relation.remove");
  const done = (run: Promise<unknown>) => run.then(() => true).catch(() => false);
  const withUndo = (text: string) => {
    toasts.show({ tone: "info", text, action: { label: t("toast-undo"), run: undo } });
  };
  const onDates = (task: Movable, next: Dates) => {
    const changes = datesUpdate({ start: task.start_date, due: task.due_date }, next);
    if (!changes) {
      return Promise.resolve(false);
    }
    return done(
      update.mutateAsync(
        { key: task.key, ...changes, expected_version: task.version },
        {
          onSuccess: (output) => {
            const moved = output.moved?.length ?? 0;
            withUndo(moved > 0 ? t("gantt-moved-with-dependents", { key: task.key, count: moved }) : t("timeline-moved", { key: task.key }));
          },
        },
      ),
    );
  };
  const onLink = (from: string, to: string) => done(relate.mutateAsync({ key: from, kind: "blocks", other: to }, { onSuccess: () => { withUndo(t("gantt-link-made", { from, to })); } }));
  const onUnlink = (dependency: ScheduleDependency) =>
    done(unrelate.mutateAsync({ key: dependency.from, kind: "blocks", other: dependency.to }, { onSuccess: () => { withUndo(t("gantt-link-removed", { from: dependency.from, to: dependency.to })); } }));
  const onLag = (dependency: ScheduleDependency, days: number) =>
    done(relate.mutateAsync({ key: dependency.from, kind: "blocks", other: dependency.to, lag_days: days }, { onSuccess: () => { withUndo(t("gantt-lag-set", { from: dependency.from, to: dependency.to, days })); } }));
  const onRefused = (key: string, reason: ReadOnlyReason) => {
    toasts.show({ tone: "error", text: t("gantt-read-only", { key, reason }) });
  };

  // ---------- views and exports ----------

  const commands = useViewCommands({
    project: undefined,
    kind: "gantt",
    views,
    active: view,
    setup: { query: typed, sort: "", columns: [], groupBy: "" },
    folder: picked.folder,
    projects: picked.projects,
    onChoose: onChooseView,
    onSaved: onChooseView,
  });
  const changed = view === undefined ? typed.trim() !== "" || picked.folder !== undefined || picked.projects.length > 0 : typed.trim() !== view.query.trim() || picked.folder !== view.folder || picked.projects.join(",") !== (view.projects ?? []).join(",");
  const chartExport = useChartExport({
    chart,
    schedule,
    zoom,
    name: t("timeline-title"),
    file: (extension) => t(extension === "pdf" ? "timeline-export-file-pdf" : "timeline-export-file", { date: isoDay(new Date()) }),
    colours: true,
  });

  const toggleProject = (key: string) => {
    setPicked((now) => ({ folder: undefined, projects: now.projects.includes(key) ? now.projects.filter((each) => each !== key) : [...now.projects, key] }));
  };
  const pickerEntries: MenuEntry[] = [
    ...((folders.data?.items ?? []).length > 0
      ? [
          {
            id: "folders",
            section: t("timeline-pick-folders"),
            items: (folders.data?.items ?? []).map(
              (each): MenuEntry => ({
                id: `folder-${each.id}`,
                // The folders' names are the person's own words.
                label: each.name,
                checked: picked.folder === each.name,
                run: () => {
                  setPicked({ folder: each.name, projects: [] });
                },
              }),
            ),
          } as const,
        ]
      : []),
    {
      id: "projects",
      section: t("timeline-pick-projects"),
      items: active.map(
        (project): MenuEntry => ({
          id: `project-${project.key}`,
          label: project.path,
          checkbox: true,
          checked: picked.folder === undefined && picked.projects.includes(project.key),
          run: () => {
            toggleProject(project.key);
          },
        }),
      ),
    },
  ];

  return (
    <div className={styles.screen} data-timeline="">
      <div className={classes("toolbar", styles.toolbar)} role="toolbar" aria-label={t("timeline-toolbar")}>
        <div className={styles.toolbarItem}>
          <ViewPicker active={view} none={t("timeline-view-none")} entries={commands.entries} />
          <MenuButton label={t("timeline-pick-label", { picked: pickedNames === "" ? t("timeline-pick-nothing") : pickedNames })} on={input !== null} entries={pickerEntries}>
            <Folder className="ic" aria-hidden="true" />
            <span className="hide-narrow">{pickedNames === "" ? t("timeline-pick") : pickedNames}</span>
            <ChevronDown className="ic s muted" aria-hidden="true" />
          </MenuButton>
        </div>
        <div className={styles.toolbarItem}>
          <Segmented label={t("gantt-zoom")} segments={ZOOMS.map((each) => ({ id: each, label: t(`gantt-zoom-${each}`) }))} value={zoom} onChange={setZoom} />
        </div>
        <div className={styles.toolbarItem}>
          <Button className={classes("btn flat icon", styles.flip)} aria-label={t("gantt-earlier")} onPress={() => chart.current?.page(-1)}>
            <ChevronLeft className="ic" aria-hidden="true" />
          </Button>
          <Button className="btn" onPress={() => chart.current?.goToday()}>
            {t("gantt-today")}
          </Button>
          <Button className={classes("btn flat icon", styles.flip)} aria-label={t("gantt-later")} onPress={() => chart.current?.page(1)}>
            <ChevronRight className="ic" aria-hidden="true" />
          </Button>
          <h2 className={styles.range} data-testid="gantt-range">
            {rangeText}
          </h2>
        </div>
        <div className={styles.toolbarItem}>
          <QueryInput project={undefined} value={typed} onChange={setTyped} label={t("gantt-query-label")} placeholder={t("gantt-query-placeholder")} onSubmit={() => { setQuery(typed); }} />
        </div>
        <div className={styles.toolbarItem}>
          <SaveControls changed={changed} active={view} onSave={commands.save} onSaveAs={commands.saveAs} />
        </div>
        <div className={styles.toolbarItem}>
          <Switch isSelected={includeSubprojects} onChange={setIncludeSubprojects}>
            {t("gantt-include-subprojects")}
          </Switch>
          <Switch isSelected={critical} onChange={setCritical}>
            {t("gantt-critical-path")}
          </Switch>
          <MenuTrigger>
            <Button className="btn flat" aria-label={t("gantt-export")} isDisabled={!schedule}>
              <Download className="ic" aria-hidden="true" />
              <span className="hide-narrow">{t("gantt-export")}</span>
            </Button>
            <Popover className="pop menuPopover" placement="bottom end" offset={4}>
              <Menu
                className="menu"
                aria-label={t("gantt-export")}
                onAction={(id) => {
                  chartExport.exportAs(id === "print" ? "print" : id === "pdf" ? "pdf" : "png");
                }}
              >
                <MenuItem id="png" className="item">
                  {t("gantt-export-png")}
                </MenuItem>
                <MenuItem id="pdf" className="item">
                  {t("gantt-export-pdf")}
                </MenuItem>
                <MenuItem id="print" className="item">
                  {t("gantt-export-print")}
                </MenuItem>
              </Menu>
            </Popover>
          </MenuTrigger>
        </div>
      </div>
      {input === null && (
        <p className={styles.note} role="status" data-testid="timeline-empty">
          {t("timeline-choose")}
        </p>
      )}
      {result.error !== null && input !== null && (
        <p className={styles.note} role="alert">
          {t("gantt-error", { message: failureText(t, result.error) })}
        </p>
      )}
      {schedule && span && (
        <Gantt
          ref={chart}
          schedule={schedule}
          origin={span.origin}
          days={span.days}
          zoom={zoom}
          table={table}
          widths={widths}
          moveDependents={false}
          groupBy="project"
          projectColours
          groupOrder={groupOrder}
          openTask={openTask}
          onDates={onDates}
          onLink={onLink}
          onUnlink={onUnlink}
          onLag={onLag}
          onOpen={onOpen}
          onZoom={setZoom}
          onTable={setTable}
          onWidth={(column, width) => {
            setWidths((now) => ({ ...now, [column]: width }));
          }}
          onRange={setRange}
          onRefused={onRefused}
          critical={critical}
        />
      )}
      {commands.dialog}
      {chartExport.dialog}
    </div>
  );
}
