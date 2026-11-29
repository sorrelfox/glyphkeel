// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { FolderGit2, RefreshCw, Trash2 } from "lucide-react";
import { useState } from "react";
import { Button } from "react-aria-components";

import { classes } from "../../classes";
import { Select } from "../../components/Select";
import { useToasts } from "../../components/Toasts";
import { type Project } from "../../data/catalog";
import { branchName, canPickFolders, chooseRepository, DEFAULT_TEMPLATE, guessKind } from "../../data/git";
import { errorToast, useCall, useCommand, useOp } from "../../data/hooks";
import { opPrefix } from "../../data/queries";
import { type Repository, type WebKind } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { useMomentFormat } from "../task/Activity";
import styles from "./Project.module.css";

const KINDS: readonly WebKind[] = ["forgejo", "gitea", "gitlab", "github"];
const NONE = "none";


/** A text field that saves on Enter or when it loses the focus, if it changed. */
function SavedText({ label, value, placeholder, onSave }: { label: string; value: string; placeholder?: string; onSave: (value: string) => void }) {
  const [text, setText] = useState(value);
  const [seen, setSeen] = useState(value);
  if (value !== seen) {
    setSeen(value);
    setText(value);
  }
  const save = () => {
    if (text.trim() !== value) {
      onSave(text.trim());
    }
  };
  return (
    <span className="field grow">
      <input
        aria-label={label}
        value={text}
        placeholder={placeholder}
        onChange={(event) => {
          setText(event.target.value);
        }}
        onBlur={save}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            save();
          }
        }}
      />
    </span>
  );
}

function RepositoryItem({ project, repository }: { project: Project; repository: Repository }) {
  const t = useT();
  const toasts = useToasts();
  const moment = useMomentFormat();
  const update = useCommand("git.repo_update");
  const remove = useCommand("git.repo_remove", { undoable: t("git-repository-removed") });
  const kind: WebKind | typeof NONE = repository.web?.kind ?? NONE;
  const suggested = repository.suggested_web_base;
  const setWeb = (next: WebKind | typeof NONE, base: string | undefined) => {
    if (next === NONE) {
      update.mutate({ project: project.key, repository: repository.id, clear: ["web"] });
    } else if (base !== undefined && base !== "") {
      update.mutate({ project: project.key, repository: repository.id, web_kind: next, web_base: base });
    }
  };
  const status =
    repository.scan_error !== undefined
      ? t("git-scan-failed", { error: repository.scan_error })
      : repository.scanned_at === undefined
        ? t("git-not-scanned")
        : t("git-scanned", { time: moment(repository.scanned_at), count: repository.commits });
  return (
    <li className={styles.repository} data-repository={repository.name}>
      <div className={styles.repositoryHead}>
        <FolderGit2 className="ic muted" aria-hidden="true" />
        <span className="grow">
          <span className="truncate">{repository.name}</span>{" "}
          <span className={classes("faint", "truncate")} title={repository.path}>
            {repository.path ?? t("git-folder-not-here")}
          </span>
        </span>
        {canPickFolders() && (
          <Button
            className="btn sm flat"
            onPress={() => {
              chooseRepository(project.key, repository.id).catch((error: unknown) => {
                toasts.show(errorToast(t, error));
              });
            }}
          >
            {t(repository.path === undefined ? "git-choose-folder" : "git-change-folder")}
          </Button>
        )}
        <Button
          className="btn sm flat icon"
          aria-label={t("git-remove-repository", { name: repository.name })}
          onPress={() => {
            remove.mutate({ project: project.key, repository: repository.id });
          }}
        >
          <Trash2 className="ic s" />
        </Button>
      </div>
      <p className={classes("faint", repository.scan_error !== undefined && styles.error)}>{status}</p>
      <div className={styles.addRow}>
        <Select<WebKind | typeof NONE>
          label={t("git-web-kind")}
          value={kind}
          onChange={(next) => {
            setWeb(next, repository.web?.base ?? suggested);
          }}
          options={[{ id: NONE, label: t("git-host-none") }, ...KINDS.map((each) => ({ id: each, label: t(`git-host-${each}`) }))]}
        />
        {kind !== NONE && (
          <SavedText
            label={t("git-web-address")}
            value={repository.web?.base ?? ""}
            placeholder={suggested ?? t("git-web-address-placeholder")}
            onSave={(base) => {
              setWeb(kind, base);
            }}
          />
        )}
      </div>
      {kind === NONE && suggested !== undefined && (
        <p className="faint">
          {t("git-web-suggested", { base: suggested })}{" "}
          <Button
            className="btn sm"
            onPress={() => {
              setWeb(guessKind(suggested), suggested);
            }}
          >
            {t("git-web-use-suggested")}
          </Button>
        </p>
      )}
    </li>
  );
}

/**
 * A project's git setting: the repositories on this computer whose commits
 * show with the tasks they mention, each with an optional web home for
 * links, and the template of the project's branch names. Only the person
 * sets these; agents read them.
 */
export function GitSettings({ project }: { project: Project }) {
  const t = useT();
  const toasts = useToasts();
  const call = useCall();
  const client = useQueryClient();
  const settings = useOp("git.get", { project: project.key });
  const add = useCommand("git.repo_add");
  const template = useCommand("git.branch_template", { undoable: t("git-template-changed") });
  const [path, setPath] = useState("");
  const [scanning, setScanning] = useState(false);
  const repositories = settings.data?.repositories ?? [];
  const current = settings.data?.branch_template ?? "";
  const example = branchName(settings.data?.template, { key: `${project.key}-41`, type: project.types[0]?.name ?? "Task", title: t("git-template-example-title") });
  const scan = () => {
    setScanning(true);
    call("git.scan", { project: project.key })
      .then(async () => {
        await Promise.all((["git.get", "git.commits", "task.search"] as const).map((op) => client.invalidateQueries({ queryKey: opPrefix(op) })));
      })
      .catch((error: unknown) => {
        toasts.show(errorToast(t, error));
      })
      .finally(() => {
        setScanning(false);
      });
  };
  return (
    <div className={styles.form}>
      <section className={styles.list} aria-label={t("git-repositories")}>
        <h3 className={styles.templateHead}>{t("git-repositories")}</h3>
        <p className="faint">{t("git-repositories-about")}</p>
        {settings.data && repositories.length === 0 && <p className="muted">{t("git-repositories-none")}</p>}
        {repositories.length > 0 && (
          <ul className={styles.repositories}>
            {repositories.map((repository) => (
              <RepositoryItem key={repository.id} project={project} repository={repository} />
            ))}
          </ul>
        )}
        <div className={styles.addRow}>
          {canPickFolders() ? (
            <Button
              className="btn"
              onPress={() => {
                chooseRepository(project.key).catch((error: unknown) => {
                  toasts.show(errorToast(t, error));
                });
              }}
            >
              {t("git-add-repository")}
            </Button>
          ) : (
            <form
              className={classes(styles.addRow, "grow")}
              aria-label={t("git-add-repository")}
              onSubmit={(event) => {
                event.preventDefault();
                if (path.trim() !== "") {
                  add.mutate(
                    { project: project.key, path: path.trim() },
                    {
                      onSuccess: () => {
                        setPath("");
                      },
                    },
                  );
                }
              }}
            >
              <span className="field grow">
                <input aria-label={t("git-repository-path")} placeholder={t("git-repository-path")} value={path} onChange={(event) => { setPath(event.target.value); }} />
              </span>
              <button type="submit" className="btn" disabled={path.trim() === "" || add.isPending}>
                {t("git-add-repository")}
              </button>
            </form>
          )}
          {repositories.length > 0 && (
            <Button className="btn flat" isDisabled={scanning} onPress={scan}>
              <RefreshCw className="ic s" />
              {t("git-scan-now")}
            </Button>
          )}
        </div>
      </section>
      <section className={styles.list} aria-label={t("git-branch-template")}>
        <h3 className={styles.templateHead}>{t("git-branch-template")}</h3>
        <div className={styles.addRow}>
          <SavedText
            label={t("git-branch-template")}
            value={current}
            placeholder={DEFAULT_TEMPLATE}
            onSave={(text) => {
              template.mutate({ project: project.key, ...(text === "" ? {} : { template: text }) });
            }}
          />
        </div>
        <p className="faint">{t("git-branch-template-help")}</p>
        <p className="faint" data-branch-example>
          {t("git-branch-template-example", { branch: example })}
        </p>
      </section>
    </div>
  );
}
