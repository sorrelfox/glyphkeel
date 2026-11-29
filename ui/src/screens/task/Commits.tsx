// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { ChevronDown, ChevronRight, Copy, ExternalLink, FolderOpen, GitBranch, GitCommitHorizontal, GitCompare, GitPullRequest, RefreshCw } from "lucide-react";
import { useState } from "react";
import { Button } from "react-aria-components";

import { classes } from "../../classes";
import { useToasts } from "../../components/Toasts";
import { canPickFolders, openRepositoryFolder } from "../../data/git";
import { errorToast, failureText, useCall, useOp } from "../../data/hooks";
import { opPrefix } from "../../data/queries";
import { type Commit, type PullRef, type TaskBranch } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { openLink } from "../../ipc/links";
import { useMomentFormat } from "./Activity";
import styles from "./TaskPanel.module.css";

/** Copies `text` and says so with `done`. */
function useCopy(): (text: string, done: string) => void {
  const toasts = useToasts();
  const t = useT();
  return (text, done) => {
    navigator.clipboard.writeText(text).then(
      () => {
        toasts.show({ tone: "info", text: done });
      },
      () => {
        toasts.show({ tone: "error", text: t("git-copy-failed") });
      },
    );
  };
}

/** A web link of a commit, branch or pull request: open it, or copy it. */
function WebLink({ url, label, icon }: { url: string; label: string; icon: "commit" | "branch" | "compare" | "pull" }) {
  const t = useT();
  const toasts = useToasts();
  const copy = useCopy();
  const Icon = icon === "pull" ? GitPullRequest : icon === "compare" ? GitCompare : ExternalLink;
  return (
    <span className={styles.gitLink} data-link={icon}>
      <Button
        className="btn flat sm"
        onPress={() => {
          openLink(url).catch((error: unknown) => {
            toasts.show(errorToast(t, error));
          });
        }}
      >
        <Icon className="ic s" aria-hidden="true" />
        {label}
      </Button>
      <Button
        className="btn flat icon sm"
        aria-label={t("git-copy-link-of", { what: label })}
        onPress={() => {
          copy(url, t("git-link-copied"));
        }}
      >
        <Copy className="ic s" />
      </Button>
    </span>
  );
}

function Pulls({ pulls }: { pulls: readonly PullRef[] }) {
  const t = useT();
  return (
    <>
      {pulls.map((pull) =>
        pull.url === undefined ? (
          <span key={pull.number} className={classes("faint", styles.small)}>
            {t("git-pull", { number: String(pull.number) })}
          </span>
        ) : (
          <WebLink key={pull.number} url={pull.url} label={t("git-pull", { number: String(pull.number) })} icon="pull" />
        ),
      )}
    </>
  );
}

function CommitRow({ commit }: { commit: Commit }) {
  const t = useT();
  const moment = useMomentFormat();
  const copy = useCopy();
  return (
    <li className={styles.commit} data-commit={commit.hash}>
      <div className={styles.commitHead}>
        <GitCommitHorizontal className="ic s muted" aria-hidden="true" />
        <code className={styles.hash}>{commit.short_hash}</code>
        <Button
          className="btn flat icon sm"
          aria-label={t("git-copy-hash", { hash: commit.short_hash })}
          onPress={() => {
            copy(commit.hash, t("git-hash-copied", { hash: commit.short_hash }));
          }}
        >
          <Copy className="ic s" />
        </Button>
        <span className="truncate grow">{commit.subject}</span>
      </div>
      <div className={classes("faint", styles.small, styles.commitMeta)}>
        <span>{t("git-commit-by", { author: commit.author, time: moment(commit.committed_at) })}</span>
        {commit.branches.map((branch) => (
          <span key={branch} className="chip">
            <GitBranch className="ic s" aria-hidden="true" />
            {branch}
          </span>
        ))}
      </div>
      {(commit.url !== undefined || (commit.pulls ?? []).length > 0) && (
        <div className={styles.commitLinks}>
          {commit.url !== undefined && <WebLink url={commit.url} label={t("git-open-commit")} icon="commit" />}
          <Pulls pulls={commit.pulls ?? []} />
        </div>
      )}
    </li>
  );
}

function BranchRow({ branch }: { branch: TaskBranch }) {
  const t = useT();
  return (
    <li className={styles.commit} data-branch={branch.name}>
      <div className={styles.commitHead}>
        <GitBranch className="ic s muted" aria-hidden="true" />
        <span className="truncate grow">{branch.name}</span>
        {!branch.exists && <span className={classes("faint", styles.small)}>{t("git-branch-not-yet")}</span>}
      </div>
      {(branch.url !== undefined || (branch.pulls ?? []).length > 0) && (
        <div className={styles.commitLinks}>
          {branch.url !== undefined && <WebLink url={branch.url} label={t("git-open-branch")} icon="branch" />}
          {branch.compare_url !== undefined && <WebLink url={branch.compare_url} label={t("git-compare")} icon="compare" />}
          <Pulls pulls={branch.pulls ?? []} />
        </div>
      )}
    </li>
  );
}

/**
 * The commits that mention the task, from the git repositories linked to
 * projects, newest first, and its branches. Collapsed until opened. With
 * a web home set for a repository, commits, branches and pull requests
 * link to its pages; the links open in the system's browser. Nothing here
 * reaches the network: a scan reads the repositories on this computer.
 */
export function CommitsSection({ taskKey, project }: { taskKey: string; project: string }) {
  const t = useT();
  const toasts = useToasts();
  const call = useCall();
  const client = useQueryClient();
  const [open, setOpen] = useState(false);
  const [scanning, setScanning] = useState(false);
  const commits = useOp("git.commits", { task: taskKey }, { enabled: open });
  const settings = useOp("git.get", { project });
  const repositories = settings.data?.repositories ?? [];
  if (settings.data !== undefined && repositories.length === 0 && (commits.data?.total ?? 0) === 0) {
    // No repository linked: nothing to show, as for a task without files.
    return null;
  }
  const scan = () => {
    setScanning(true);
    call("git.scan", { project })
      .then(async () => {
        await Promise.all((["git.commits", "git.get", "task.search"] as const).map((op) => client.invalidateQueries({ queryKey: opPrefix(op) })));
      })
      .catch((error: unknown) => {
        toasts.show(errorToast(t, error));
      })
      .finally(() => {
        setScanning(false);
      });
  };
  const list = commits.data?.commits ?? [];
  const branches = (commits.data?.branches ?? []).filter((branch) => branch.exists || branch.url !== undefined);
  const id = `commits-${taskKey}`;
  return (
    <section className={styles.section} aria-label={t("git-commits-title")} data-commits={taskKey}>
      <div className={styles.sectionHead}>
        <Button
          className={classes("btn flat", styles.disclosure)}
          aria-expanded={open}
          aria-controls={id}
          onPress={() => {
            setOpen(!open);
          }}
        >
          {open ? <ChevronDown className="ic s" /> : <ChevronRight className="ic s" />}
          <span className="caption">{t("git-commits-title")}</span>
        </Button>
        <span className="grow" />
        {commits.data && <span className="count">{commits.data.total}</span>}
      </div>
      {open && (
        <div id={id} className={styles.commits}>
          {commits.isError && <p className={classes("faint", styles.small, styles.emptyNote)}>{failureText(t, commits.error)}</p>}
          {commits.data && list.length === 0 && <p className={classes("faint", styles.small, styles.emptyNote)}>{t("git-commits-none")}</p>}
          {list.length > 0 && (
            <ul className={styles.commitList} aria-label={t("git-commits-list")}>
              {list.map((commit) => (
                <CommitRow key={`${commit.repository}-${commit.hash}`} commit={commit} />
              ))}
            </ul>
          )}
          {branches.length > 0 && (
            <ul className={styles.commitList} aria-label={t("git-branches-list")}>
              {branches.map((branch) => (
                <BranchRow key={`${branch.repository}-${branch.name}`} branch={branch} />
              ))}
            </ul>
          )}
          <div className={styles.commitActions}>
            <Button className="btn sm" isDisabled={scanning} onPress={scan}>
              <RefreshCw className="ic s" />
              {t("git-scan-now")}
            </Button>
            {canPickFolders() &&
              repositories.flatMap((repository) => (repository.path === undefined ? [] : [repository])).map((repository) => (
                <Button
                  key={repository.id}
                  className="btn sm flat"
                  onPress={() => {
                    openRepositoryFolder(project, repository.id).catch((error: unknown) => {
                      toasts.show(errorToast(t, error));
                    });
                  }}
                >
                  <FolderOpen className="ic s" />
                  {t("git-open-folder", { name: repository.name })}
                </Button>
              ))}
          </div>
        </div>
      )}
    </section>
  );
}
