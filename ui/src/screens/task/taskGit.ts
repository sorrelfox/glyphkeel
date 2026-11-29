// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useToasts } from "../../components/Toasts";
import { branchName } from "../../data/git";
import { errorToast, useOp } from "../../data/hooks";
import { type Task, type WebKind } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { openLink } from "../../ipc/links";

/**
 * What the task menu offers about git: the task's branch name from its
 * project's template (the same name `glyphkeel start` makes), and the
 * branch's page when one of the project's repositories has a web home.
 */
export function useTaskGit(task: Pick<Task, "key" | "title" | "project" | "type">): {
  branch: string;
  copyBranch: () => void;
  web: { kind: WebKind; url: string } | undefined;
  openBranch: () => void;
} {
  const t = useT();
  const toasts = useToasts();
  const settings = useOp("git.get", { project: task.project });
  const linked = (settings.data?.repositories ?? []).some((repository) => repository.web !== undefined);
  const commits = useOp("git.commits", { task: task.key, limit: 1 }, { enabled: linked });
  const branch = branchName(settings.data?.template, { key: task.key, type: task.type.name, title: task.title });
  const branches = commits.data?.branches ?? [];
  // A branch the repository has, else the one the template names.
  const chosen = branches.find((each) => each.exists && each.url !== undefined) ?? branches.find((each) => each.url !== undefined);
  const kind = settings.data?.repositories.find((repository) => repository.id === chosen?.repository)?.web?.kind;
  const web = chosen?.url !== undefined && kind !== undefined ? { kind, url: chosen.url } : undefined;
  return {
    branch,
    copyBranch: () => {
      navigator.clipboard.writeText(branch).then(
        () => {
          toasts.show({ tone: "info", text: t("git-branch-copied", { branch }) });
        },
        () => {
          toasts.show({ tone: "error", text: t("git-copy-failed") });
        },
      );
    },
    web,
    openBranch: () => {
      if (web !== undefined) {
        openLink(web.url).catch((error: unknown) => {
          toasts.show(errorToast(t, error));
        });
      }
    },
  };
}
