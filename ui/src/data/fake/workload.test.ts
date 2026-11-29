// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it } from "vitest";

import { type DashboardChange, type DashboardShow, type TaskChange, type WorkloadReport, type WorkloadWeek } from "../../generated/ops";
import { FakeError, FakeWorkspace } from "./engine";
import { seed } from "./seed";
import { spread, workingTime } from "./workload";

// The same cases as the engine's tests, with the clock on Monday 23
// November 2026: the fake must give the engine's numbers.
const START = new Date(2026, 10, 23, 9, 0);

function workspace() {
  const ws = new FakeWorkspace(seed(START), () => START);
  ws.call("project.create", { name: "Yard", key: "ZZ" });
  return ws;
}

// eslint-disable-next-line @typescript-eslint/no-unnecessary-type-parameters -- a typed view of an untyped answer
function call<T>(ws: FakeWorkspace, op: string, input: unknown = {}): T {
  return ws.call(op, input).output as T;
}

function task(ws: FakeWorkspace, title: string, extra: Record<string, unknown>): string {
  return call<TaskChange>(ws, "task.create", { project: "ZZ", title, ...extra }).task.key;
}

function week(report: WorkloadReport, start: string): WorkloadWeek {
  const found = report.weeks.find((w) => w.start === start);
  if (!found) {
    throw new Error(`no week ${start}`);
  }
  return found;
}

const hoursOf = (w: WorkloadWeek, key: string) => w.tasks.find((t) => t.key === key)?.hours;

const day = (text: string) => Math.round(Date.parse(`${text}T00:00:00Z`) / 86_400_000);

describe("the workload of the in-memory engine", () => {
  it("spreads work over working days only, and fills the days before a due date", () => {
    const on = workingTime({ hours_per_day: 8, days_per_week: 5 });
    const today = day("2026-11-23");
    expect(spread(on, today, day("2026-11-27"), day("2026-11-30"), 960)).toEqual({ days: [[day("2026-11-27"), 480], [day("2026-11-30"), 480]] });
    expect(spread(on, today, null, day("2026-12-01"), 1200)).toEqual({ days: [[day("2026-11-27"), 240], [day("2026-11-30"), 480], [day("2026-12-01"), 480]] });
    expect(spread(on, today, null, day("2026-11-24"), 1200)).toEqual({ days: [[day("2026-11-23"), 720], [day("2026-11-24"), 480]] });
    expect(spread(on, today, day("2026-11-02"), null, 600)).toEqual({ days: [[day("2026-11-23"), 480], [day("2026-11-24"), 120]] });
    expect(spread(on, today, day("2026-11-28"), day("2026-11-29"), 60)).toEqual({ days: [[day("2026-11-29"), 60]] });
    expect(spread(on, today, null, null, 60)).toBe("unscheduled");
    expect(spread(on, today, null, day("2026-11-20"), 60)).toBe("overdue");
  });

  it("takes logged time off and flags a week over capacity", () => {
    const ws = workspace();
    const a = task(ws, "Across the weekend", { start_date: "2026-11-27", due_date: "2026-11-30", estimate: "16h" });
    ws.call("time.log", { key: a, duration: "4h" });
    const big = task(ws, "Too much", { due_date: "2026-11-27", estimate: "50h" });
    const r = call<WorkloadReport>(ws, "report.workload", { project: "ZZ", weeks: 2 });
    expect(r.from).toBe("2026-11-23");
    expect(hoursOf(week(r, "2026-11-23"), a)).toBe(6);
    expect(hoursOf(week(r, "2026-11-30"), a)).toBe(6);
    expect(hoursOf(week(r, "2026-11-23"), big)).toBe(50);
    const first = week(r, "2026-11-23");
    expect(first.capacity_hours).toBe(40);
    expect(first.planned_hours).toBe(56);
    expect(first.over).toBe(true);
    expect(first.over_hours).toBe(16);
    expect(week(r, "2026-11-30").over).toBe(false);
    expect(r.over_weeks).toBe(1);
  });

  it("follows the working week, lists unscheduled and overdue work apart, and groups", () => {
    const ws = workspace();
    ws.call("settings.update", { hours_per_day: 6, days_per_week: 4 });
    task(ws, "No dates", { estimate: "3h" });
    task(ws, "Overdue", { due_date: "2026-11-20", estimate: "2h" });
    task(ws, "No estimate", { due_date: "2026-11-25" });
    const r = call<WorkloadReport>(ws, "report.workload", { project: "ZZ", weeks: 1, group_by: "project" });
    expect(r.weeks[0]?.capacity_hours).toBe(24);
    expect(r.weeks[0]?.working_days).toBe(4);
    expect(r.unscheduled).toMatchObject({ count: 1, hours: 3 });
    expect(r.overdue).toMatchObject({ count: 1, hours: 2 });
    expect(r.without_estimate).toBe(1);
    task(ws, "Today", { start_date: "2026-11-23", due_date: "2026-11-23", estimate: "90m" });
    const grouped = call<WorkloadReport>(ws, "report.workload", { project: "ZZ", weeks: 1, group_by: "project", csv: true });
    expect(grouped.groups).toEqual([{ key: "ZZ", name: "Yard", hue: grouped.groups[0]?.hue, hours: 1.5 }]);
    expect(grouped.weeks[0]?.segments).toEqual([{ key: "ZZ", hours: 1.5 }]);
    expect(grouped.csv).toBe("week_start,week_end,working_days,capacity_hours,planned_hours,over,tasks,Yard\r\n2026-11-23,2026-11-29,4,24,1.5,false,1,1.5\r\n");
  });

  it("counts a parent with estimated subtasks only through them", () => {
    const ws = workspace();
    const today = { start_date: "2026-11-23", due_date: "2026-11-23" };
    const p = task(ws, "Parent", { ...today, estimate: "10h" });
    ws.call("time.log", { key: p, duration: "2h" });
    const a = task(ws, "Sized", { ...today, estimate: "3h", parent: p });
    task(ws, "Unsized", { ...today, parent: p });
    const q = task(ws, "Other parent", { ...today, estimate: "4h" });
    task(ws, "Under Q", { ...today, parent: q });
    const r = call<WorkloadReport>(ws, "report.workload", { project: "ZZ", weeks: 1 });
    const w = r.weeks[0] as WorkloadWeek;
    expect(w.planned_hours).toBe(7);
    expect(hoursOf(w, a)).toBe(3);
    expect(hoursOf(w, q)).toBe(4);
    expect(hoursOf(w, p)).toBeUndefined();
    expect(r.without_estimate).toBe(2);
  });

  it("refuses weeks out of range, and the widget shows this week", () => {
    const ws = workspace();
    expect(() => ws.call("report.workload", { weeks: 27 })).toThrow(FakeError);
    task(ws, "This week", { start_date: "2026-11-24", due_date: "2026-11-25", estimate: "6h" });
    const made = call<DashboardChange>(ws, "dashboard.create", { name: "Load", project: "ZZ", widgets: [{ kind: "workload" }] });
    const shown = call<DashboardShow>(ws, "dashboard.show", { dashboard: made.dashboard.id });
    const report = call<WorkloadReport>(ws, "report.workload", { project: "ZZ", weeks: 1 });
    expect(shown.widgets[0]?.workload).toEqual(report);
    expect(report.weeks[0]?.planned_hours).toBe(6);
  });
});
