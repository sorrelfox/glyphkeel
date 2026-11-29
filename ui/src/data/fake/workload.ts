// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The workload report of the in-memory engine, by the engine's rules: a
// task's remaining work (estimate less logged time) is planned on working
// days from today on, spread between its start and due dates, before its
// due date alone, or after its start alone; tasks without dates are
// unscheduled, those due before today overdue. Capacity is hours per day
// on each working day (days per week from Monday) from today on.

import { type Hue, type Settings, type WeekStart, type WorkloadGroup, type WorkloadGroupBy, type WorkloadInput, type WorkloadOutside, type WorkloadReport, type WorkloadTask, type WorkloadWeek } from "../../generated/ops";
import { type FakeProject, type FakeTask } from "./state";
import { csvOf } from "./time";

export interface WorkloadHost {
  project: (ref: string) => FakeProject;
  subtree: (project: FakeProject) => FakeProject[];
  /** Live tasks. */
  tasks: () => FakeTask[];
  /** Whether the task's status is a to-do or in-progress one. */
  open: (task: FakeTask) => boolean;
  keyOf: (task: FakeTask) => string;
  projectOf: (task: FakeTask) => FakeProject;
  labels: (task: FakeTask) => { name: string; hue: Hue }[];
  matching: (query: string) => Set<string>;
  settings: () => Settings;
  today: () => string;
  fail: (code: "invalid" | "not_found" | "conflict", message: string, path: string, messageId?: string) => never;
}

const WEEKS_DEFAULT = 6;
const WEEKS_MAX = 26;
const TASKS_MAX = 200;
const SPAN_MAX = 3660;
const DAY_MS = 86_400_000;

const round2 = (n: number) => Math.round(n * 100) / 100;
const hours = (minutes: number) => round2(minutes / 60);
const fold = (text: string) => text.normalize("NFKC").toLowerCase().trim();

/** Days since 1970 of a `YYYY-MM-DD` day. */
function index(day: string): number {
  const [y, m, d] = day.split("-").map(Number);
  return Math.round(Date.UTC(y ?? 1970, (m ?? 1) - 1, d ?? 1) / DAY_MS);
}

function dayOf(i: number): string {
  return new Date(i * DAY_MS).toISOString().slice(0, 10);
}

/** 0 for Monday to 6 for Sunday. */
const fromMonday = (i: number) => (((i - 4) % 7) + 7) % 7;

const START: Record<WeekStart, number> = { monday: 0, saturday: 5, sunday: 6 };

/** The working time: the one place that says which days are worked and for how long. */
export function workingTime(settings: Pick<Settings, "hours_per_day" | "days_per_week">): (day: number) => number {
  const minutes = Math.min(24, Math.max(1, settings.hours_per_day)) * 60;
  const perWeek = Math.min(7, Math.max(1, settings.days_per_week));
  return (day) => (fromMonday(day) < perWeek ? minutes : 0);
}

type Plan = { days: [number, number][] } | "unscheduled" | "overdue";

/** Plans `remaining` minutes of a task with these dates (day numbers) from `today` on. */
export function spread(minutesOn: (day: number) => number, today: number, start: number | null, due: number | null, remaining: number): Plan {
  if (start === null && due === null) {
    return "unscheduled";
  }
  if (due !== null && due < today) {
    return "overdue";
  }
  if (start !== null && due !== null) {
    const begin = Math.max(start, today);
    const end = Math.min(due, begin + SPAN_MAX);
    const weights: [number, number][] = [];
    for (let d = begin; d <= end; d++) {
      const m = minutesOn(d);
      if (m > 0) {
        weights.push([d, m]);
      }
    }
    const total = weights.reduce((sum, [, m]) => sum + m, 0);
    if (total === 0) {
      return { days: [[due, remaining]] };
    }
    return { days: weights.map(([d, m]) => [d, (remaining * m) / total]) };
  }
  const out: [number, number][] = [];
  let left = remaining;
  if (due !== null) {
    for (let d = due, walked = 0; left > 0 && d >= today && walked <= SPAN_MAX; d--, walked++) {
      const m = minutesOn(d);
      if (m > 0) {
        const part = Math.min(left, m);
        out.push([d, part]);
        left -= part;
      }
    }
    if (left > 0) {
      const first = out[out.length - 1];
      if (first) {
        first[1] += left;
      } else {
        out.push([due, left]);
      }
    }
    return { days: out.reverse() };
  }
  const begin = Math.max(start ?? today, today);
  for (let d = begin, walked = 0; left > 0 && walked <= SPAN_MAX; d++, walked++) {
    const m = minutesOn(d);
    if (m > 0) {
      const part = Math.min(left, m);
      out.push([d, part]);
      left -= part;
    }
  }
  if (left > 0) {
    const last = out[out.length - 1];
    if (last) {
      last[1] += left;
    } else {
      out.push([begin, left]);
    }
  }
  return { days: out };
}

export function workloadReport(host: WorkloadHost, input: WorkloadInput): WorkloadReport {
  const settings = host.settings();
  const minutesOn = workingTime(settings);
  const todayText = host.today();
  const today = index(todayText);
  const weeks = input.weeks ?? WEEKS_DEFAULT;
  if (!Number.isInteger(weeks) || weeks < 1 || weeks > WEEKS_MAX) {
    host.fail("invalid", `Show 1 to ${String(WEEKS_MAX)} weeks.`, "weeks", "workload-weeks");
  }
  const askedText = input.from?.trim().toLowerCase();
  const asked = askedText === undefined || askedText === "" || askedText === "today" ? today : askedText === "yesterday" ? today - 1 : index(askedText);
  const weekStart = input.week_start ?? settings.week_start;
  const from = asked - ((fromMonday(asked) - START[weekStart] + 7) % 7);
  const to = from + weeks * 7 - 1;
  const groupBy: WorkloadGroupBy = input.group_by ?? "none";
  const scope = input.project === undefined || input.project === null || input.project.trim() === "" ? null : new Set(host.subtree(host.project(input.project)).map((p) => p.id));
  const query = input.query?.trim() ?? "";
  const matching = query === "" ? null : host.matching(query);

  const inWeek: [FakeTask, number][][] = Array.from({ length: weeks }, () => []);
  const byGroup: Map<string, number>[] = Array.from({ length: weeks }, () => new Map<string, number>());
  const info = new Map<string, { name: string; hue?: Hue }>();
  const unscheduled: [FakeTask, number][] = [];
  const overdue: [FakeTask, number][] = [];
  let withoutEstimate = 0;
  const day = (text: string | null) => (text === null ? null : index(text));
  // A parent whose subtasks have estimates counts only through them.
  const estimatedParents = new Set(host.tasks().flatMap((each) => (each.parentId !== null && (each.estimateMin ?? 0) > 0 ? [each.parentId] : [])));
  for (const task of host.tasks()) {
    const project = host.projectOf(task);
    if (estimatedParents.has(task.id) || !host.open(task) || project.state !== "active" || (scope !== null && !scope.has(task.projectId)) || (matching !== null && !matching.has(host.keyOf(task)))) {
      continue;
    }
    const start = day(task.startDate);
    const due = day(task.dueDate);
    if (task.estimateMin === null) {
      if ((start !== null || due !== null) && (start === null || start <= to) && (due === null || due >= Math.max(from, today))) {
        withoutEstimate++;
      }
      continue;
    }
    const remaining = Math.max(0, task.estimateMin - task.spentMin);
    if (remaining <= 0) {
      continue;
    }
    const plan = spread(minutesOn, today, start, due, remaining);
    if (plan === "unscheduled") {
      unscheduled.push([task, remaining]);
      continue;
    }
    if (plan === "overdue") {
      overdue.push([task, remaining]);
      continue;
    }
    const perWeek = new Map<number, number>();
    for (const [d, m] of plan.days) {
      if (d >= from && d <= to) {
        const w = Math.floor((d - from) / 7);
        perWeek.set(w, (perWeek.get(w) ?? 0) + m);
      }
    }
    let groups: string[] = [];
    if (groupBy === "project") {
      if (!info.has(project.key)) {
        info.set(project.key, { name: project.name, hue: project.hue });
      }
      groups = [project.key];
    } else if (groupBy === "label") {
      const labels = host.labels(task);
      if (labels.length === 0) {
        if (!info.has("")) {
          info.set("", { name: "" });
        }
        groups = [""];
      } else {
        for (const label of labels) {
          const key = fold(label.name);
          if (!info.has(key)) {
            info.set(key, { name: label.name, hue: label.hue });
          }
          if (!groups.includes(key)) {
            groups.push(key);
          }
        }
      }
    }
    for (const [w, m] of [...perWeek.entries()].sort((a, b) => a[0] - b[0])) {
      inWeek[w]?.push([task, m]);
      for (const g of groups) {
        const map = byGroup[w];
        map?.set(g, (map.get(g) ?? 0) + m / groups.length);
      }
    }
  }

  const taskOf = (task: FakeTask, minutes: number): WorkloadTask => ({
    key: host.keyOf(task),
    title: task.title,
    project: host.projectOf(task).key,
    ...(task.startDate === null ? {} : { start_date: task.startDate }),
    ...(task.dueDate === null ? {} : { due_date: task.dueDate }),
    remaining_hours: hours(Math.max(0, (task.estimateMin ?? 0) - task.spentMin)),
    hours: hours(minutes),
    version: task.version,
  });
  const listed = (parts: [FakeTask, number][]) =>
    [...parts]
      .sort((a, b) => b[1] - a[1] || (host.keyOf(a[0]) < host.keyOf(b[0]) ? -1 : 1))
      .slice(0, TASKS_MAX)
      .map(([task, m]) => taskOf(task, m));
  const outside = (parts: [FakeTask, number][]): WorkloadOutside => ({ count: parts.length, hours: hours(parts.reduce((sum, p) => sum + p[1], 0)), tasks: listed(parts) });

  const groups: WorkloadGroup[] = [...info.entries()]
    .map(([key, each]) => ({ key, name: each.name, ...(each.hue === undefined ? {} : { hue: each.hue }), hours: hours(byGroup.reduce((sum, map) => sum + (map.get(key) ?? 0), 0)) }))
    .sort((a, b) => Number(a.key === "") - Number(b.key === "") || b.hours - a.hours || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0));

  let plannedAll = 0;
  let capacityAll = 0;
  let overWeeks = 0;
  const outWeeks: WorkloadWeek[] = inWeek.map((parts, w) => {
    const start = from + w * 7;
    const end = start + 6;
    let capacity = 0;
    let workingDays = 0;
    for (let d = Math.max(start, today); d <= end; d++) {
      const m = minutesOn(d);
      if (m > 0) {
        capacity += m;
        workingDays++;
      }
    }
    const planned = parts.reduce((sum, p) => sum + p[1], 0);
    const plannedH = hours(planned);
    const capacityH = hours(capacity);
    const over = plannedH > capacityH;
    if (over) {
      overWeeks++;
    }
    plannedAll += planned;
    capacityAll += capacity;
    const map = byGroup[w] ?? new Map<string, number>();
    return {
      start: dayOf(start),
      end: dayOf(end),
      working_days: workingDays,
      capacity_hours: capacityH,
      planned_hours: plannedH,
      over,
      over_hours: over ? round2(plannedH - capacityH) : 0,
      segments: groups.flatMap((g) => {
        const m = map.get(g.key);
        return m === undefined ? [] : [{ key: g.key, hours: hours(m) }];
      }),
      task_count: parts.length,
      tasks: listed(parts),
    };
  });

  const csv = input.csv
    ? csvOf(
        ["week_start", "week_end", "working_days", "capacity_hours", "planned_hours", "over", "tasks", ...groups.map((g) => g.name)],
        outWeeks.map((w) => [w.start, w.end, String(w.working_days), String(w.capacity_hours), String(w.planned_hours), String(w.over), String(w.task_count), ...groups.map((g) => String(w.segments.find((s) => s.key === g.key)?.hours ?? 0))]),
      )
    : undefined;
  return {
    from: dayOf(from),
    to: dayOf(to),
    today: todayText,
    hours_per_day: settings.hours_per_day,
    days_per_week: settings.days_per_week,
    week_start: weekStart,
    group_by: groupBy,
    groups,
    weeks: outWeeks,
    planned_hours: hours(plannedAll),
    capacity_hours: hours(capacityAll),
    over_weeks: overWeeks,
    unscheduled: outside(unscheduled),
    overdue: outside(overdue),
    without_estimate: withoutEstimate,
    ...(csv === undefined ? {} : { csv }),
  };
}
