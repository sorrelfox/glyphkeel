// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// A working-day calendar: the working days of the week and the holidays,
// of the workspace (in Preferences) or of a project (in its settings, with
// "Schedule automatically"). The critical path and automatic scheduling
// count these working days. Every change applies at once and Undo takes
// it back.

import { Trash2 } from "lucide-react";
import { useState } from "react";
import { Button, ToggleButton, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { errorToast, failureText, useCall, useOp, useUndo } from "../../data/hooks";
import { type Holiday, type Weekday } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { chooseHolidays, choosesFiles, importHolidays, type ImportSource } from "../../ipc/transfer";
import { Group, Row } from "../../shell/PreferenceRows";
import { asDate, firstDayOfWeek } from "../calendar/model";
import styles from "./Project.module.css";

/** The days of the week as the engine names them, from Sunday. */
const WEEK: readonly Weekday[] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
/** 4 January 2026 was a Sunday: the names of the days come from the week after it. */
const A_SUNDAY = Date.UTC(2026, 0, 4);

/** The days of the week in the order of the person's calendar, each with its name. */
function weekdays(locale: string): { day: Weekday; name: string }[] {
  const names = new Intl.DateTimeFormat(locale, { weekday: "long", timeZone: "UTC" });
  const first = firstDayOfWeek(locale);
  return Array.from({ length: 7 }, (_, at) => {
    const n = (first + at) % 7;
    return { day: WEEK[n] ?? "mon", name: names.format(new Date(A_SUNDAY + n * 86_400_000)) };
  });
}

/**
 * The working days and holidays of the workspace, or of `project` with its
 * "Schedule automatically" switch and working days of its own.
 */
export function WorkCalendarSettings({ project }: { project?: string | undefined }) {
  const t = useT();
  const { locale } = useLocale();
  const call = useCall();
  const toasts = useToasts();
  const { undo } = useUndo();
  const calendar = useOp("workdays.get", project === undefined ? {} : { project });
  const [day, setDay] = useState("");
  const [name, setName] = useState("");
  const [path, setPath] = useState("");
  const [importing, setImporting] = useState<{ source: ImportSource; count: number; skipped: number } | null>(null);

  const done = (text: string) => {
    toasts.show({ tone: "info", text, action: { label: t("toast-undo"), run: undo } });
  };
  const failed = (error: unknown) => {
    toasts.show(errorToast(t, error));
  };

  if (calendar.isError) {
    return <p role="alert">{failureText(t, calendar.error)}</p>;
  }
  const data = calendar.data;
  if (!data) {
    return null;
  }
  const working = new Set(data.work_days);
  const own = project === undefined || data.own_work_days === true;
  const setDays = (days: Weekday[]) => {
    const run = project === undefined ? call("settings.update", { work_days: days }) : call("project.update", { project, work_days: days });
    run.then(() => {
      done(t("workdays-changed"));
    }, failed);
  };
  const toggleDay = (weekday: Weekday, on: boolean) => {
    const next = WEEK.filter((each) => (each === weekday ? on : working.has(each)));
    if (next.length > 0) {
      setDays(next);
    }
  };
  const full = new Intl.DateTimeFormat(locale, { weekday: "short", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  const holidays = data.holidays.filter((holiday) => project === undefined || holiday.project === undefined || holiday.project === data.project);

  const add = () => {
    if (day.trim() === "") {
      return;
    }
    call("holiday.add", { ...(project === undefined ? {} : { project }), day, name }).then((change) => {
      setDay("");
      setName("");
      done(t("workdays-holiday-added", { day: full.format(asDate(change.holidays[0]?.day ?? day)) }));
    }, failed);
  };
  const remove = (holiday: Holiday) => {
    call("holiday.delete", { ...(holiday.project === undefined ? {} : { project: holiday.project }), holiday: holiday.id }).then(() => {
      done(t("workdays-holiday-removed", { day: full.format(asDate(holiday.day)) }));
    }, failed);
  };
  const scope = project === undefined ? {} : { project };
  const check = (source: ImportSource) => {
    importHolidays(call, source, { ...scope, dry_run: true }).then((tried) => {
      setImporting({ source, count: tried.holidays.length, skipped: tried.skipped ?? 0 });
    }, failed);
  };
  const choose = () => {
    if (choosesFiles()) {
      chooseHolidays().then((source) => {
        if (source) {
          check(source);
        }
      }, failed);
    } else if (path.trim() !== "") {
      check({ path: path.trim(), name: path.trim() });
    }
  };
  const runImport = () => {
    if (!importing) {
      return;
    }
    importHolidays(call, importing.source, scope).then((change) => {
      setImporting(null);
      done(t("workdays-imported", { count: change.holidays.length }));
    }, failed);
  };

  return (
    <div data-work-calendar={project ?? ""}>
      {project !== undefined && (
        <Group title={t("workdays-scheduling")}>
          <Row label={t("workdays-auto")} about={t("workdays-auto-about")}>
            <Switch
              aria-label={t("workdays-auto")}
              isSelected={data.schedule_automatically === true}
              onChange={(on) => {
                call("project.update", { project, schedule_automatically: on }).then(() => {
                  done(t(on ? "workdays-auto-on" : "workdays-auto-off"));
                }, failed);
              }}
            />
          </Row>
        </Group>
      )}
      <Group title={t("workdays-week")}>
        {project !== undefined && (
          <Row label={t("workdays-own")} about={t("workdays-own-about")}>
            <Switch
              aria-label={t("workdays-own")}
              isSelected={data.own_work_days === true}
              onChange={(on) => {
                if (on) {
                  setDays(data.work_days);
                } else {
                  call("project.update", { project, clear: ["work_days"] }).then(() => {
                    done(t("workdays-changed"));
                  }, failed);
                }
              }}
            />
          </Row>
        )}
        <Row label={t("workdays-days")} about={t("workdays-days-about")}>
          <span className={styles.weekdays} role="group" aria-label={t("workdays-days")}>
            {weekdays(locale).map(({ day: weekday, name: dayName }) => (
              <ToggleButton
                key={weekday}
                className={({ isSelected }) => classes("btn", styles.weekday, isSelected && styles.weekdayOn)}
                isSelected={working.has(weekday)}
                isDisabled={!own || (working.size === 1 && working.has(weekday))}
                onChange={(on) => {
                  toggleDay(weekday, on);
                }}
                data-weekday={weekday}
              >
                {dayName}
              </ToggleButton>
            ))}
          </span>
        </Row>
      </Group>
      <Group title={t("workdays-holidays")}>
        {holidays.length === 0 && (
          <Row label={t("workdays-holidays-none")} />
        )}
        {holidays.map((holiday) => (
          <Row key={holiday.id} label={full.format(asDate(holiday.day))} about={holiday.project === undefined ? holiday.name : t("workdays-holiday-project", { name: holiday.name, project: holiday.project })}>
            {(project === undefined) === (holiday.project === undefined) && (
              <Button className="btn flat icon" aria-label={t("workdays-holiday-remove", { day: full.format(asDate(holiday.day)) })} onPress={() => {
                remove(holiday);
              }}>
                <Trash2 className="ic s" aria-hidden="true" />
              </Button>
            )}
          </Row>
        ))}
        <Row label={t("workdays-holiday-add")}>
          <span className={styles.holidayForm}>
            <input type="date" className="field" aria-label={t("workdays-holiday-day")} value={day} onChange={(event) => {
              setDay(event.target.value);
            }} />
            <input className="field" aria-label={t("workdays-holiday-name")} placeholder={t("workdays-holiday-name")} value={name} maxLength={200} onChange={(event) => {
              setName(event.target.value);
            }} />
            <Button className="btn" isDisabled={day === ""} onPress={add}>
              {t("workdays-holiday-add-button")}
            </Button>
          </span>
        </Row>
        <Row label={t("workdays-import")} about={t("workdays-import-about")}>
          <span className={styles.holidayForm}>
            {!choosesFiles() && (
              <input className="field" aria-label={t("workdays-import-path")} placeholder={t("workdays-import-path")} value={path} onChange={(event) => {
                setPath(event.target.value);
              }} />
            )}
            <Button className="btn" onPress={choose}>
              {t("workdays-import-choose")}
            </Button>
          </span>
        </Row>
        {importing && (
          <Row label={t("workdays-import-found", { count: importing.count, skipped: importing.skipped, file: importing.source.name })}>
            <span className={styles.holidayForm}>
              <Button className="btn" onPress={() => {
                setImporting(null);
              }}>
                {t("dialog-cancel")}
              </Button>
              <Button className="btn primary" isDisabled={importing.count === 0} onPress={runImport}>
                {t("workdays-import-run", { count: importing.count })}
              </Button>
            </span>
          </Row>
        )}
      </Group>
    </div>
  );
}
