// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// Rescheduling a project on the Gantt chart: "Reschedule all…" shows what
// would move so that every task begins after its blockers end, on working
// days, before anything moves; the move is one change that Undo takes back.
// The project's "Schedule automatically" switch sits next to it.

import { useEffect, useState } from "react";
import { Button, useLocale } from "react-aria-components";

import { Dialog } from "../../components/Dialog";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { errorToast, useCall, useUndo } from "../../data/hooks";
import { type MovedTask } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { asDate } from "../calendar/model";
import styles from "./Gantt.module.css";

/** What the preview found: the tasks that would move, or why it can't. */
type Preview = { moved: MovedTask[] } | { error: string } | null;

/** Reschedule all: a preview of the moves, then the moves, for `project`. */
export function RescheduleDialog({ project, onClose }: { project: string; onClose: () => void }) {
  const t = useT();
  const { locale } = useLocale();
  const call = useCall();
  const toasts = useToasts();
  const { undo } = useUndo();
  const [earlier, setEarlier] = useState(false);
  // The preview for the choice it was read for; another choice reads again.
  const [read, setRead] = useState<{ earlier: boolean; preview: Preview }>({ earlier: false, preview: null });
  const preview = read.earlier === earlier ? read.preview : null;
  const setPreview = (next: Preview) => {
    setRead({ earlier, preview: next });
  };
  const [pending, setPending] = useState(false);
  const day = new Intl.DateTimeFormat(locale, { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
  const shown = (d: string | undefined) => (d === undefined ? "" : day.format(asDate(d)));

  useEffect(() => {
    let live = true;
    call("schedule.reschedule", { project, earlier, dry_run: true }).then(
      (result) => {
        if (live) {
          setRead({ earlier, preview: { moved: result.moved } });
        }
      },
      (failure: unknown) => {
        if (live) {
          const toast = errorToast(t, failure);
          setRead({ earlier, preview: { error: [toast.text, toast.detail].filter(Boolean).join(" ") } });
        }
      },
    );
    return () => {
      live = false;
    };
  }, [call, project, earlier, t]);

  const moved = preview !== null && "moved" in preview ? preview.moved : [];
  const run = () => {
    setPending(true);
    call("schedule.reschedule", { project, earlier }).then(
      (result) => {
        toasts.show({ tone: "info", text: t("schedule-rescheduled", { count: result.moved.length }), action: { label: t("toast-undo"), run: undo } });
        onClose();
      },
      (failure: unknown) => {
        setPending(false);
        const toast = errorToast(t, failure);
        setPreview({ error: [toast.text, toast.detail].filter(Boolean).join(" ") });
      },
    );
  };

  return (
    <Dialog
      title={t("schedule-reschedule-title")}
      isOpen
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      footer={
        <>
          <Button className="btn" onPress={onClose}>
            {t("dialog-cancel")}
          </Button>
          <Button className="btn primary" isDisabled={pending || moved.length === 0} onPress={run}>
            {t("schedule-reschedule-run", { count: moved.length })}
          </Button>
        </>
      }
    >
      <div className={styles.baselineForm} data-reschedule="">
        <p>{t("schedule-reschedule-about")}</p>
        <Switch isSelected={earlier} onChange={setEarlier}>
          {t("schedule-reschedule-earlier")}
        </Switch>
        {preview === null && <p className="muted">{t("schedule-reschedule-reading")}</p>}
        {preview !== null && "error" in preview && (
          <p className={styles.baselineError} role="alert">
            {preview.error}
          </p>
        )}
        {preview !== null && "moved" in preview && (
          <>
            <p role="status" data-testid="reschedule-summary">
              {t("schedule-reschedule-summary", { count: preview.moved.length })}
            </p>
            {preview.moved.length > 0 && (
              <ul className={styles.rescheduleList} aria-label={t("schedule-reschedule-list")}>
                {preview.moved.map((task) => (
                  <li key={task.id} data-moved={task.key}>
                    <span className="mono">{task.key}</span>{" "}
                    <span>
                      {t(task.days < 0 ? "schedule-moved-earlier" : "schedule-moved-later", {
                        days: Math.abs(task.days),
                        from: shown(task.start_date ?? task.due_date),
                        to: shown(task.due_date ?? task.start_date),
                      })}
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </>
        )}
      </div>
    </Dialog>
  );
}
