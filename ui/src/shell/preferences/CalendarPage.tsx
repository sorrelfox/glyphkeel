// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Button } from "react-aria-components";

import { classes } from "../../classes";
import { Switch } from "../../components/Switch";
import { useToasts } from "../../components/Toasts";
import { failureText, useCall, useOp } from "../../data/hooks";
import { opPrefix } from "../../data/queries";
import { useFailureToast } from "../../data/safety";
import { type CalendarFeed, type CalendarFeedSaveInput, type CalendarOptions } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { choosesFiles, openCalendarFolder, saveCalendarFeedInFolder } from "../../ipc/transfer";
import { useMomentFormat } from "../../screens/task/Activity";
import safety from "../../screens/safety/Safety.module.css";
import { Group, NumberSetting, Row } from "../PreferenceRows";
import styles from "../Preferences.module.css";

/** The options a feed has as checkboxes, in the order shown. */
const FLAGS = ["spans", "milestones", "versions", "sprints", "alarms", "hide_titles"] as const;
type Flag = (typeof FLAGS)[number];

/** A feed being made or changed. */
interface Draft {
  id?: string;
  name: string;
  query: string;
  options: CalendarOptions;
  /** The folder the person chose; absent: the workspace's exports folder. */
  folder?: string;
  enabled: boolean;
  allowPlaintext: boolean;
}

const NEW_FEED: Draft = { name: "", query: "is:open has:due", options: {}, enabled: true, allowPlaintext: false };

function draftOf(feed: CalendarFeed): Draft {
  return {
    id: feed.id,
    name: feed.name,
    query: feed.query,
    options: feed.options,
    ...(feed.folder === undefined ? {} : { folder: feed.folder }),
    enabled: feed.enabled,
    allowPlaintext: feed.plaintext_allowed === true,
  };
}

function inputOf(draft: Draft): Omit<CalendarFeedSaveInput, "folder"> & { folder?: string } {
  return {
    ...(draft.id === undefined ? {} : { id: draft.id }),
    name: draft.name,
    query: draft.query,
    options: draft.options,
    enabled: draft.enabled,
    allow_plaintext: draft.allowPlaintext,
    ...(draft.folder === undefined ? {} : { folder: draft.folder }),
  };
}

/**
 * Preferences, Calendar feeds: each feed is a query whose tasks' dates are
 * written to an .ics file that a calendar program subscribes to, kept up to
 * date while the app runs. A feed's file can be copied as a path or shown
 * in its folder; feeds are made and changed in a form below the list. The
 * feed of an encrypted workspace is not encrypted, so titles in it need
 * the person's consent, or are hidden.
 */
export function CalendarPage() {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const fail = useFailureToast();
  const queryClient = useQueryClient();
  const moment = useMomentFormat();
  const feeds = useOp("calendar.feed.list", {});
  const [draft, setDraft] = useState<Draft | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const refresh = () => void queryClient.invalidateQueries({ queryKey: opPrefix("calendar.feed.list") });
  const encrypted = feeds.data?.encrypted === true;

  const finish = (saved: Promise<unknown>) => {
    setBusy(true);
    setProblem(null);
    saved.then(
      (result) => {
        setBusy(false);
        if (result !== null) {
          setDraft(null);
          refresh();
          toasts.show({ tone: "info", text: t("calendar-feed-saved") });
        }
      },
      (error: unknown) => {
        setBusy(false);
        setProblem(failureText(t, error));
      },
    );
  };
  const save = (current: Draft) => {
    finish(call("calendar.feed.save", inputOf(current)));
  };
  const saveInFolder = (current: Draft) => {
    const input = inputOf(current);
    delete input.folder;
    finish(saveCalendarFeedInFolder(input));
  };
  const remove = (feed: CalendarFeed) => {
    call("calendar.feed.delete", { id: feed.id }).then(() => {
      refresh();
      toasts.show({ tone: "info", text: t("calendar-feed-deleted", { name: feed.name }) });
    }, fail);
  };
  const copy = (feed: CalendarFeed) => {
    navigator.clipboard.writeText(feed.file).then(
      () => {
        toasts.show({ tone: "info", text: t("calendar-feed-path-copied") });
      },
      () => undefined,
    );
  };
  const status = (feed: CalendarFeed): string => {
    if (!feed.enabled) return t("calendar-feed-status-off");
    if (feed.held_back === true) return t("calendar-feed-status-held");
    if (feed.error !== undefined) return t("calendar-feed-status-error", { error: feed.error });
    if (feed.written_at !== undefined) return t("calendar-feed-status-written", { at: moment(feed.written_at) });
    return t("calendar-feed-status-waiting");
  };

  return (
    <>
      <Group title={t("calendar-feeds-title")} lead={<p className={classes("faint", safety.small)}>{t("calendar-feeds-about")}</p>}>
        {feeds.isError && <p className="faint">{failureText(t, feeds.error)}</p>}
        {encrypted && (
          <p className={classes(safety.small, safety.soon)} role="note">
            {t("calendar-feeds-encrypted")}
          </p>
        )}
        {feeds.data?.items.length === 0 && <Row label={t("calendar-feeds-none")} />}
        {feeds.data?.items.map((feed) => (
          <Row key={feed.id} label={feed.name} about={feed.query}>
            <span className={classes(safety.small)} data-feed={feed.name}>
              <span className={classes("selectable", safety.path)} data-testid="feed-file">
                {feed.file}
              </span>
              <span className={classes("faint", feed.error !== undefined && safety.bad)} role="status">
                {" "}
                {status(feed)}
              </span>
            </span>
            <Button className="btn sm" onPress={() => { copy(feed); }}>
              {t("calendar-feed-copy-path")}
            </Button>
            {choosesFiles() && (
              <Button className="btn sm" onPress={() => void openCalendarFolder(feed.id).catch(fail)}>
                {t("calendar-feed-open-folder")}
              </Button>
            )}
            <Button className="btn sm" aria-label={t("calendar-feed-edit-named", { name: feed.name })} onPress={() => { setProblem(null); setDraft(draftOf(feed)); }}>
              {t("calendar-feed-edit")}
            </Button>
            <Button className="btn sm danger" aria-label={t("calendar-feed-delete-named", { name: feed.name })} onPress={() => { remove(feed); }}>
              {t("calendar-feed-delete")}
            </Button>
          </Row>
        ))}
        {draft === null && (
          <Row label={t("calendar-feed-new")} about={t("calendar-feed-new-about")}>
            <Button className="btn" onPress={() => { setProblem(null); setDraft(NEW_FEED); }}>
              {t("calendar-feed-new")}
            </Button>
          </Row>
        )}
      </Group>
      {draft !== null && (
        <FeedForm
          draft={draft}
          encrypted={encrypted}
          defaultFolder={feeds.data?.default_folder ?? ""}
          busy={busy}
          problem={problem}
          onChange={setDraft}
          onSave={save}
          onSaveInFolder={saveInFolder}
          onCancel={() => { setDraft(null); setProblem(null); }}
        />
      )}
      <Group title={t("calendar-setup-title")}>
        <Row label={t("calendar-setup-gnome")} about={t("calendar-setup-gnome-steps")} />
        <Row label={t("calendar-setup-thunderbird")} about={t("calendar-setup-thunderbird-steps")} />
        <Row label={t("calendar-setup-evolution")} about={t("calendar-setup-evolution-steps")} />
      </Group>
    </>
  );
}

function FeedForm({
  draft,
  encrypted,
  defaultFolder,
  busy,
  problem,
  onChange,
  onSave,
  onSaveInFolder,
  onCancel,
}: {
  draft: Draft;
  encrypted: boolean;
  defaultFolder: string;
  busy: boolean;
  problem: string | null;
  onChange: (draft: Draft) => void;
  onSave: (draft: Draft) => void;
  onSaveInFolder: (draft: Draft) => void;
  onCancel: () => void;
}) {
  const t = useT();
  const setFlag = (flag: Flag, on: boolean) => {
    const options: CalendarOptions = { ...draft.options, [flag]: on };
    onChange({ ...draft, options });
  };
  const titlesShown = draft.options.hide_titles !== true;
  return (
    <Group title={t(draft.id === undefined ? "calendar-feed-new" : "calendar-feed-edit-title")}>
      <form
        aria-label={t(draft.id === undefined ? "calendar-feed-new" : "calendar-feed-edit-title")}
        onSubmit={(event) => {
          event.preventDefault();
          onSave(draft);
        }}
      >
        <Row label={t("calendar-feed-field-name")}>
          <span className="field">
            <input
              aria-label={t("calendar-feed-field-name")}
              value={draft.name}
              maxLength={100}
              required
              onChange={(event) => {
                onChange({ ...draft, name: event.target.value });
              }}
            />
          </span>
        </Row>
        <Row label={t("calendar-feed-query")} about={t("calendar-feed-query-about")}>
          <span className="field">
            <input
              aria-label={t("calendar-feed-query")}
              className="mono"
              value={draft.query}
              onChange={(event) => {
                onChange({ ...draft, query: event.target.value });
              }}
            />
          </span>
        </Row>
        <Row label={t("calendar-feed-holds")}>
          <span className={styles.checks} role="group" aria-label={t("calendar-feed-holds")}>
            {FLAGS.map((flag) => (
              <label key={flag} className={safety.check}>
                <input
                  type="checkbox"
                  className="check"
                  checked={draft.options[flag] === true}
                  onChange={(event) => {
                    setFlag(flag, event.target.checked);
                  }}
                />
                <span>{t(`calendar-feed-option-${flag.replace("_", "-")}`)}</span>
              </label>
            ))}
          </span>
        </Row>
        <Row label={t("calendar-feed-closed-days")} about={t("calendar-feed-closed-days-about")}>
          <NumberSetting
            label={t("calendar-feed-closed-days")}
            value={draft.options.closed_days ?? 0}
            min={0}
            max={365}
            unit={t("calendar-feed-days", { count: draft.options.closed_days ?? 0 })}
            onSave={(days) => {
              onChange({ ...draft, options: { ...draft.options, closed_days: days } });
            }}
          />
        </Row>
        <Row label={t("calendar-feed-folder")} about={t("calendar-feed-folder-about")}>
          <span className={classes("selectable", safety.path, safety.small)} data-testid="feed-folder">
            {draft.folder ?? defaultFolder}
          </span>
          {draft.folder !== undefined && (
            <Button
              className="btn sm"
              onPress={() => {
                const next = { ...draft };
                delete next.folder;
                onChange(next);
              }}
            >
              {t("calendar-feed-folder-default")}
            </Button>
          )}
        </Row>
        <Row label={t("calendar-feed-enabled")}>
          <Switch
            aria-label={t("calendar-feed-enabled")}
            isSelected={draft.enabled}
            onChange={(enabled) => {
              onChange({ ...draft, enabled });
            }}
          />
        </Row>
        {encrypted && titlesShown && (
          <Row label={t("calendar-feed-plaintext-row")} about={t("calendar-feed-plaintext-about")}>
            <label className={safety.check}>
              <input
                type="checkbox"
                className="check"
                checked={draft.allowPlaintext}
                onChange={(event) => {
                  onChange({ ...draft, allowPlaintext: event.target.checked });
                }}
              />
              <span>{t("calendar-feed-plaintext-allow")}</span>
            </label>
          </Row>
        )}
        {problem !== null && (
          <p className={classes(safety.small, safety.bad)} role="alert">
            {problem}
          </p>
        )}
        <div className={styles.formButtons}>
          <Button className="btn" onPress={onCancel}>
            {t("calendar-feed-cancel")}
          </Button>
          {choosesFiles() && (
            <Button className="btn" isDisabled={busy || draft.name.trim() === ""} onPress={() => { onSaveInFolder(draft); }}>
              {t("calendar-feed-save-in-folder")}
            </Button>
          )}
          <Button type="submit" className="btn primary" isDisabled={busy || draft.name.trim() === ""}>
            {t("calendar-feed-save")}
          </Button>
        </div>
      </form>
    </Group>
  );
}
