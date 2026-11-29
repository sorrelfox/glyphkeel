<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Time tracking and reports

## Logging time

The **Time** section of a task lists its time entries and their total.

- **Log time** adds an entry: a **Duration** (such as `1h 30m`, `90m`, `1,5h` or
  `1:30`), the **Day** of the work, a **Note** and a **Kind of work**.
- **+30m** logs 30 minutes for today in one click.
- Each entry's menu has **Edit** and **Delete**.

The task's **Spent** field shows the total, and how much is left of the estimate
or how far over it the task is.

## The timer

**Start timer** in a task's Time section, or T, starts the timer on the task.
There is one timer per workspace: starting it on another task stops it on the
first one and logs that time.

- The timer shows in the sidebar while it runs. Click it to open its task.
- **Pause the timer** keeps its time; **Go on with the timer** continues.
- **Stop the timer and log the time** logs an entry on the task. A timer that ran
  under half a minute logs nothing.
- **Start the timer as** a kind of work, so the entry gets it.

A timer still running after 8 hours gets a reminder. Change that in Preferences ›
Time › **Remind about a running timer after**; 0 never reminds. A
[status rule](rules.md) can stop the timer when a task enters a status, such as
*Done*.

The command line shares the same timer: `glyphkeel timer start TM-41`,
`glyphkeel timer status`, `glyphkeel timer stop`.

## Kinds of work

Kinds of work, such as *Development*, *Design* or *Meeting*, mark time entries,
and the time report groups by them. Manage them in Preferences › Time › **Kinds
of work**. A kind that entries use is archived rather than deleted: it is no
longer offered, and its entries keep it.

## Reminders

Set a task's **Reminder** in the task panel:

- **At a time**: a date and time;
- **Before the due date**: a number of days before, at a **Time of day**. Left
  empty, it uses the workspace's reminder time (9:00 unless you change it in
  Preferences › Notifications).

A reminder can have its own text. A reminder on a task without a due date waits
for one.

Reminders show as desktop notifications; **Open** in the notification opens the
task. With Preferences › Notifications › **Show reminders as desktop
notifications** off, they are kept in the app only. Today lists the day's
reminders. If Glyphkeel wasn't running when a reminder was due, it shows the
missed reminder when it starts. Keep it running in the background
([Getting started](getting-started.md#closing-and-running-in-the-background))
so that reminders come on time.

## The time report

**Time report** in the sidebar shows the time logged over a range of days.

- Choose the range with **First day** and **Last day**, or **This week**, **Last
  week**, **This month**, **Last month** or **This year**.
- Narrow it to a **Project** (with **Include sub-projects**) or a **Kind of
  work**.
- **Group by** **Day**, **Week**, **Month**, **Task**, **Project**, **Person** or
  **Kind of work**. Each row shows the time and its **Share of the time**. Time
  logged by agents shows as **Agent**.
- **Export** saves the rows, or the single entries, as CSV.

From the command line: `glyphkeel time report --from 2026-11-01 --to 2026-11-30
--group-by project`.

## Flow reports

**Reports** in the sidebar has three reports, built from the history of your
tasks:

- **Created and closed:** tasks created, closed and reopened in each period, with
  the open tasks at its end;
- **Cumulative flow:** how many tasks were in each status, or each category, at
  the end of each period;
- **Cycle time:** how long tasks took, as **Cycle time** (from the first move into
  progress to the last close) or **Lead time** (from creation to the last
  close), with the median and the 85th and 95th percentiles.

Each report takes a **Period length** (Days, Weeks or Months), a range such as
**Last 30 days**, and filters: **Type**, **Label**, **Version**, a **Query** and
**Done by** (Anyone, People or Agents). **Show as a table** shows the numbers,
and **Export as CSV** saves them.

## Planning reports

Three more tabs of **Reports** help with planning:

- **Velocity:** for each completed sprint of a project, the work it
  **committed** to (what was in it, still open, when it started) against the
  work it **completed** (what was in it at its end and closed during it), with
  the average of the last three sprints. A task carried over to the next
  sprint counts where it was completed. The sprints page links to it with
  **Velocity**, and shows each planned sprint's work against the average as a
  guide.
- **Burn-up:** for a version or a sprint, the **scope** (all the work planned
  for it, so added work shows as a step) and the **completed** work at the end
  of each day, from the history. With three days or more of progress, a
  dashed **forecast** line shows where the present pace leads, and the day it
  meets the scope. The roadmap opens a version's burn-up, and the sprints page
  a sprint's, next to its burndown.
- **Estimate accuracy:** for tasks closed as done in a range of days that have
  both an estimate and logged time, the ratio of time spent to time estimated:
  the median, the share within 20 %, how many ran over or under by more, and
  the tasks furthest off. Group them by type, label, project, kind of work or
  the month they closed. Tasks without an estimate or without logged time are
  left out and counted.

Velocity and burn-up measure work in **Tasks**, **Estimated hours** or a
whole-number or decimal **Number field** such as story points. Each report
reads by keyboard, shows as a table and saves as CSV.

**Show how estimates usually turn out** (Preferences, Time) adds a line under a
task's estimate, such as "Your Bug estimates usually run 1.4× over", from the
last six months of closed tasks of the same type, when there are at least five
of them. It is your own choice and stays on this computer.

```sh
glyphkeel report velocity TM --measure field --field cf.points
glyphkeel report burnup --version 1.0 --project TM
glyphkeel report estimates --project TM --group-by type
```

Agents have the same through MCP: `get_velocity`, `get_burnup` and
`get_estimate_accuracy`.

## Workload

The **Workload** tab of **Reports** shows, week by week, whether the planned
work fits. Each week's bar is the estimated work still to do on open tasks
planned in it; a line marks the week's **capacity**, the working hours there
are: **Hours per day** on each working day (**Days per week**, from Monday),
both from the workspace settings. A week with more work than capacity says
**Over by** so many hours and is drawn with a hatched part above the line.

How a task's work is planned:

- The work still to do is the estimate less the time logged on it, never less
  than nothing.
- Work is planned only from today on. The current week's capacity counts the
  working days left in it, today included; past weeks have none.
- With a start and a due date, the work is spread evenly over the working
  days between them; a 16-hour task from Friday to Monday puts 8 hours on
  each, none on the weekend.
- With only a due date, the work goes on the days just before it: the due day
  first, then backwards, a full working day at a time. What doesn't fit
  between today and the due day goes on the first of those days.
- With only a start date, the same, forwards from the start.
- A task whose subtasks have estimates of their own counts only through
  them: its own estimate and the time logged on it are left out, so the work
  isn't counted twice. A task whose subtasks have no estimates counts as any
  other.
- Tasks with work but no dates are listed as **Unscheduled**, and tasks due
  before today as **Overdue**, under the weeks. Dated tasks without an
  estimate are counted.

Group the weeks **By project** or **By label** to see each bar in stacked
parts; a task with two labels gives half its hours to each. Choose a week to
list its tasks with their hours in that week, and **Move dates** on a task to
change its start and due dates there. **Show as a table** shows the same
figures, and **Export as CSV** saves them. The Gantt chart can show the same
weeks as a strip under its timeline: **Workload** in its toolbar.

```sh
glyphkeel report workload --weeks 8 --project TM --group-by label
```

Agents read it through MCP with `get_workload`.
