// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { FolderSync, RefreshCw } from "lucide-react";
import { useId, useState } from "react";
import { Button } from "react-aria-components";

import { classes } from "../../classes";
import { Dialog } from "../../components/Dialog";
import { useToasts } from "../../components/Toasts";
import { errorToast, useCall, useOp } from "../../data/hooks";
import { OpFailure } from "../../data/transport";
import { type WikiMirror, type WikiSyncResult } from "../../generated/ops";
import { useT, type Translate } from "../../i18n/I18n";
import { choosesFiles, mirrorWiki } from "../../ipc/transfer";
import { useMomentFormat } from "../task/Activity";
import styles from "./Wiki.module.css";

/** Whether a failure says the workspace is encrypted and the files would not be. */
function wantsPlainFiles(error: unknown): boolean {
  return error instanceof OpFailure && error.error.code !== "ipc" && error.error.details?.message_id === "wiki-mirror-encrypted";
}

/** What a sync did, in a line. */
function syncedText(t: Translate, result: WikiSyncResult): string {
  return t("wiki-mirror-synced", { written: result.written, imported: (result.imported ?? []).length + (result.created ?? []).length });
}

/** The pages a mirror waits on the person for: conflicts, and files deleted outside. */
export function mirrorWaits(mirror: WikiMirror | undefined): number {
  return (mirror?.conflicts ?? []).length + (mirror?.missing ?? []).length;
}

/**
 * Mirroring the project's wiki into a folder of Markdown files: the folder,
 * one way or both, when it was last in step, and what waits for the
 * person: pages whose file clashed with a change in the app, and files
 * deleted outside, whose pages go to the trash only when confirmed.
 */
export function MirrorDialog({ project, onOpenPage, onClose }: { project: string; onOpenPage: (id: string) => void; onClose: () => void }) {
  const t = useT();
  const toasts = useToasts();
  const call = useCall();
  const moment = useMomentFormat();
  const status = useOp("wiki.mirror.get", { project });
  const mirror = status.data;
  const mirrored = mirror?.folder !== undefined;
  const [twoWay, setTwoWay] = useState<boolean | null>(null);
  const [plain, setPlain] = useState(false);
  const [askPlain, setAskPlain] = useState(false);
  const [folder, setFolder] = useState("");
  const [busy, setBusy] = useState(false);
  const twoWayId = useId();
  const plainId = useId();
  const folderId = useId();
  const both = twoWay ?? mirror?.two_way === true;

  const done = (result: WikiSyncResult | null) => {
    setBusy(false);
    if (result !== null) {
      toasts.show({ tone: "info", text: syncedText(t, result), ...((result.blocked ?? []).length > 0 ? { detail: t("wiki-mirror-blocked", { count: (result.blocked ?? []).length }) } : {}) });
      void status.refetch();
    }
  };
  const failed = (error: unknown) => {
    setBusy(false);
    if (wantsPlainFiles(error)) {
      setAskPlain(true);
      return;
    }
    toasts.show(errorToast(t, error));
    void status.refetch();
  };
  const choose = (keep: boolean) => {
    setBusy(true);
    const request = { project, twoWay: both, plainFiles: plain };
    const named = keep || choosesFiles() ? undefined : folder.trim();
    (keep && !choosesFiles() ? call("wiki.mirror.update", { project, two_way: both, plain_files: plain }) : mirrorWiki(call, request, named)).then(done, failed);
  };
  const sync = (extra: { delete_missing?: boolean; restore_missing?: boolean } = {}) => {
    setBusy(true);
    call("wiki.sync", { project, ...extra }).then(done, failed);
  };
  const stop = () => {
    setBusy(true);
    call("wiki.mirror.remove", { project }).then(() => {
      setBusy(false);
      toasts.show({ tone: "info", text: t("wiki-mirror-stopped") });
      void status.refetch();
    }, failed);
  };

  return (
    <Dialog
      title={t("wiki-mirror-title")}
      isOpen
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      footer={
        <>
          {mirrored && (
            <Button className="btn flat" onPress={stop} isDisabled={busy}>
              {t("wiki-mirror-stop")}
            </Button>
          )}
          <span className="grow" />
          <Button className="btn" onPress={onClose}>
            {t("wiki-mirror-close")}
          </Button>
        </>
      }
    >
      <div className={styles.form} data-mirror="">
        <p className="muted">{t("wiki-mirror-about")}</p>
        {mirror?.folder !== undefined && (
          <section className={styles.mirrorState} aria-label={t("wiki-mirror-state")}>
            <p>
              <span className={styles.formLabel}>{t("wiki-mirror-folder")}</span> <span className="selectable" data-mirror-folder="">{mirror.folder}</span>
            </p>
            <p className="muted">{mirror.synced_at === undefined ? t("wiki-mirror-never") : t("wiki-mirror-last", { time: moment(mirror.synced_at), count: mirror.files })}</p>
            {mirror.error !== undefined && (
              <p className={styles.error} role="alert">
                {mirror.error}
              </p>
            )}
          </section>
        )}
        <label className={styles.checkRow} htmlFor={twoWayId}>
          <input id={twoWayId} type="checkbox" className="check" checked={both} onChange={(event) => { setTwoWay(event.target.checked); }} />
          <span>
            {t("wiki-mirror-two-way")}
            <span className={classes("faint", styles.small, styles.block)}>{t("wiki-mirror-two-way-about")}</span>
          </span>
        </label>
        {askPlain && (
          <div className={styles.warning} role="alert">
            <p>{t("wiki-mirror-encrypted")}</p>
            <label className={styles.checkRow} htmlFor={plainId}>
              <input id={plainId} type="checkbox" className="check" checked={plain} onChange={(event) => { setPlain(event.target.checked); }} />
              {t("wiki-mirror-plain-files")}
            </label>
          </div>
        )}
        {!choosesFiles() && (
          <label className={styles.formRow} htmlFor={folderId}>
            <span className={styles.formLabel}>{t("wiki-mirror-folder")}</span>
            <span className="field grow">
              <input id={folderId} value={folder} placeholder={mirror?.folder ?? ""} onChange={(event) => { setFolder(event.target.value); }} />
            </span>
          </label>
        )}
        <div className={styles.buttonRow}>
          <Button className="btn primary" onPress={() => { choose(false); }} isDisabled={busy || (askPlain && !plain) || (!choosesFiles() && folder.trim() === "")}>
            <FolderSync className="ic s" />
            {t(mirrored ? "wiki-mirror-choose-other" : "wiki-mirror-choose")}
          </Button>
          {mirrored && (twoWay !== null || askPlain) && (
            <Button className="btn" onPress={() => { choose(true); }} isDisabled={busy || (askPlain && !plain)}>
              {t("wiki-mirror-apply")}
            </Button>
          )}
          {mirrored && (
            <Button className="btn" onPress={() => { sync(); }} isDisabled={busy}>
              <RefreshCw className="ic s" />
              {t("wiki-mirror-sync")}
            </Button>
          )}
        </div>
        {(mirror?.conflicts ?? []).length > 0 && (
          <section aria-label={t("wiki-mirror-conflicts-title")} data-mirror-conflicts="">
            <p>{t("wiki-mirror-conflicts", { count: (mirror?.conflicts ?? []).length })}</p>
            <ul className={styles.importList}>
              {(mirror?.conflicts ?? []).map((page) => (
                <li key={page.id}>
                  <button type="button" className="linkbtn" onClick={() => { onOpenPage(page.id); onClose(); }}>
                    {page.title}
                  </button>
                </li>
              ))}
            </ul>
          </section>
        )}
        {(mirror?.missing ?? []).length > 0 && (
          <section aria-label={t("wiki-mirror-missing-title")} data-mirror-missing="">
            <p>{t("wiki-mirror-missing", { count: (mirror?.missing ?? []).length })}</p>
            <ul className={styles.importList}>
              {(mirror?.missing ?? []).map((page) => (
                <li key={page.id}>{page.title}</li>
              ))}
            </ul>
            <div className={styles.buttonRow}>
              <Button className="btn danger" onPress={() => { sync({ delete_missing: true }); }} isDisabled={busy}>
                {t("wiki-mirror-trash-missing", { count: (mirror?.missing ?? []).length })}
              </Button>
              <Button className="btn" onPress={() => { sync({ restore_missing: true }); }} isDisabled={busy}>
                {t("wiki-mirror-restore-missing")}
              </Button>
            </div>
          </section>
        )}
      </div>
    </Dialog>
  );
}
