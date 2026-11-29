// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { App } from "../../App";
import { forgetDraftsInMemory } from "../../data/drafts";
import { fakeTransport } from "../../data/fake/transport";
import { createClient } from "../../data/transport";
import { type FileChange, type FileVersions, type TaskChange } from "../../generated/ops";
import { forgetSameNameChoice } from "./Files";

Range.prototype.getClientRects = () => [] as unknown as DOMRectList;
Range.prototype.getBoundingClientRect = () => new DOMRect();
Element.prototype.scrollIntoView = () => undefined;

afterEach(() => {
  cleanup();
  forgetDraftsInMemory();
  forgetSameNameChoice();
  localStorage.clear();
});

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string | null | undefined) => (text ?? "").replace(/[⁨⁩]/g, "");
const named = (pattern: RegExp) => (name: string) => pattern.test(plain(name));

/** A task in Personal with plan.txt in two versions; the panel shows it. */
async function renderPanel() {
  const transport = fakeTransport();
  const task = ((await transport.call("task.create", { project: "PER", title: "Plan the trip" })) as TaskChange).task;
  const file = ((await transport.call("file.attach", { task: task.key, name: "plan.txt", data_base64: btoa("one") })) as FileChange).file;
  await transport.call("file.upload_version", { attachment: file.id, data_base64: btoa("two") });
  render(<App start={{ titleBar: "app", locale: "en-US" }} client={createClient(transport)} path={`/projects/PER?task=${task.key}`} />);
  const panel = await screen.findByRole("complementary", { name: named(new RegExp(`Task ${task.key}`)) });
  await within(panel).findByRole("heading", { name: "Plan the trip" });
  const files = within(panel).getByRole("region", { name: "Files" });
  return { transport, task, file, panel, files };
}

const versions = async (transport: ReturnType<typeof fakeTransport>, id: string) =>
  ((await transport.call("file.versions", { attachment: id })) as FileVersions).versions.map((version) => version.number);

describe("versions of attached files", () => {
  it("shows the version on the file's row and lists, restores and deletes versions", async () => {
    const { transport, file, files } = await renderPanel();
    const badge = await within(files).findByRole("button", { name: named(/^Versions of plan\.txt, now version 2/) });
    expect(plain(badge.textContent)).toContain("v2");
    fireEvent.click(badge);
    const list = await screen.findByRole("list", { name: named(/^Versions of plan\.txt/) });
    await waitFor(() => {
      expect(within(list).getAllByRole("listitem")).toHaveLength(2);
    });
    expect(plain(within(list).getAllByRole("listitem")[0]?.textContent)).toContain("Current");
    // The current version can't be restored or deleted; an earlier one can.
    expect(within(list).queryByRole("button", { name: named(/^Restore version 2/) })).toBeNull();
    fireEvent.click(within(list).getByRole("button", { name: named(/^Restore version 1/) }));
    await waitFor(async () => {
      expect(await versions(transport, file.id)).toEqual([3, 2, 1]);
    });
    // The row follows (hidden from the accessibility tree while the popover is open).
    await within(files).findByRole("button", { name: named(/now version 3/), hidden: true });
    fireEvent.click(await within(list).findByRole("button", { name: named(/^Delete version 2 for good/) }));
    await waitFor(async () => {
      expect(await versions(transport, file.id)).toEqual([3, 1]);
    });
  });

  it("asks whether a same-named file is a new version, and remembers the answer when asked to", async () => {
    const { transport, file, files } = await renderPanel();
    const field = files.querySelector<HTMLInputElement>("input[type=file]");
    expect(field).not.toBeNull();
    const choose = (name: string, text: string) => {
      fireEvent.change(field as HTMLInputElement, { target: { files: [new File([text], name, { type: "text/plain" })] } });
    };
    // Another name attaches at once.
    choose("other.txt", "x");
    await within(files).findByText("other.txt");
    expect(screen.queryByRole("dialog")).toBeNull();

    // The same name asks; a new version it is, and for the rest of the session.
    choose("plan.txt", "three");
    const dialog = await screen.findByRole("dialog", { name: "A file of this name is attached" });
    expect(plain(dialog.textContent)).toContain("“plan.txt” is attached here already");
    fireEvent.click(within(dialog).getByRole("checkbox", { name: "Do the same for the rest of this session" }));
    fireEvent.click(within(dialog).getByRole("button", { name: "New version" }));
    await waitFor(async () => {
      expect(await versions(transport, file.id)).toEqual([3, 2, 1]);
    });
    choose("plan.txt", "four");
    await waitFor(async () => {
      expect(await versions(transport, file.id)).toEqual([4, 3, 2, 1]);
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(within(files).getAllByText("plan.txt")).toHaveLength(1);
  });

  it("attaches a separate file when the person says so", async () => {
    const { file, files, transport } = await renderPanel();
    const field = files.querySelector<HTMLInputElement>("input[type=file]") as HTMLInputElement;
    fireEvent.change(field, { target: { files: [new File(["copy"], "plan.txt", { type: "text/plain" })] } });
    const dialog = await screen.findByRole("dialog", { name: "A file of this name is attached" });
    fireEvent.click(within(dialog).getByRole("button", { name: "Separate file" }));
    await waitFor(() => {
      expect(within(files).getAllByText("plan.txt")).toHaveLength(2);
    });
    expect(await versions(transport, file.id)).toEqual([2, 1]);
  });
});
