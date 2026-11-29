// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The in-memory engine's git repositories: the links of projects to
// repositories and the commits read from them, with the same rules and
// links as the engine's. There is no git here: a scan reads nothing new,
// and the sample workspace comes with commits already read. Undo comes
// from the workspace's own snapshots.

import { branchName, DEFAULT_TEMPLATE, templateOk } from "../git";
import {
  type Actor,
  type BranchTemplateInput,
  type Commit,
  type EntityChange,
  type GitCommitsInput,
  type GitGetInput,
  type GitScan,
  type GitScanInput,
  type GitSettings,
  type GitSettingsChange,
  type OpError,
  type PullRef,
  type Repository,
  type RepositoryAddInput,
  type RepositoryChange,
  type RepositoryRef,
  type RepositoryUpdateInput,
  type TaskBranch,
  type TaskCommits,
  type WebKind,
} from "../../generated/ops";
import { type FakeProject } from "./state";

export interface FakeRepository {
  id: string;
  projectId: string;
  name: string;
  /** Its folder on this computer; none when it was linked elsewhere. */
  path?: string | undefined;
  web?: { kind: WebKind; base: string } | undefined;
  suggestedBase?: string | undefined;
  defaultBranch?: string | undefined;
  scannedAt?: string | undefined;
  createdBy: Actor;
  createdAt: string;
  updatedAt: string;
  /** The local branches seen at the last scan. */
  branches: string[];
}

export interface FakeCommit {
  repository: string;
  hash: string;
  message: string;
  author: string;
  committedAt: string;
  branches: string[];
  /** The task keys it mentions, upper case. */
  keys: string[];
}

export interface FakeGit {
  repositories: FakeRepository[];
  commits: FakeCommit[];
  /** Branch name templates by project ID. */
  templates: Record<string, string>;
}

/** What the git part needs of the workspace around it. */
export interface GitHost {
  git: () => FakeGit;
  project: (ref: string) => FakeProject;
  writable: (ref: string) => FakeProject;
  projectById: (id: string) => FakeProject | undefined;
  /** A task's key now, its old keys, title and type name. */
  task: (ref: string) => { key: string; keys: string[]; title: string; type: string; project: FakeProject };
  actor: () => Actor;
  now: () => string;
  newId: () => string;
  fail: (code: OpError["code"], message: string, path?: string) => never;
}

/** The paths below a base address for each kind of host, as the engine's table. */
const PATTERNS: Readonly<Record<WebKind, { commit: string; branch: string; compare: string; pull: string }>> = {
  forgejo: { commit: "/commit/{hash}", branch: "/src/branch/{branch}", compare: "/compare/{default}...{branch}", pull: "/pulls/{number}" },
  gitea: { commit: "/commit/{hash}", branch: "/src/branch/{branch}", compare: "/compare/{default}...{branch}", pull: "/pulls/{number}" },
  github: { commit: "/commit/{hash}", branch: "/tree/{branch}", compare: "/compare/{default}...{branch}", pull: "/pull/{number}" },
  gitlab: { commit: "/-/commit/{hash}", branch: "/-/tree/{branch}", compare: "/-/compare/{default}...{branch}", pull: "/-/merge_requests/{number}" },
};

/** `text` percent-encoded for a URL path, keeping `/`. */
export function encodePath(text: string): string {
  return Array.from(new TextEncoder().encode(text), (byte) => {
    const c = String.fromCharCode(byte);
    return /[A-Za-z0-9\-._~/]/u.test(c) ? c : `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
  }).join("");
}

function fill(web: { kind: WebKind; base: string }, part: keyof (typeof PATTERNS)[WebKind], values: Record<string, string>): string {
  let path = PATTERNS[web.kind][part];
  for (const [name, value] of Object.entries(values)) {
    path = path.replace(`{${name}}`, value);
  }
  return `${web.base}${path}`;
}

/** The pull request numbers `text` mentions as `#12` or `!12`, each once. */
export function pullRefs(text: string): number[] {
  const out: number[] = [];
  for (const match of text.matchAll(/(^|[^\p{L}\p{N}&#!])[#!](\d{1,9})(?![\p{L}\p{N}])/gu)) {
    const n = Number(match[2]);
    if (n > 0 && !out.includes(n)) {
      out.push(n);
    }
  }
  return out;
}

function pulls(web: FakeRepository["web"], text: string): PullRef[] {
  return pullRefs(text).map((number) => ({ number, ...(web ? { url: fill(web, "pull", { number: String(number) }) } : {}) }));
}

/** A base address checked as the engine checks it. */
function checkBase(host: GitHost, text: string): string {
  const trimmed = text.trim();
  if (!/^https?:\/\//iu.test(trimmed)) {
    host.fail("invalid", "The web address can't be used: the address must start with https:// or http://", "web_base");
  }
  if (/[\s?#"<>]/u.test(trimmed) || /^https?:\/\/\/?$/iu.test(trimmed)) {
    host.fail("invalid", "The web address can't be used: the address must be a repository's web address, without spaces, ? or #", "web_base");
  }
  return trimmed.replace(/\/+$/u, "").replace(/\.git$/u, "").replace(/\/+$/u, "");
}

function out(host: GitHost, repository: FakeRepository): Repository {
  const project = host.projectById(repository.projectId);
  const commits = host.git().commits.filter((commit) => commit.repository === repository.id).length;
  return {
    id: repository.id,
    project: project?.key ?? "",
    name: repository.name,
    ...(repository.path === undefined ? {} : { path: repository.path }),
    ...(repository.web ? { web: repository.web } : {}),
    ...(repository.suggestedBase === undefined ? {} : { suggested_web_base: repository.suggestedBase }),
    ...(repository.defaultBranch === undefined ? {} : { default_branch: repository.defaultBranch }),
    ...(repository.scannedAt === undefined ? {} : { scanned_at: repository.scannedAt }),
    commits,
    created_by: repository.createdBy,
    created_at: repository.createdAt,
    updated_at: repository.updatedAt,
  };
}

function ofProject(host: GitHost, project: FakeProject): FakeRepository[] {
  return host.git().repositories.filter((repository) => repository.projectId === project.id);
}

function settings(host: GitHost, project: FakeProject): GitSettings {
  const own = host.git().templates[project.id];
  return {
    project: project.key,
    ...(own === undefined ? {} : { branch_template: own }),
    template: own ?? DEFAULT_TEMPLATE,
    repositories: ofProject(host, project).map((repository) => out(host, repository)),
  };
}

const tidy = (path: string) => path.trim().replace(/[/\\]+$/u, "");

function find(host: GitHost, project: FakeProject, text: string): FakeRepository {
  const all = ofProject(host, project);
  return all.find((repository) => repository.id === text.trim()) ?? all.find((repository) => repository.path !== undefined && tidy(repository.path) === tidy(text)) ?? all.find((repository) => repository.name.toLowerCase() === text.trim().toLowerCase()) ?? host.fail("not_found", `No repository "${text.trim()}" is linked here.`, "repository");
}

const change = (repository: FakeRepository, project: FakeProject): EntityChange => ({ entity: "repository", id: repository.id, fields: ["record"], project: project.key });

type Answer<O> = { output: O; changes: EntityChange[] };

export function getGit(host: GitHost, input: GitGetInput): GitSettings {
  return settings(host, host.project(input.project));
}

export function addRepository(host: GitHost, input: RepositoryAddInput): Answer<RepositoryChange> {
  const project = host.writable(input.project);
  const path = tidy(input.path);
  if (path === "") {
    host.fail("invalid", "A repository's folder has 1 to 4096 characters.", "path");
  }
  if (ofProject(host, project).some((repository) => repository.path !== undefined && tidy(repository.path) === path)) {
    host.fail("conflict", `The repository ${path} is already linked to ${project.key}.`, "path");
  }
  const name = path.split(/[/\\]/u).pop() ?? path;
  const repository: FakeRepository = { id: host.newId(), projectId: project.id, name: name === "" ? path : name, path, createdBy: host.actor(), createdAt: host.now(), updatedAt: host.now(), branches: [] };
  if (input.web_kind !== undefined && input.web_kind !== null && input.web_base !== undefined && input.web_base !== null) {
    repository.web = { kind: input.web_kind, base: checkBase(host, input.web_base) };
  }
  host.git().repositories.push(repository);
  return { output: { repository: out(host, repository) }, changes: [change(repository, project)] };
}

export function updateRepository(host: GitHost, input: RepositoryUpdateInput): Answer<RepositoryChange> {
  const project = host.writable(input.project);
  const repository = find(host, project, input.repository);
  const cleared = (input.clear ?? []).includes("web");
  if (input.path !== undefined && input.path !== null && tidy(input.path) !== repository.path) {
    const moved = repository.path !== undefined;
    repository.path = tidy(input.path);
    if (moved) {
      const git = host.git();
      git.commits = git.commits.filter((commit) => commit.repository !== repository.id);
      delete repository.scannedAt;
    }
  }
  if (cleared) {
    delete repository.web;
  }
  const kind = input.web_kind ?? (cleared ? undefined : repository.web?.kind);
  const base = input.web_base ?? (cleared ? undefined : repository.web?.base);
  if ((input.web_kind ?? input.web_base) !== undefined && (input.web_kind ?? input.web_base) !== null) {
    if (kind === undefined) {
      host.fail("invalid", "A web home needs both its kind (`web_kind`) and its address (`web_base`).", "web_kind");
    }
    if (base === undefined) {
      host.fail("invalid", "A web home needs both its kind (`web_kind`) and its address (`web_base`).", "web_base");
    }
    repository.web = { kind, base: checkBase(host, base) };
  }
  repository.updatedAt = host.now();
  return { output: { repository: out(host, repository) }, changes: [change(repository, project)] };
}

export function removeRepository(host: GitHost, input: RepositoryRef): Answer<RepositoryChange> {
  const project = host.writable(input.project);
  const repository = find(host, project, input.repository);
  const shown = out(host, repository);
  const git = host.git();
  git.repositories = git.repositories.filter((each) => each !== repository);
  git.commits = git.commits.filter((commit) => commit.repository !== repository.id);
  return { output: { repository: shown, removed: true }, changes: [change(repository, project)] };
}

export function setBranchTemplate(host: GitHost, input: BranchTemplateInput): Answer<GitSettingsChange> {
  const project = host.writable(input.project);
  const template = input.template?.trim() ?? "";
  if (template !== "" && !templateOk(template)) {
    host.fail("invalid", "The branch name template can't be used: a branch template must contain {key}", "template");
  }
  const git = host.git();
  git.templates = Object.fromEntries(Object.entries(git.templates).filter(([id]) => id !== project.id));
  if (template !== "") {
    git.templates[project.id] = template;
  }
  return { output: { settings: settings(host, project) }, changes: [{ entity: "git_settings", id: project.id, fields: ["branch_template"], project: project.key }] };
}

/** A scan: no git here, so nothing new is read; the repositories are marked as read now. */
export function scanRepositories(host: GitHost, input: GitScanInput): GitScan {
  const project = input.project === undefined || input.project === null ? null : host.project(input.project);
  const items = host
    .git()
    .repositories.filter((repository) => project === null || repository.projectId === project.id)
    .map((repository) => {
      const commits = host.git().commits.filter((commit) => commit.repository === repository.id).length;
      const project = host.projectById(repository.projectId)?.key ?? "";
      if (repository.path === undefined) {
        return { id: repository.id, project, name: repository.name, new_commits: 0, commits, error: "It has no folder on this computer: choose one to read it here." };
      }
      repository.scannedAt = host.now();
      return { id: repository.id, project, name: repository.name, path: repository.path, new_commits: 0, commits };
    });
  return { items, new_commits: 0 };
}

export function taskCommits(host: GitHost, input: GitCommitsInput): TaskCommits {
  const task = host.task(input.task);
  const git = host.git();
  const repositories = new Map(git.repositories.map((repository) => [repository.id, repository]));
  const seen = new Set<string>();
  const list: Commit[] = [];
  for (const commit of [...git.commits].sort((a, b) => b.committedAt.localeCompare(a.committedAt))) {
    const repository = repositories.get(commit.repository);
    if (!repository || seen.has(commit.hash) || !commit.keys.some((key) => task.keys.includes(key))) {
      continue;
    }
    seen.add(commit.hash);
    list.push({
      hash: commit.hash,
      short_hash: commit.hash.slice(0, 10),
      subject: commit.message.split("\n")[0]?.trim() ?? "",
      author: commit.author,
      committed_at: commit.committedAt,
      branches: [...commit.branches].sort(),
      repository: repository.id,
      repository_name: repository.name,
      ...(repository.web ? { url: fill(repository.web, "commit", { hash: encodePath(commit.hash) }) } : {}),
      ...(pullRefs(commit.message).length > 0 ? { pulls: pulls(repository.web, commit.message) } : {}),
    });
  }
  const total = list.length;
  const limit = Math.min(Math.max(input.limit ?? 50, 1), 200);
  const branch = branchName(git.templates[task.project.id], { key: task.key, type: task.type, title: task.title });
  const branches: TaskBranch[] = [];
  for (const repository of ofProject(host, task.project)) {
    const names = repository.branches.filter((name) => task.keys.some((key) => new RegExp(`(^|[^A-Za-z0-9])${key}(?![0-9A-Za-z])`, "iu").test(name)));
    const found: [string, boolean][] = names.map((name) => [name, true]);
    if (!names.includes(branch)) {
      found.push([branch, false]);
    }
    for (const [name, exists] of found) {
      const web = repository.web;
      branches.push({
        repository: repository.id,
        repository_name: repository.name,
        name,
        exists,
        ...(web ? { url: fill(web, "branch", { branch: encodePath(name) }) } : {}),
        ...(web && repository.defaultBranch !== undefined && repository.defaultBranch !== name ? { compare_url: fill(web, "compare", { default: encodePath(repository.defaultBranch), branch: encodePath(name) }) } : {}),
        ...(pullRefs(name).length > 0 ? { pulls: pulls(web, name) } : {}),
      });
    }
  }
  return { task: task.key, branch, commits: list.slice(0, limit), total, branches };
}

/** The sample workspace's repository: Task Manager's, on Codeberg, with a few commits read. */
export function sampleGit(project: FakeProject, keys: readonly string[], now: number): FakeGit {
  const day = 86_400_000;
  const repository: FakeRepository = {
    id: "0190a1b2-0000-7000-8000-00000000c0de",
    projectId: project.id,
    name: "task-manager",
    path: "/home/me/src/task-manager",
    web: { kind: "forgejo", base: "https://codeberg.org/example/task-manager" },
    suggestedBase: "https://codeberg.org/example/task-manager",
    defaultBranch: "main",
    scannedAt: new Date(now - day / 24).toISOString(),
    createdBy: { kind: "user", name: "You" },
    createdAt: new Date(now - 20 * day).toISOString(),
    updatedAt: new Date(now - 20 * day).toISOString(),
    branches: ["main"],
  };
  const [first = "TM-1", second = "TM-2"] = keys;
  const feature = `feature/${first}-board-columns`;
  repository.branches.push(feature);
  const commits: FakeCommit[] = [
    { repository: repository.id, hash: "3f9a2c1d8e7b6a5f4e3d2c1b0a9f8e7d6c5b4a39", message: `Lay out the board columns\n\nTask: ${first}`, author: "Ada Tester", committedAt: new Date(now - 3 * day).toISOString(), branches: ["main", feature], keys: [first] },
    { repository: repository.id, hash: "8c7b6a5f4e3d2c1b0a9f8e7d6c5b4a3f2e1d0c9b", message: `${first} keep the column widths (#12)`, author: "Ada Tester", committedAt: new Date(now - day).toISOString(), branches: [feature], keys: [first] },
    { repository: repository.id, hash: "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d", message: `Fixes ${second}: the list sorts by due date`, author: "Grace Hopper", committedAt: new Date(now - 2 * day).toISOString(), branches: ["main"], keys: [second] },
  ];
  return { repositories: [repository], commits, templates: {} };
}
