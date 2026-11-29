// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { App } from "../../App";
import { fakeTransport } from "../../data/fake/transport";
import { createClient } from "../../data/transport";
import { type TaskChange, type WorkloadReport } from "../../generated/ops";

afterEach(() => {
  cleanup();
  localStorage.clear();
});

const plain = (text: string | null | undefined) => (text ?? "").replace(/[⁨⁩]/g, "");

describe("the workload report", () => {
  it("shows the weeks as a chart and as a table, flags a week over capacity and lists its tasks", async () => {
    const transport = fakeTransport();
    const today = ((await transport.call("report.workload", { weeks: 1 })) as WorkloadReport).today;
    // Far more than a week holds, due today: the week is over capacity.
    const big = ((await transport.call("task.create", { project: "PER", title: "Too much", due_date: today, estimate: "200h" })) as TaskChange).task;
    const report = (await transport.call("report.workload", { project: "PER", weeks: 6 })) as WorkloadReport;
    expect(report.weeks[0]?.over).toBe(true);
    render(<App start={{ titleBar: "app", locale: "en-US" }} client={createClient(transport)} path="/reports?report=workload&project=PER" />);
    await screen.findByRole("tab", { name: "Workload", selected: true });
    const chart = await screen.findByRole("group", { name: /Planned work against capacity per week/ });
    expect(document.querySelectorAll("[data-workload-week][data-over]").length).toBeGreaterThan(0);
    expect(document.querySelectorAll("[data-line=capacity]")).toHaveLength(6);
    expect(document.querySelectorAll("[data-bar=over]").length).toBeGreaterThan(0);
    fireEvent.keyDown(chart, { key: "Home" });
    await waitFor(() => {
      expect(plain(document.querySelector("[data-chart-readout]")?.textContent)).toMatch(/^.+: [\d.,]+ hr planned of [\d.,]+ hr, Over by [\d.,]+ hr, \d+ tasks?$/);
    });

    fireEvent.click(screen.getByRole("switch", { name: "Show as a table" }));
    const table = await screen.findByRole("table", { name: /Planned work against capacity/ });
    expect(within(table).getAllByRole("row")).toHaveLength(7);
    const first = within(table).getAllByRole("row")[1];
    expect(plain(first?.textContent)).toMatch(/Over by/);
    fireEvent.click(within(first as HTMLElement).getByRole("button", { name: /Show \d+ tasks?/ }));
    const tasks = await screen.findByRole("table", { name: /Tasks of the week/ });
    expect(within(tasks).getByRole("button", { name: new RegExp(`^${big.key}`) })).toBeDefined();
    fireEvent.click(within(tasks).getByRole("button", { name: new RegExp(`Move the due date of .?${big.key}`) }));
    expect(await screen.findByRole("dialog", { name: new RegExp(`^Due date of .?${big.key}`) })).toBeDefined();
  });

  it("shows this week's load on a dashboard in words as well as a meter", async () => {
    const transport = fakeTransport();
    const today = ((await transport.call("report.workload", { weeks: 1 })) as WorkloadReport).today;
    await transport.call("task.create", { project: "PER", title: "Today", start_date: today, due_date: today, estimate: "3h" });
    await transport.call("dashboard.create", { name: "Load", project: "PER", widgets: [{ kind: "workload" }] });
    render(<App start={{ titleBar: "app", locale: "en-US" }} client={createClient(transport)} path="/dashboards" />);
    const meter = await screen.findByRole("img", { name: /planned of/ });
    expect(plain(meter.getAttribute("aria-label"))).toMatch(/\d+ hr planned of [\d.,]+ hr, /);
    expect(document.querySelector("[data-load-state]")?.textContent).toMatch(/free|Over by|No working time/);
  });
});
