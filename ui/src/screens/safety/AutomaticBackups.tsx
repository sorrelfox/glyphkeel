// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Button, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { Select } from "../../components/Select";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { useCall } from "../../data/hooks";
import { opPrefix } from "../../data/queries";
import { useBytes, useFailureToast, useRefreshBackups } from "../../data/safety";
import { type BackupFrequency, type BackupList, type BackupSchedule, type BackupWeekday } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { Group, NumberSetting, Row } from "../../shell/PreferenceRows";
import { useMomentFormat } from "../task/Activity";
import styles from "./Safety.module.css";

const FREQUENCIES: readonly BackupFrequency[] = ["off", "daily", "weekly"];
const WEEKDAYS: readonly BackupWeekday[] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
/** The time a schedule gets when the person first sets one. */
const FIRST_TIME = "03:00";

/** The weekday names in the person's language: 2024-01-01 was a Monday. */
function useWeekdayName(): (day: BackupWeekday) => string {
  const { locale } = useLocale();
  const format = new Intl.DateTimeFormat(locale, { weekday: "long", timeZone: "UTC" });
  return (day) => format.format(new Date(Date.UTC(2024, 0, 1 + WEEKDAYS.indexOf(day))));
}

/**
 * Preferences, Data and backups, Automatic backups: how often (off, daily,
 * weekly on a day), at what local time (or at any time once a day has
 * passed), how many daily, weekly and monthly backups are kept, the last
 * automatic backup's result and when the next is due. The backups go to the
 * backup folder above. Each change applies at once; only the person sets
 * this, in the app.
 */
export function AutomaticBackups({ list }: { list: BackupList | undefined }) {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const fail = useFailureToast();
  const refresh = useRefreshBackups();
  const queryClient = useQueryClient();
  const moment = useMomentFormat();
  const bytes = useBytes();
  const weekday = useWeekdayName();
  const [running, setRunning] = useState(false);
  if (list === undefined) {
    return null;
  }
  const schedule = list.schedule;
  const save = (next: BackupSchedule) => {
    call("backup.schedule.update", { schedule: next }).then(() => {
      refresh();
      void queryClient.invalidateQueries({ queryKey: opPrefix("settings.get") });
    }, fail);
  };
  const runNow = () => {
    setRunning(true);
    call("backup.run", {}).then(
      (run) => {
        setRunning(false);
        refresh();
        if (run.backup !== undefined) {
          toasts.show({ tone: "info", text: t("backup-made", { name: run.backup.name }) });
        }
      },
      (error: unknown) => {
        setRunning(false);
        refresh();
        fail(error);
      },
    );
  };
  const off = schedule.frequency === "off";
  const last = list.last_automatic;
  return (
    <Group title={t("backups-auto-title")} lead={<p className={classes("faint", styles.small)}>{t("backups-auto-about")}</p>}>
      <Row label={t("backups-auto-frequency")}>
        <Select<BackupFrequency>
          label={t("backups-auto-frequency")}
          options={FREQUENCIES.map((id) => ({ id, label: t(`backups-auto-frequency-${id}`) }))}
          value={schedule.frequency}
          onChange={(frequency) => {
            save({ ...schedule, frequency, keep_weekly: frequency === "weekly" ? Math.max(1, schedule.keep_weekly) : schedule.keep_weekly });
          }}
        />
      </Row>
      {schedule.frequency === "weekly" && (
        <Row label={t("backups-auto-weekday")}>
          <Select<BackupWeekday>
            label={t("backups-auto-weekday")}
            options={WEEKDAYS.map((id) => ({ id, label: weekday(id) }))}
            value={schedule.weekday}
            onChange={(day) => {
              save({ ...schedule, weekday: day });
            }}
          />
        </Row>
      )}
      {!off && (
        <Row label={t("backups-auto-at-time")} about={t(schedule.time === undefined ? "backups-auto-any-time-about" : "backups-auto-at-time-about")}>
          <Switch
            aria-label={t("backups-auto-at-time")}
            isSelected={schedule.time !== undefined}
            onChange={(on) => {
              const next: BackupSchedule = { ...schedule, time: FIRST_TIME };
              if (!on) {
                delete next.time;
              }
              save(next);
            }}
          />
          {schedule.time !== undefined && (
            <span className={classes("field", styles.time)}>
              <input
                type="time"
                aria-label={t("backups-auto-time")}
                defaultValue={schedule.time}
                key={schedule.time}
                onBlur={(event) => {
                  const value = event.target.value;
                  if (/^\d\d:\d\d$/.test(value) && value !== schedule.time) {
                    save({ ...schedule, time: value });
                  }
                }}
              />
            </span>
          )}
        </Row>
      )}
      <Row label={t("backups-auto-keep-daily")}>
        <NumberSetting label={t("backups-auto-keep-daily")} value={schedule.keep_daily} min={1} max={366} unit={t("backups-auto-unit", { count: schedule.keep_daily })} onSave={(keep_daily) => { save({ ...schedule, keep_daily }); }} />
      </Row>
      <Row label={t("backups-auto-keep-weekly")} about={t("backups-auto-keep-weekly-about")}>
        <NumberSetting label={t("backups-auto-keep-weekly")} value={schedule.keep_weekly} min={schedule.frequency === "weekly" ? 1 : 0} max={260} unit={t("backups-auto-unit", { count: schedule.keep_weekly })} onSave={(keep_weekly) => { save({ ...schedule, keep_weekly }); }} />
      </Row>
      <Row label={t("backups-auto-keep-monthly")} about={t("backups-auto-keep-monthly-about")}>
        <NumberSetting label={t("backups-auto-keep-monthly")} value={schedule.keep_monthly} min={0} max={120} unit={t("backups-auto-unit", { count: schedule.keep_monthly })} onSave={(keep_monthly) => { save({ ...schedule, keep_monthly }); }} />
      </Row>
      <Row label={t("backups-auto-last")}>
        <span className={classes("num", last !== undefined && !last.ok && styles.bad)} data-testid="last-automatic" role="status">
          {last === undefined
            ? t("backups-never")
            : last.ok
              ? t(last.missed ? "backups-auto-last-missed" : "backups-auto-last-ok", { at: moment(last.at), size: bytes(last.size ?? 0) })
              : t("backups-auto-last-failed", { at: moment(last.at), error: last.error ?? "" })}
        </span>
      </Row>
      <Row label={t("backups-auto-next")}>
        <span className="num" data-testid="next-backup">
          {list.next_backup_at === undefined ? t("backups-auto-next-off") : moment(list.next_backup_at)}
        </span>
      </Row>
      <Row label={t("backups-auto-run")} about={t("backups-auto-run-about")}>
        <Button className="btn" isDisabled={running} onPress={runNow}>
          {t(running ? "backups-making" : "backups-auto-run")}
        </Button>
      </Row>
    </Group>
  );
}
