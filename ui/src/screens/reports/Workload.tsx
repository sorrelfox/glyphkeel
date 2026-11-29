// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useNavigate } from "@tanstack/react-router";
import { CalendarDays, Download } from "lucide-react";
import { useId, useRef, useState, type ReactNode } from "react";
import { Button, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { DayPopover } from "../../components/DayPicker";
import { ProjectMark } from "../../components/ProjectMark";
import { Select } from "../../components/Select";
import { useToasts } from "../../components/Toasts";
import { errorToast, failureText, useCall, useCommand, useOp } from "../../data/hooks";
import { type WeekStart, type WorkloadGroup, type WorkloadGroupBy, type WorkloadReport, type WorkloadTask, type WorkloadWeek } from "../../generated/ops";
import { useT, type Translate } from "../../i18n/I18n";
import { saveExport } from "../../ipc/exportFile";
import { readPref, writePref } from "../../prefs/store";
import { QueryInput } from "../list/QueryInput";
import { Axes, ChartFrame, HEIGHT } from "./charts";
import { INSETS, niceAxis, slots, yScale } from "./chartMath";
import styles from "./FlowReports.module.css";
import own from "./Workload.module.css";

/** Planned work with no grouping, and the capacity line. */
export const PLANNED = "var(--hue-blue)";
export const CAPACITY = "var(--fg)";
export const OVER = "var(--hue-red)";
/** Colours for groups without one of their own, in turn. */
const SPARE = ["blue", "green", "orange", "purple", "teal", "pink", "yellow", "grey"] as const;

const WEEK_CHOICES = [4, 6, 12, 26] as const;
const GROUPS: readonly WorkloadGroupBy[] = ["none", "project", "label"];

/** Fluent marks placeables with invisible isolation characters; a file name must not carry them. */
function plain(text: string): string {
  return text.replace(/[⁨⁩]/g, "");
}

/** Hours in the reader's locale, such as "12.5 hr". */
export function useHours(): (n: number) => string {
  const { locale } = useLocale();
  const hours = new Intl.NumberFormat(locale, { style: "unit", unit: "hour", unitDisplay: "short", maximumFractionDigits: 1 });
  return (n) => hours.format(n);
}

/** A week as a range of days in the reader's locale, such as "Nov 23 – 29". */
export function useWeekFormat(): { range: (week: WorkloadWeek) => string; short: (week: WorkloadWeek) => string } {
  const { locale } = useLocale();
  const day = new Intl.DateTimeFormat(locale, { month: "short", day: "numeric", timeZone: "UTC" });
  const at = (text: string) => new Date(`${text}T00:00:00Z`);
  return {
    range: (week) => day.formatRange(at(week.start), at(week.end)),
    short: (week) => day.format(at(week.start)),
  };
}

/** The colour of each group, by its key. */
export function groupColours(groups: readonly WorkloadGroup[]): Map<string, string> {
  const out = new Map<string, string>();
  let spare = 0;
  for (const g of groups) {
    const hue = g.hue ?? (g.key === "" ? "grey" : SPARE[spare++ % SPARE.length]);
    out.set(g.key, `var(--hue-${hue ?? "grey"})`);
  }
  return out;
}

function groupName(t: Translate, report: WorkloadReport, group: WorkloadGroup): string {
  return group.name !== "" ? group.name : t(report.group_by === "label" ? "load-no-label" : "load-no-group");
}

/** How a week stands, in words: over by so much, or what is left. */
export function weekState(t: Translate, hours: (n: number) => string, week: WorkloadWeek): string {
  if (week.over) {
    return t("load-over", { hours: hours(week.over_hours) });
  }
  if (week.capacity_hours === 0) {
    return t("load-no-capacity");
  }
  return t("load-fits", { hours: hours(Math.max(0, week.capacity_hours - week.planned_hours)) });
}

function Hatch({ id, colour }: { id: string; colour: string }) {
  return (
    <pattern id={id} width={6} height={6} patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <line x1={0} y1={0} x2={0} y2={6} stroke={colour} strokeWidth={2.5} />
    </pattern>
  );
}

function LegendItem({ children, swatch }: { children: ReactNode; swatch: ReactNode }) {
  return (
    <li>
      {swatch}
      {children}
    </li>
  );
}

const swatch = (colour: string, kind: "box" | "line" | "hatch" = "box") => (
  <i
    className={classes(styles.swatch, kind === "line" && styles.swatchLine)}
    style={kind === "hatch" ? { background: `repeating-linear-gradient(45deg, ${colour} 0 2px, transparent 2px 5px)`, outline: `1px solid ${colour}` } : { backgroundColor: colour }}
    aria-hidden="true"
  />
);

// ---------------------------------------------------------------------
// The chart

/**
 * The weeks as bars of planned work, stacked by group when grouped, with
 * each week's capacity as a dashed level across its bar. The part of a bar
 * above its capacity is hatched, and the week's label says it is over, so
 * the colour is never the only sign.
 */
function WorkloadChart({ report, chosen, onChoose }: { report: WorkloadReport; chosen: number | null; onChoose: (week: number) => void }) {
  const t = useT();
  const { locale } = useLocale();
  const hours = useHours();
  const weekText = useWeekFormat();
  const hatch = useId();
  const list = new Intl.ListFormat(locale, { style: "long", type: "conjunction" });
  const parts = new Intl.ListFormat(locale, { style: "long", type: "unit" });
  const weeks = report.weeks;
  const colours = groupColours(report.groups);
  const axis = niceAxis(Math.max(1, ...weeks.flatMap((w) => [w.planned_hours, w.capacity_hours])));
  const labels = weeks.map((w) => (w.over ? t("load-axis-over", { week: weekText.short(w) }) : weekText.short(w)));
  const over = weeks.filter((w) => w.over);
  const summary =
    over.length === 0
      ? t("load-summary", { planned: hours(report.planned_hours), capacity: hours(report.capacity_hours), weeks: weeks.length })
      : t("load-summary-over", { planned: hours(report.planned_hours), capacity: hours(report.capacity_hours), weeks: weeks.length, over: over.length, list: list.format(over.map((w) => weekText.short(w))) });
  const describe = (i: number) => {
    const w = weeks[i];
    if (!w) {
      return null;
    }
    const named = w.segments.map((seg) => {
      const g = report.groups.find((each) => each.key === seg.key);
      return t("load-point-part", { name: g ? groupName(t, report, g) : seg.key, hours: hours(seg.hours) });
    });
    const point = t("load-point", { week: weekText.range(w), planned: hours(w.planned_hours), capacity: hours(w.capacity_hours), state: weekState(t, hours, w), count: w.task_count });
    return named.length === 0 ? point : t("load-point-parts", { point, parts: parts.format(named) });
  };
  return (
    <ChartFrame
      label={t("load-chart", { from: report.from, to: report.to })}
      summary={summary}
      count={weeks.length}
      describe={describe}
      legend={
        <>
          {report.group_by === "none" ? (
            <LegendItem swatch={swatch(PLANNED)}>{t("load-planned")}</LegendItem>
          ) : (
            report.groups.map((g) => (
              <LegendItem key={g.key} swatch={swatch(colours.get(g.key) ?? PLANNED)}>
                {groupName(t, report, g)}
              </LegendItem>
            ))
          )}
          <LegendItem swatch={<i className={classes(styles.swatch, own.dashSwatch)} aria-hidden="true" />}>{t("load-capacity")}</LegendItem>
          <LegendItem swatch={swatch(OVER, "hatch")}>{t("load-over-part")}</LegendItem>
        </>
      }
    >
      {({ width, rtl, chosen: keyed }) => {
        const s = slots(weeks.length, width, rtl);
        const y = yScale(axis.max, HEIGHT);
        const bar = Math.max(2, Math.min(48, s.size * 0.6));
        const shownChoice = keyed ?? chosen;
        return (
          <>
            <defs>
              <Hatch id={hatch} colour={OVER} />
            </defs>
            <Axes width={width} rtl={rtl} max={axis.max} ticks={axis.ticks} format={hours} labels={labels} chosen={shownChoice} />
            <g aria-hidden="true">
              {weeks.map((w, i) => {
                const x = s.centre(i) - bar / 2;
                let low = 0;
                const parts =
                  report.group_by === "none" || w.segments.length === 0
                    ? [{ key: "", hours: w.planned_hours, colour: PLANNED }]
                    : w.segments.map((seg) => ({ key: seg.key, hours: seg.hours, colour: colours.get(seg.key) ?? PLANNED }));
                return (
                  <g
                    key={w.start}
                    data-workload-week={w.start}
                    data-over={w.over ? "" : undefined}
                    className={own.week}
                    onClick={() => {
                      onChoose(i);
                    }}
                  >
                    <rect x={s.left(i)} y={INSETS.top} width={s.size} height={HEIGHT - INSETS.top - INSETS.bottom} fill="transparent" />
                    {parts.map((p) => {
                      const top = low + p.hours;
                      const rect = <rect key={p.key} x={x} y={y(top)} width={bar} height={Math.max(0, y(low) - y(top))} fill={p.colour} stroke="var(--surface)" strokeWidth={1} data-bar="planned" data-group={p.key} />;
                      low = top;
                      return rect;
                    })}
                    {w.over && <rect x={x} y={y(w.planned_hours)} width={bar} height={Math.max(0, y(w.capacity_hours) - y(w.planned_hours))} fill={`url(#${hatch})`} stroke={OVER} strokeWidth={1.5} data-bar="over" />}
                    <line className={own.capacity} x1={x - 4} x2={x + bar + 4} y1={y(w.capacity_hours)} y2={y(w.capacity_hours)} stroke={CAPACITY} data-line="capacity" />
                  </g>
                );
              })}
            </g>
          </>
        );
      }}
    </ChartFrame>
  );
}

// ---------------------------------------------------------------------
// The figures

/** The weeks as a chart or a table, with what lies outside them. */
export function Workload({ report, asTable, chosen, onChoose }: { report: WorkloadReport; asTable: boolean; chosen: number | null; onChoose: (week: number) => void }) {
  const t = useT();
  const { locale } = useLocale();
  const hours = useHours();
  const weekText = useWeekFormat();
  const number = new Intl.NumberFormat(locale);
  const grouped = report.group_by !== "none" && report.groups.length > 0;
  return (
    <>
      <dl className={styles.figures} data-load-figures>
        <div className={styles.figure2}>
          <dt className="muted">{t("load-planned")}</dt>
          <dd className="num">{hours(report.planned_hours)}</dd>
        </div>
        <div className={styles.figure2}>
          <dt className="muted">{t("load-capacity")}</dt>
          <dd className="num">{hours(report.capacity_hours)}</dd>
        </div>
        <div className={styles.figure2} data-stat="over-weeks">
          <dt className="muted">{t("load-over-weeks")}</dt>
          <dd className="num">{number.format(report.over_weeks)}</dd>
        </div>
        <div className={styles.figure2}>
          <dt className="muted">{t("load-unscheduled")}</dt>
          <dd className="num">{hours(report.unscheduled.hours)}</dd>
        </div>
        <div className={styles.figure2}>
          <dt className="muted">{t("load-overdue")}</dt>
          <dd className="num">{hours(report.overdue.hours)}</dd>
        </div>
      </dl>
      <p className={classes("faint", styles.note)}>{t("load-basis", { hours: report.hours_per_day, days: report.days_per_week })}</p>
      {asTable ? (
        <table className={styles.table} aria-label={t("load-chart", { from: report.from, to: report.to })} data-flow-table="workload">
          <thead>
            <tr>
              <th scope="col">{t("load-week")}</th>
              <th scope="col" className={styles.number}>{t("load-working-days")}</th>
              <th scope="col" className={styles.number}>{t("load-capacity")}</th>
              <th scope="col" className={styles.number}>{t("load-planned")}</th>
              {grouped &&
                report.groups.map((g) => (
                  <th key={g.key} scope="col" className={styles.number}>
                    {groupName(t, report, g)}
                  </th>
                ))}
              <th scope="col">{t("load-state")}</th>
              <th scope="col" className={styles.number}>{t("load-tasks")}</th>
            </tr>
          </thead>
          <tbody>
            {report.weeks.map((w, i) => (
              <tr key={w.start} data-workload-week={w.start} data-over={w.over ? "" : undefined} aria-current={chosen === i ? "true" : undefined}>
                <th scope="row">{weekText.range(w)}</th>
                <td className={classes("num", styles.number)}>{number.format(w.working_days)}</td>
                <td className={classes("num", styles.number)}>{hours(w.capacity_hours)}</td>
                <td className={classes("num", styles.number)}>{hours(w.planned_hours)}</td>
                {grouped &&
                  report.groups.map((g) => (
                    <td key={g.key} className={classes("num", styles.number)}>
                      {hours(w.segments.find((s) => s.key === g.key)?.hours ?? 0)}
                    </td>
                  ))}
                <td className={classes(w.over && own.overText)}>{weekState(t, hours, w)}</td>
                <td className={classes("num", styles.number)}>
                  <Button
                    className="linkbtn"
                    onPress={() => {
                      onChoose(i);
                    }}
                  >
                    {t("load-show-tasks", { count: w.task_count })}
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <WorkloadChart report={report} chosen={chosen} onChoose={onChoose} />
      )}
      {report.without_estimate > 0 && <p className={classes("faint", styles.note)}>{t("load-without-estimate", { count: report.without_estimate })}</p>}
    </>
  );
}

/** The tasks of one week, or of those outside the weeks, with their dates to move. */
export function LoadTasks({ label, tasks, count, inWeek }: { label: string; tasks: readonly WorkloadTask[]; count: number; inWeek: boolean }) {
  const t = useT();
  const hours = useHours();
  const navigate = useNavigate();
  if (count === 0) {
    return <p className={classes("faint", styles.note)}>{t("load-no-tasks")}</p>;
  }
  return (
    <>
      <table className={styles.table} aria-label={label} data-flow-table="workload-tasks">
        <thead>
          <tr>
            <th scope="col">{t("flow-task")}</th>
            {inWeek && <th scope="col" className={styles.number}>{t("load-in-week")}</th>}
            <th scope="col" className={styles.number}>{t("load-remaining")}</th>
            <th scope="col">{t("load-start")}</th>
            <th scope="col">{t("load-due")}</th>
          </tr>
        </thead>
        <tbody>
          {tasks.map((task) => (
            <tr key={task.key} data-load-task={task.key}>
              <td>
                <Button
                  className="linkbtn"
                  onPress={() => void navigate({ to: "/open/$key", params: { key: task.key } })}
                >
                  <span className={classes("key", styles.rowKey)}>{task.key}</span>
                  {task.title}
                </Button>
              </td>
              {inWeek && <td className={classes("num", styles.number)}>{hours(task.hours)}</td>}
              <td className={classes("num", styles.number)}>{hours(task.remaining_hours)}</td>
              <td>
                <DateButton task={task} field="start_date" />
              </td>
              <td>
                <DateButton task={task} field="due_date" />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {count > tasks.length && <p className={classes("faint", styles.note)}>{t("load-more-tasks", { count, shown: tasks.length })}</p>}
    </>
  );
}

/** A task's start or due date as a button that opens the day picker to move it. */
function DateButton({ task, field }: { task: WorkloadTask; field: "start_date" | "due_date" }) {
  const t = useT();
  const { locale } = useLocale();
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const update = useCommand("task.update");
  const value = task[field] ?? null;
  const shown = value === null ? t("load-no-date") : new Intl.DateTimeFormat(locale, { month: "short", day: "numeric", timeZone: "UTC" }).format(new Date(`${value}T00:00:00Z`));
  const which = field === "start_date" ? "start" : "due";
  return (
    <>
      <Button
        ref={trigger}
        className={classes("btn flat sm", own.dateButton)}
        aria-label={t(`load-move-${which}`, { key: task.key, date: shown })}
        onPress={() => {
          setOpen(true);
        }}
        data-move={which}
      >
        <CalendarDays className="ic s" aria-hidden="true" />
        <span>{shown}</span>
      </Button>
      <DayPopover
        triggerRef={trigger}
        isOpen={open}
        label={t(`load-move-${which}-title`, { key: task.key })}
        value={value}
        onDone={(next) => {
          setOpen(false);
          if (next !== undefined && next !== value) {
            update.mutate(next === null ? { key: task.key, clear: [field], expected_version: task.version } : { key: task.key, [field]: next, expected_version: task.version });
          }
        }}
      />
    </>
  );
}

// ---------------------------------------------------------------------
// The Reports tab

/** The workload tab: the weeks against capacity, a week's tasks, and the work outside the weeks. */
export function WorkloadPanel({ project: asked, asTable }: { project: string | undefined; asTable: boolean }) {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const hours = useHours();
  const weekText = useWeekFormat();
  const projects = useOp("project.list", {});
  const [project, setProject] = useState(asked ?? "");
  const [weeks, setWeeks] = useState<number>(6);
  const [groupBy, setGroupBy] = useState<WorkloadGroupBy>("none");
  const [queryText, setQueryText] = useState("");
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState<number | null>(null);
  const [outside, setOutside] = useState<"unscheduled" | "overdue">("unscheduled");
  const input = { weeks, group_by: groupBy, ...(project === "" ? {} : { project }), ...(query === "" ? {} : { query }) };
  const report = useOp("report.workload", input);
  const data = report.data;
  const week = data && chosen !== null ? data.weeks[chosen] : undefined;
  const exportCsv = () => {
    call("report.workload", { ...input, csv: true })
      .then((r) => saveExport(`${plain(t("load-file", { from: r.from, to: r.to }))}.csv`, r.csv ?? "", "text/csv"))
      .then((done) => {
        if (done) {
          toasts.show({ tone: "info", text: t("flow-exported") });
        }
      })
      .catch((error: unknown) => {
        toasts.show(errorToast(t, error));
      });
  };
  return (
    <>
      <div className={styles.controls}>
        <Select
          className={styles.select}
          label={t("report-project")}
          value={project === "" ? "*" : project}
          onChange={(key) => {
            setProject(key === "*" ? "" : key);
          }}
          options={[{ id: "*", label: t("report-all-projects") }, ...(projects.data?.items ?? []).map((each) => ({ id: each.key, label: each.path, icon: <ProjectMark hue={each.hue} icon={each.icon} /> }))]}
        />
        <Select
          className={styles.select}
          label={t("load-weeks")}
          value={String(weeks)}
          onChange={(value) => {
            setWeeks(Number(value));
            setChosen(null);
          }}
          options={WEEK_CHOICES.map((n) => ({ id: String(n), label: t("load-weeks-count", { count: n }) }))}
        />
        <Select<WorkloadGroupBy>
          className={styles.select}
          label={t("report-group-by")}
          value={groupBy}
          onChange={setGroupBy}
          options={GROUPS.map((each) => ({ id: each, label: t(`load-group-${each}`) }))}
        />
        <div className={styles.queryField}>
          <QueryInput
            project={project === "" ? undefined : project}
            value={queryText}
            onChange={(text) => {
              setQueryText(text);
              if (text.trim() === "") {
                setQuery("");
              }
            }}
            onSubmit={() => {
              setQuery(queryText.trim());
            }}
            label={t("flow-query")}
            placeholder={t("flow-query-placeholder")}
          />
        </div>
        <Button className="btn flat" isDisabled={!data} onPress={exportCsv}>
          <Download className="ic" aria-hidden="true" />
          <span>{t("flow-export")}</span>
        </Button>
      </div>
      {report.isError && (
        <p className="faint" role="alert" data-flow-error>
          {failureText(t, report.error)}
        </p>
      )}
      {data && (
        <>
          <Workload report={data} asTable={asTable} chosen={chosen} onChoose={setChosen} />
          <div className={styles.controls}>
            <Select
              className={styles.select}
              label={t("load-week")}
              value={chosen === null ? "" : String(chosen)}
              onChange={(value) => {
                setChosen(value === "" ? null : Number(value));
              }}
              options={[{ id: "", label: t("load-choose-week") }, ...data.weeks.map((w, i) => ({ id: String(i), label: t("load-week-option", { week: weekText.range(w), planned: hours(w.planned_hours) }) }))]}
            />
          </div>
          {week !== undefined && (
            <section aria-label={t("load-week-tasks", { week: weekText.range(week) })} data-load-week={week.start}>
              <h3 className={styles.statsTitle}>{t("load-week-tasks", { week: weekText.range(week) })}</h3>
              <p className={classes("muted", styles.note, week.over && own.overText)} data-load-state>
                {t("load-week-figures", { planned: hours(week.planned_hours), capacity: hours(week.capacity_hours), state: weekState(t, hours, week) })}
              </p>
              <LoadTasks label={t("load-week-tasks", { week: weekText.range(week) })} tasks={week.tasks} count={week.task_count} inWeek />
            </section>
          )}
          <div className={styles.controls}>
            <Select<"unscheduled" | "overdue">
              className={styles.select}
              label={t("load-outside")}
              value={outside}
              onChange={setOutside}
              options={[
                { id: "unscheduled", label: t("load-unscheduled-count", { count: data.unscheduled.count }) },
                { id: "overdue", label: t("load-overdue-count", { count: data.overdue.count }) },
              ]}
            />
          </div>
          <LoadTasks label={t(outside === "unscheduled" ? "load-unscheduled" : "load-overdue")} tasks={data[outside].tasks} count={data[outside].count} inWeek={false} />
        </>
      )}
    </>
  );
}

// ---------------------------------------------------------------------
// The dashboard widget

/** This week's load: planned against capacity as a meter with its words, and the week's largest tasks. */
export function WeekLoad({ report }: { report: WorkloadReport }) {
  const t = useT();
  const hours = useHours();
  const weekText = useWeekFormat();
  const navigate = useNavigate();
  const week = report.weeks[0];
  if (!week) {
    return null;
  }
  const max = Math.max(week.capacity_hours, week.planned_hours, 1);
  const fill = (Math.min(week.planned_hours, week.capacity_hours) / max) * 100;
  const over = week.over ? ((week.planned_hours - week.capacity_hours) / max) * 100 : 0;
  const mark = (week.capacity_hours / max) * 100;
  return (
    <div className={own.widget} data-workload-week={week.start} data-over={week.over ? "" : undefined}>
      <p className={own.widgetFigure}>
        <span className="num">{t("load-of", { planned: hours(week.planned_hours), capacity: hours(week.capacity_hours) })}</span>
        <span className={classes("muted", week.over && own.overText)} data-load-state>
          {weekState(t, hours, week)}
        </span>
      </p>
      <div className={own.meter} role="img" aria-label={t("load-meter", { week: weekText.range(week), planned: hours(week.planned_hours), capacity: hours(week.capacity_hours), state: weekState(t, hours, week) })}>
        <span className={own.meterFill} style={{ inlineSize: `${String(fill)}%` }} />
        {over > 0 && <span className={own.meterOver} style={{ insetInlineStart: `${String(fill)}%`, inlineSize: `${String(over)}%` }} />}
        <span className={own.meterMark} style={{ insetInlineStart: `${String(mark)}%` }} />
      </div>
      {week.tasks.length > 0 && (
        <ul className={own.widgetTasks}>
          {week.tasks.slice(0, 5).map((task) => (
            <li key={task.key}>
              <Button className="linkbtn" onPress={() => void navigate({ to: "/open/$key", params: { key: task.key } })}>
                <span className={classes("key", styles.rowKey)}>{task.key}</span>
                <span className="truncate">{task.title}</span>
              </Button>
              <span className="num muted">{hours(task.hours)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------
// The Gantt chart's strip

const START: Record<number, WeekStart | undefined> = { 0: "sunday", 1: "monday", 6: "saturday" };

/** Whether the Gantt chart of a project (by ID) shows the workload strip; the person's own choice, on this computer. */
export function loadGanttWorkload(project: string): boolean {
  return readPref(`gantt.workload.${project}`) === true;
}

export function saveGanttWorkload(project: string, on: boolean): void {
  writePref(`gantt.workload.${project}`, on);
}

/** The workload of the weeks a Gantt chart shows, with its weeks starting where the chart's do. */
export function useGanttWorkload(project: string, range: { from: string; to: string } | null, weekStart: number, on: boolean) {
  // From the first day of the week shown first, so that scrolling within a week asks nothing new.
  const at = (day: string) => Math.round(Date.parse(`${day}T00:00:00Z`) / 86_400_000);
  const first = range ? at(range.from) - ((new Date(`${range.from}T00:00:00Z`).getUTCDay() - weekStart + 7) % 7) : 0;
  const weeks = range ? Math.min(26, Math.max(1, Math.ceil((at(range.to) - first + 1) / 7))) : 1;
  const from = new Date(first * 86_400_000).toISOString().slice(0, 10);
  const start = START[weekStart];
  return useOp("report.workload", { project, weeks, from, ...(start === undefined ? {} : { week_start: start }) }, { enabled: on && range !== null });
}

/** The strip's weeks, placed on the chart's days: each a bar of planned work against its capacity, with words. */
export function GanttWorkloadStrip({ report, x, dayWidth }: { report: WorkloadReport; x: (day: string) => number; dayWidth: number }) {
  const t = useT();
  const hours = useHours();
  const top = Math.max(1, ...report.weeks.map((w) => Math.max(w.capacity_hours, w.planned_hours)));
  return (
    <>
      {report.weeks.map((w) => {
        const x1 = x(w.start);
        const x2 = x(w.end) + dayWidth;
        const planned = (Math.min(w.planned_hours, top) / top) * 100;
        const capacity = (w.capacity_hours / top) * 100;
        return (
          <div key={w.start} className={classes(own.stripWeek, w.over && own.stripOver)} style={{ insetInlineStart: x1, inlineSize: Math.max(1, x2 - x1) }} data-strip-week={w.start} data-over={w.over ? "" : undefined} title={t("load-strip-week", { planned: hours(w.planned_hours), capacity: hours(w.capacity_hours), state: weekState(t, hours, w) })}>
            <span className={own.stripBar} style={{ blockSize: `${String(planned)}%` }} />
            <span className={own.stripCapacity} style={{ insetBlockEnd: `${String(capacity)}%` }} />
            <span className={own.stripText}>
              {w.over ? t("load-strip-over", { planned: hours(w.planned_hours), capacity: hours(w.capacity_hours) }) : t("load-of", { planned: hours(w.planned_hours), capacity: hours(w.capacity_hours) })}
            </span>
          </div>
        );
      })}
    </>
  );
}

/** The strip's figures as a table for screen readers, outside the chart's grid. */
export function GanttWorkloadTable({ report }: { report: WorkloadReport }) {
  const t = useT();
  const hours = useHours();
  const weekText = useWeekFormat();
  return (
    <table className={styles.srOnly} aria-label={t("load-strip")} data-gantt-workload-table>
      <thead>
        <tr>
          <th scope="col">{t("load-week")}</th>
          <th scope="col">{t("load-planned")}</th>
          <th scope="col">{t("load-capacity")}</th>
          <th scope="col">{t("load-state")}</th>
        </tr>
      </thead>
      <tbody>
        {report.weeks.map((w) => (
          <tr key={w.start}>
            <th scope="row">{weekText.range(w)}</th>
            <td>{hours(w.planned_hours)}</td>
            <td>{hours(w.capacity_hours)}</td>
            <td>{weekState(t, hours, w)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
