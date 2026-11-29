// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it } from "vitest";

import { type FileChange, type FileContent, type FileVersionChange, type FileVersions, type TaskChange } from "../../generated/ops";
import { FakeError, FakeWorkspace } from "./engine";
import { seed } from "./seed";

const TODAY = new Date(2026, 10, 23, 9, 0);

function workspace() {
  return new FakeWorkspace(seed(TODAY), () => TODAY);
}

// eslint-disable-next-line @typescript-eslint/no-unnecessary-type-parameters -- a typed view of an untyped answer
function call<T>(ws: FakeWorkspace, op: string, input: unknown = {}): T {
  return ws.call(op, input).output as T;
}

const b64 = (text: string) => btoa(text);

function failure(run: () => unknown) {
  try {
    run();
  } catch (error: unknown) {
    if (error instanceof FakeError) {
      return error.error;
    }
    throw error;
  }
  throw new Error("expected the call to fail");
}

describe("file versions in the sample workspace", () => {
  it("uploads, lists, reads, restores and deletes versions as the engine does", () => {
    const ws = workspace();
    const key = call<TaskChange>(ws, "task.create", { project: "TM", title: "Plan" }).task.key;
    const id = call<FileChange>(ws, "file.attach", { task: key, name: "plan.txt", data_base64: b64("one") }).file.id;
    const up = call<FileVersionChange>(ws, "file.upload_version", { attachment: id, data_base64: b64("two") });
    expect(up.version?.number).toBe(2);
    expect(up.file.version).toBe(2);
    expect(up.file.versions).toBe(2);
    expect(call<FileVersionChange>(ws, "file.upload_version", { attachment: id, data_base64: b64("two") }).unchanged).toBe(true);
    const same = call<FileChange>(ws, "file.attach", { task: key, name: "plan.txt", data_base64: b64("three"), as_version: true });
    expect(same.new_version).toBe(true);
    expect(same.file.version).toBe(3);
    const listed = call<FileVersions>(ws, "file.versions", { attachment: id });
    expect(listed.versions.map((version) => version.number)).toEqual([3, 2, 1]);
    expect(listed.versions[0]?.current).toBe(true);
    expect(call<FileContent>(ws, "file.read", { attachment: id, version: 1 }).text).toBe("one");
    expect(call<FileContent>(ws, "file.read", { attachment: id }).versions).toHaveLength(3);
    const restored = call<FileVersionChange>(ws, "file.restore_version", { attachment: id, version: 1 });
    expect(restored.version?.number).toBe(4);
    expect(call<FileContent>(ws, "file.read", { attachment: id }).text).toBe("one");
    expect(failure(() => ws.call("file.delete_version", { attachment: id, version: 4 })).code).toBe("conflict");
    call(ws, "file.delete_version", { attachment: id, version: 2 });
    expect(call<FileVersions>(ws, "file.versions", { attachment: id }).versions.map((version) => version.number)).toEqual([4, 3, 1]);
    // Undo of the restore goes back to version 3.
    ws.call("history.undo", {});
    ws.call("history.undo", {});
    expect(call<FileContent>(ws, "file.read", { attachment: id }).text).toBe("three");
  });

  it("keeps at most the workspace's number of versions", () => {
    const ws = workspace();
    call(ws, "settings.update", { file_versions_max: 2 });
    const key = call<TaskChange>(ws, "task.create", { project: "TM", title: "Plan" }).task.key;
    const id = call<FileChange>(ws, "file.attach", { task: key, name: "plan.txt", data_base64: b64("a") }).file.id;
    call(ws, "file.upload_version", { attachment: id, data_base64: b64("b") });
    const change = call<FileVersionChange>(ws, "file.upload_version", { attachment: id, data_base64: b64("c") });
    expect(change.pruned?.map((version) => version.number)).toEqual([1]);
    expect(call<FileVersions>(ws, "file.versions", { attachment: id }).versions.map((version) => version.number)).toEqual([3, 2]);
  });
});
