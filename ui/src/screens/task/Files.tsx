// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { Download, ExternalLink, File, FileCode, FileImage, FileText, History, Image as ImageIcon, MoreHorizontal, Paperclip, Trash2, Upload } from "lucide-react";
import { useEffect, useRef, useState, type DragEvent, type ReactNode } from "react";
import { Button, Dialog as PopoverDialog, DialogTrigger, Menu, MenuTrigger, useLocale } from "react-aria-components";

import { classes } from "../../classes";
import { Dialog } from "../../components/Dialog";
import { FitPopover } from "../../components/FitPopover";
import { MenuEntries } from "../../components/ContextMenu";
import { useToasts } from "../../components/Toasts";
import { type Attachment, type FileKind, type FileVersion, type FileVersionChange } from "../../generated/ops";
import { errorToast, failureText, useCall, useCommand, useOp, useUndo } from "../../data/hooks";
import { useTimeZone } from "../../data/zone";
import { useT } from "../../i18n/I18n";
import {
  attachBrowserFiles,
  attachDrop,
  chooseAndAttach,
  chooseVersion,
  dropTargetAt,
  imageUrl,
  inApp,
  thumbnailUrl,
  onDesktopDrop,
  openAttachment,
  ownerKey,
  saveAttachment,
  uploadBrowserVersion,
  type Attached,
  type FileOwner,
} from "../../ipc/files";
import { attachmentMarkdown, editorDropAt } from "./MarkdownField";
import styles from "./TaskPanel.module.css";

/** A size in bytes as people read it: "12 KB", "3.4 MB". */
export function useSizeFormat(): (bytes: number) => string {
  const { locale } = useLocale();
  return (bytes) => {
    const units = ["byte", "kilobyte", "megabyte", "gigabyte"] as const;
    let value = bytes;
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
      value /= 1024;
      unit += 1;
    }
    return new Intl.NumberFormat(locale, { style: "unit", unit: units[unit], unitDisplay: "short", maximumFractionDigits: unit === 0 ? 0 : 1 }).format(value);
  };
}

/** A moment as people read it, in the workspace's time zone. */
function useMoment(): (at: string) => string {
  const { locale } = useLocale();
  const zone = useTimeZone();
  const format = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short", ...(zone === undefined ? {} : { timeZone: zone }) });
  return (at) => format.format(new Date(at));
}

/** The choice made in the same-name prompt, kept until the app is closed: `true` for new versions. */
let rememberedChoice: boolean | undefined;

/** Forgets the choice remembered for this session (for tests). */
export function forgetSameNameChoice(): void {
  rememberedChoice = undefined;
}

/**
 * Asks, for files whose names are attached already, whether they are new
 * versions of those files or separate files; the person may keep the answer
 * for the rest of the session. Returns the question to render, and `choose`,
 * which resolves `true` for new versions, `false` for separate files and
 * `null` when the person cancels.
 */
export function useSameNameChoice(): { choose: (names: readonly string[], existing: readonly string[]) => Promise<boolean | null>; prompt: ReactNode } {
  const t = useT();
  const [asking, setAsking] = useState<{ names: string[]; resolve: (choice: boolean | null) => void } | null>(null);
  const [remember, setRemember] = useState(false);
  const choose = (names: readonly string[], existing: readonly string[]) => {
    const same = names.filter((name) => existing.includes(name));
    if (same.length === 0) {
      return Promise.resolve(false);
    }
    if (rememberedChoice !== undefined) {
      return Promise.resolve(rememberedChoice);
    }
    return new Promise<boolean | null>((resolve) => {
      setRemember(false);
      setAsking({ names: same, resolve });
    });
  };
  const answer = (choice: boolean | null) => {
    if (choice !== null && remember) {
      rememberedChoice = choice;
    }
    asking?.resolve(choice);
    setAsking(null);
  };
  const prompt = (
    <Dialog
      title={t("files-same-name-title")}
      isOpen={asking !== null}
      onOpenChange={(open) => {
        if (!open) {
          answer(null);
        }
      }}
      footer={
        <>
          <Button className="btn" onPress={() => { answer(false); }}>
            {t("files-same-name-separate")}
          </Button>
          <Button className="btn primary" autoFocus onPress={() => { answer(true); }}>
            {t("files-same-name-version")}
          </Button>
        </>
      }
    >
      <p className={styles.promptText}>{t("files-same-name", { count: asking?.names.length ?? 1, name: asking?.names[0] ?? "" })}</p>
      <label className={styles.promptCheck}>
        <input
          type="checkbox"
          className="check"
          checked={remember}
          onChange={(event) => {
            setRemember(event.target.checked);
          }}
        />
        {t("files-same-name-remember")}
      </label>
    </Dialog>
  );
  return { choose, prompt };
}

/** Tells what an attach did: a toast for the files attached, one per failure. */
function useReportAttached(): (attached: Attached) => void {
  const t = useT();
  const toasts = useToasts();
  return (attached) => {
    const versions = attached.files.filter((change) => change.new_version === true);
    const added = attached.files.length - versions.length;
    if (added > 0) {
      toasts.show({ tone: "info", text: t("files-attached", { count: added }) });
    }
    for (const change of versions) {
      toasts.show({ tone: "info", text: change.unchanged === true ? t("files-version-unchanged", { name: change.file.name }) : t("files-version-uploaded", { name: change.file.name }) });
    }
    for (const failure of attached.failed) {
      toasts.show({ tone: "error", text: t("files-attach-failed", { name: failure.name }), detail: failureText(t, failure.error) });
    }
  };
}

/**
 * Attaching files to a task or a wiki page: in the app, the system's file
 * chooser; in a browser, the page's own file field. Both ask first when a
 * file's name is one of `existing`. Returns the button's action and the
 * hidden field (with that question) to render.
 */
export function useAttach(owner: FileOwner, existing: readonly string[] = []): { attach: () => void; field: ReactNode; busy: boolean } {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const report = useReportAttached();
  const sameName = useSameNameChoice();
  const input = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  const run = (work: Promise<Attached>) => {
    setBusy(true);
    work.then(report, (error: unknown) => {
      toasts.show(errorToast(t, error));
    }).finally(() => {
      setBusy(false);
    });
  };
  return {
    busy,
    attach: () => {
      if (inApp()) {
        run(chooseAndAttach(owner, (names) => sameName.choose(names, existing)));
      } else {
        input.current?.click();
      }
    },
    field: inApp() ? (
      sameName.prompt
    ) : (
      <>
        <input
          ref={input}
          type="file"
          multiple
          hidden
          data-attach-field={ownerKey(owner)}
          aria-label={t("files-attach")}
          onChange={(event) => {
            const files = [...(event.target.files ?? [])];
            event.target.value = "";
            if (files.length > 0) {
              void sameName.choose(files.map((file) => file.name), existing).then((asVersion) => {
                if (asVersion !== null) {
                  run(attachBrowserFiles(call, owner, files, asVersion));
                }
              });
            }
          }}
        />
        {sameName.prompt}
      </>
    ),
  };
}

/**
 * Files dragged onto a task's panel or a wiki page: from the desktop through
 * the app's drop handler (the app keeps the paths), or in a browser as the
 * page's own files. The element that takes them carries `data-drop-task`
 * with {@link ownerKey}. A file whose name is one of `existing` asks first
 * whether it is a new version or a separate file. Returns whether files are
 * over it, the handlers for a browser, and the question to render.
 */
export function useFileDrop(owner: FileOwner, enabled: boolean, existing: readonly string[] = []) {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const report = useReportAttached();
  const sameName = useSameNameChoice();
  const [over, setOver] = useState(false);
  const key = ownerKey(owner);
  // Read when a drop lands, without listening again for every change.
  const latest = useRef({ existing, choose: sameName.choose });
  useEffect(() => {
    latest.current = { existing, choose: sameName.choose };
  });

  useEffect(() => {
    if (!enabled || !inApp()) {
      return;
    }
    return onDesktopDrop((event) => {
      if (event.kind === "leave") {
        setOver(false);
        return;
      }
      const target: FileOwner = key.startsWith("page:") ? { page: key.slice("page:".length) } : key;
      const here = dropTargetAt(event.x, event.y) === key;
      if (event.kind !== "drop") {
        setOver(here);
        return;
      }
      setOver(false);
      if (here) {
        // Dropped on an editor of this task or page, the files also go in its text as links, as when pasted.
        const insert = editorDropAt(event.x, event.y, target);
        latest.current
          .choose(event.names, latest.current.existing)
          .then((asVersion) => (asVersion === null ? null : attachDrop(event.id, target, asVersion)))
          .then(
          (attached) => {
            if (attached === null) {
              return;
            }
            report(attached);
            if (insert && attached.files.length > 0) {
              insert(attached.files.map((change) => attachmentMarkdown(change.file)).join(" "));
            }
          },
          (error: unknown) => {
            toasts.show(errorToast(t, error));
          },
        );
      }
    });
  }, [enabled, key, t, toasts, report]);

  const hasFiles = (event: DragEvent) => event.dataTransfer.types.includes("Files");
  const handlers =
    enabled && !inApp()
      ? {
          onDragOver: (event: DragEvent) => {
            if (hasFiles(event)) {
              event.preventDefault();
              setOver(true);
            }
          },
          onDragLeave: (event: DragEvent) => {
            if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
              setOver(false);
            }
          },
          onDrop: (event: DragEvent) => {
            if (!hasFiles(event)) {
              return;
            }
            event.preventDefault();
            setOver(false);
            const files = [...event.dataTransfer.files];
            void sameName.choose(files.map((file) => file.name), existing).then((asVersion) => {
              if (asVersion === null) {
                return;
              }
              attachBrowserFiles(call, owner, files, asVersion).then(report, (error: unknown) => {
                toasts.show(errorToast(t, error));
              });
            });
          },
        }
      : {};
  return { over, handlers, prompt: sameName.prompt };
}

function KindIcon({ kind }: { kind: FileKind }) {
  switch (kind) {
    case "image":
      return <FileImage className="ic muted" />;
    case "text":
      return <FileText className="ic muted" />;
    case "executable":
      return <FileCode className="ic muted" />;
    default:
      return <File className="ic muted" />;
  }
}

/** An attached image: from the app's `gk-file:` protocol, or in a browser from its content. */
export function AttachedImage({ file, className }: { file: Attachment; className?: string | undefined }) {
  const app = inApp();
  const content = useOp("file.read", { attachment: file.id }, { enabled: !app });
  const source = app ? imageUrl(file.id, file.sha256) : content.data?.data_base64 === undefined ? undefined : `data:${file.mime};base64,${content.data.data_base64}`;
  if (source === undefined) {
    return <span className={classes(styles.thumb, className)} />;
  }
  return <img className={classes(styles.thumb, className)} src={source} alt={file.name} draggable={false} />;
}

/**
 * An attached image's thumbnail, made by the engine: in the app from
 * `gk-file:`; in a browser, which can't reach the app's cache, the image's
 * content drawn at the thumbnail's size. An image without one (one the
 * engine can't read) shows the kind's icon.
 */
export function Thumbnail({ file }: { file: Attachment }) {
  const app = inApp();
  const [broken, setBroken] = useState(false);
  const thumb = useOp("file.thumbnail", { attachment: file.id }, { enabled: !app });
  const content = useOp("file.read", { attachment: file.id }, { enabled: !app && thumb.isSuccess });
  if (broken || thumb.isError) {
    return <KindIcon kind={file.kind} />;
  }
  if (app) {
    return (
      <img
        className={styles.thumb}
        src={thumbnailUrl(file.id, file.sha256)}
        alt={file.name}
        draggable={false}
        data-thumbnail=""
        onError={() => {
          setBroken(true);
        }}
      />
    );
  }
  const data = content.data?.data_base64;
  if (!thumb.data || data === undefined) {
    return <span className={styles.thumb} />;
  }
  return (
    <img
      className={styles.thumb}
      src={`data:${file.mime};base64,${data}`}
      alt={file.name}
      width={thumb.data.width}
      height={thumb.data.height}
      draggable={false}
      data-thumbnail={`${String(thumb.data.width)}x${String(thumb.data.height)}`}
    />
  );
}

/** The images a card can show as its cover, as the engine takes them. */
const COVER_TYPES = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"]);

/** Uploading a new version of `file`: in the app from the system's chooser, in a browser from a file field made for the purpose. */
function useUploadVersion(file: Attachment): () => void {
  const t = useT();
  const call = useCall();
  const toasts = useToasts();
  const { undo } = useUndo();
  const report = (change: FileVersionChange | null) => {
    if (change === null) {
      return;
    }
    if (change.unchanged === true) {
      toasts.show({ tone: "info", text: t("files-version-unchanged", { name: file.name }) });
      return;
    }
    const pruned = change.pruned?.length ?? 0;
    toasts.show({
      tone: "info",
      text: t("files-version-uploaded", { name: file.name }),
      ...(pruned > 0 ? { detail: t("files-version-pruned", { count: pruned }) } : {}),
      action: { label: t("toast-undo"), run: undo },
    });
  };
  const fail = (error: unknown) => {
    toasts.show(errorToast(t, error));
  };
  return () => {
    if (inApp()) {
      chooseVersion(file.id).then(report, fail);
      return;
    }
    // Not part of the page, so the section keeps one file field.
    const picker = document.createElement("input");
    picker.type = "file";
    picker.addEventListener("change", () => {
      const chosen = picker.files?.[0];
      if (chosen) {
        uploadBrowserVersion(call, file.id, chosen).then(report, fail);
      }
    });
    picker.click();
  };
}

/** The versions of `file`, newest first: each with its date, size and who uploaded it; download, restore or delete it. */
function VersionList({ file, readOnly }: { file: Attachment; readOnly: boolean }) {
  const t = useT();
  const toasts = useToasts();
  const size = useSizeFormat();
  const moment = useMoment();
  const app = inApp();
  const listed = useOp("file.versions", { attachment: file.id });
  const restore = useCommand("file.restore_version");
  const remove = useCommand("file.delete_version");
  const { undo } = useUndo();
  const fail = (error: unknown) => {
    toasts.show(errorToast(t, error));
  };
  const who = (version: FileVersion) => (version.added_by.kind === "user" ? t("comment-me") : version.added_by.name);
  return (
    <div className={styles.versions}>
      <h3 className={classes("caption", styles.versionsHead)}>{t("files-versions-title", { name: file.name })}</h3>
      {listed.isError && <p className={classes("faint", styles.small)}>{failureText(t, listed.error)}</p>}
      <ul className={styles.versionList} aria-label={t("files-versions-title", { name: file.name })}>
        {(listed.data?.versions ?? []).map((version) => (
          <li key={version.id} className={styles.versionRow} data-version={version.number}>
            <span className={classes("num", styles.versionNumber)}>{t("files-version-short", { number: version.number })}</span>
            <span className={classes("grow", styles.versionMeta)}>
              <span className={styles.small}>{t("files-version-meta", { time: moment(version.created_at), size: size(version.size), who: who(version) })}</span>
              {version.current === true && <span className="chip outline">{t("files-version-current")}</span>}
            </span>
            <span className={styles.versionActions}>
              <Button
                className="btn flat sm"
                isDisabled={!app}
                aria-label={t("files-version-download-named", { number: version.number })}
                onPress={() => {
                  saveAttachment(file.id, version.number).catch(fail);
                }}
              >
                <Download className="ic s" />
                {t("files-version-download")}
              </Button>
              {version.current !== true && (
                <>
                  <Button
                    className="btn flat sm"
                    isDisabled={readOnly || restore.isPending}
                    aria-label={t("files-version-restore-named", { number: version.number })}
                    onPress={() => {
                      restore.mutate(
                        { attachment: file.id, version: version.number },
                        {
                          onSuccess: (change) => {
                            if (change.unchanged !== true) {
                              toasts.show({ tone: "info", text: t("files-version-restored", { number: version.number, name: file.name }), action: { label: t("toast-undo"), run: undo } });
                            }
                          },
                        },
                      );
                    }}
                  >
                    <History className="ic s" />
                    {t("files-version-restore")}
                  </Button>
                  <Button
                    className="btn flat sm danger"
                    isDisabled={readOnly || remove.isPending}
                    aria-label={t("files-version-delete-named", { number: version.number })}
                    onPress={() => {
                      // Deleting for good is confirmed by the app's own dialog.
                      remove.mutate(
                        { attachment: file.id, version: version.number },
                        {
                          onSuccess: () => {
                            toasts.show({ tone: "info", text: t("files-version-deleted", { number: version.number, name: file.name }) });
                          },
                        },
                      );
                    }}
                  >
                    <Trash2 className="ic s" />
                    {t("files-version-delete")}
                  </Button>
                </>
              )}
            </span>
          </li>
        ))}
      </ul>
      {listed.data && <p className={classes("faint", styles.small)}>{t("files-versions-keep", { count: listed.data.keep })}</p>}
    </div>
  );
}

/** The versions popover of `file`, opened from its version badge or its menu. */
function VersionsPopover({ file, readOnly, isOpen, onOpenChange }: { file: Attachment; readOnly: boolean; isOpen: boolean; onOpenChange: (open: boolean) => void }) {
  const t = useT();
  const moment = useMoment();
  const number = file.version ?? 1;
  return (
    <DialogTrigger isOpen={isOpen} onOpenChange={onOpenChange}>
      <Button className={classes("btn flat sm", styles.versionBadge)} aria-label={t("files-versions-named", { name: file.name, number })}>
        <span className="num">{t("files-version-short", { number })}</span>
        <span className={classes("faint", styles.small)}>{moment(file.version_at ?? file.created_at)}</span>
      </Button>
      <FitPopover placement="bottom end" offset={4}>
        <PopoverDialog className={classes(styles.versionsDialog)} aria-label={t("files-versions-title", { name: file.name })}>
          <VersionList file={file} readOnly={readOnly} />
        </PopoverDialog>
      </FitPopover>
    </DialogTrigger>
  );
}

/** One attached file: a thumbnail or an icon, its name and size, its version; open, save, upload a new version, see its versions, use as the card's cover, remove. */
export function FileRow({ file, readOnly }: { file: Attachment; readOnly: boolean }) {
  const t = useT();
  const toasts = useToasts();
  const size = useSizeFormat();
  const uploadVersion = useUploadVersion(file);
  const [versionsOpen, setVersionsOpen] = useState(false);
  const versioned = (file.versions ?? 1) > 1 || (file.version ?? 1) > 1;
  const remove = useCommand("file.delete", { undoable: t("files-removed", { name: file.name }) });
  const cover = useCommand("file.cover", { undoable: file.cover === true ? t("files-cover-cleared") : t("files-cover-set", { name: file.name }) });
  // Only images attached to the task itself can be its card's cover.
  const coverable = file.task !== "" && file.comment === undefined && file.page === undefined && COVER_TYPES.has(file.mime);
  const [preview, setPreview] = useState(false);
  const image = file.kind === "image";
  const app = inApp();
  const fail = (error: unknown) => {
    toasts.show(errorToast(t, error));
  };
  const open = () => {
    if (image) {
      setPreview((shown) => !shown);
    } else if (app && file.kind !== "executable") {
      openAttachment(file.id).catch(fail);
    } else if (app) {
      saveAttachment(file.id).catch(fail);
    }
  };
  return (
    <div className={styles.fileBlock} data-file={file.name}>
      <div className={classes("item", styles.row)}>
        <Button className={classes(styles.rowMain)} onPress={open}>
          {/* Named by its text; the spaces keep the parts apart in the name. */}
          {image ? <Thumbnail file={file} /> : <KindIcon kind={file.kind} />}
          <span className="truncate grow">{file.name}</span>{" "}
          {file.cover === true && <span className="chip outline">{t("files-cover")}</span>}{" "}
          <span className={classes("num faint", styles.small)}>{size(file.size)}</span>
        </Button>
        {(versioned || versionsOpen) && <VersionsPopover file={file} readOnly={readOnly} isOpen={versionsOpen} onOpenChange={setVersionsOpen} />}
        <MenuTrigger>
          <Button className="btn flat icon sm" aria-label={t("files-menu", { name: file.name })}>
            <MoreHorizontal className="ic s" />
          </Button>
          <FitPopover className="menuPopover" placement="bottom end" offset={4}>
            <Menu className="menu" aria-label={t("files-menu", { name: file.name })}>
              <MenuEntries
                entries={[
                  {
                    id: "open",
                    label: t("files-open"),
                    icon: <ExternalLink className="ic s" />,
                    disabled: !app || file.kind === "executable",
                    run: () => {
                      openAttachment(file.id).catch(fail);
                    },
                  },
                  {
                    id: "save",
                    label: t("files-save"),
                    icon: <Download className="ic s" />,
                    disabled: !app,
                    run: () => {
                      saveAttachment(file.id).catch(fail);
                    },
                  },
                  {
                    id: "upload-version",
                    label: t("files-version-upload"),
                    icon: <Upload className="ic s" />,
                    disabled: readOnly,
                    run: uploadVersion,
                  },
                  {
                    id: "versions",
                    label: t("files-versions-open"),
                    icon: <History className="ic s" />,
                    run: () => {
                      setVersionsOpen(true);
                    },
                  },
                  ...(coverable
                    ? [
                        {
                          id: "cover",
                          label: file.cover === true ? t("files-stop-cover") : t("files-use-as-cover"),
                          icon: <ImageIcon className="ic s" />,
                          disabled: readOnly,
                          run: () => {
                            cover.mutate(file.cover === true ? { task: file.task } : { task: file.task, attachment: file.id });
                          },
                        },
                      ]
                    : []),
                  "separator",
                  {
                    id: "remove",
                    label: t("files-remove"),
                    icon: <Trash2 className="ic s" />,
                    disabled: readOnly,
                    run: () => {
                      remove.mutate({ attachment: file.id });
                    },
                  },
                ]}
              />
            </Menu>
          </FitPopover>
        </MenuTrigger>
      </div>
      {image && preview && <AttachedImage file={file} className={styles.preview} />}
    </div>
  );
}

/** The files of a task (its key) or a wiki page (`{ page }`), with Attach in the section's header. */
export function FilesSection({ task, files, readOnly }: { task: FileOwner; files: readonly Attachment[]; readOnly: boolean }) {
  const t = useT();
  const { attach, field, busy } = useAttach(
    task,
    files.map((file) => file.name),
  );
  return (
    <section className={styles.section} aria-label={t("files-title")}>
      <div className={styles.sectionHead}>
        <span className="caption grow">{t("files-title")}</span>
        <Button className="btn flat icon sm" isDisabled={readOnly || busy} aria-label={t("files-attach")} onPress={attach}>
          <Paperclip className="ic s" />
        </Button>
        {field}
      </div>
      {files.length === 0 ? (
        <p className={classes("faint", styles.small, styles.emptyNote)}>{t("files-none")}</p>
      ) : (
        files.map((file) => <FileRow key={file.id} file={file} readOnly={readOnly} />)
      )}
    </section>
  );
}
