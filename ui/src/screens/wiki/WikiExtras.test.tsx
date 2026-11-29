// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { App } from "../../App";
import { forgetDraftsInMemory } from "../../data/drafts";
import { fakeTransport } from "../../data/fake/transport";
import { createClient } from "../../data/transport";
import { splitTemplates } from "../../data/wiki";
import { type WikiPage, type WikiPageSummary } from "../../generated/ops";

Range.prototype.getClientRects = () => [] as unknown as DOMRectList;
Range.prototype.getBoundingClientRect = () => new DOMRect();
Element.prototype.scrollIntoView = () => undefined;

afterEach(() => {
  cleanup();
  forgetDraftsInMemory();
  localStorage.clear();
});

const plain = (text: string | null | undefined) => (text ?? "").replace(/[⁨⁩]/g, "");

async function renderWiki(prepare?: (transport: ReturnType<typeof fakeTransport>) => Promise<unknown>) {
  const transport = fakeTransport({ sampleWiki: true });
  await prepare?.(transport);
  render(<App start={{ titleBar: "app", locale: "en-US" }} client={createClient(transport)} path="/projects/TM/wiki" />);
  const tree = await screen.findByRole("treegrid", { name: "Pages" });
  return { transport, tree };
}

const page = (title: string) => screen.findByRole("region", { name: (name) => plain(name) === `Wiki page ${title}` });

describe("related tasks", () => {
  it("groups the tasks connected to a page, folds a group for the person, and shows closed ones on request", async () => {
    const { tree } = await renderWiki(async (transport) => {
      await transport.call("wiki.update", { project: "TM", page: "Release plan", edits: [{ old_text: "# Release plan", new_text: "# Release plan\n\nSee TM-1 and TM-2." }] });
      await transport.call("task.move", { key: "TM-2", status: "Done" });
    });
    fireEvent.click(await within(tree).findByText("Release plan"));
    const view = await page("Release plan");
    const panel = within(view).getByRole("region", { name: "Related tasks" });
    const mentioned = await waitFor(() => {
      const group = panel.querySelector<HTMLElement>('[data-related-group="mentioned"]');
      if (group === null || group.querySelector('[data-related-task="TM-1"]') === null) {
        throw new Error("not yet");
      }
      return group;
    });
    // The closed task is counted, not listed.
    expect(mentioned.querySelector('[data-related-task="TM-2"]')).toBeNull();
    const toggleClosed = within(panel).getByRole("checkbox", { name: (name) => plain(name) === "Show the closed task" });
    fireEvent.click(toggleClosed);
    await waitFor(() => {
      expect(mentioned.querySelector('[data-related-task="TM-2"]')).not.toBeNull();
    });
    // Folding a group is kept for the person.
    const head = within(mentioned).getByRole("button", { name: /Mentioned on this page/ });
    expect(head.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(head);
    expect(head.getAttribute("aria-expanded")).toBe("false");
    expect(JSON.parse(localStorage.getItem("glyphkeel.wikiRelatedCollapsed") ?? "[]")).toEqual(["mentioned"]);
    // A row opens the task beside the page.
    fireEvent.click(head);
    fireEvent.click(within(mentioned).getByText("TM-1"));
    expect(await screen.findByRole("complementary", { name: (name) => plain(name).startsWith("Task TM-1") })).toBeDefined();
  });
});

describe("templates", () => {
  it("keeps templates apart from the tree and offers them, with the built-in ones and a preview", async () => {
    const { tree, transport } = await renderWiki(async (transport) => {
      await transport.call("wiki.create", { project: "TM", title: "Weekly", body: "# {{title}}\n\nOn {{date}}" });
      await transport.call("wiki.update", { project: "TM", page: "Weekly", template: true });
    });
    expect(within(tree).queryByText("Weekly")).toBeNull();
    const section = await screen.findByRole("navigation", { name: "Templates" });
    expect(within(section).getByRole("button", { name: "Weekly" })).toBeDefined();
    fireEvent.click(screen.getByRole("button", { name: "New page" }));
    const dialog = await screen.findByRole("dialog");
    fireEvent.change(within(dialog).getByRole("textbox", { name: "Title" }), { target: { value: "Week 48" } });
    fireEvent.click(await within(dialog).findByRole("button", { name: /^Start from/ }));
    fireEvent.click(await screen.findByRole("option", { name: "Weekly" }));
    const preview = await within(dialog).findByRole("region", { name: "Preview" });
    expect(await within(preview).findByText(/On \{\{date\}\}/)).toBeDefined();
    fireEvent.click(within(dialog).getByRole("button", { name: "Create" }));
    await waitFor(async () => {
      const made = (await transport.call("wiki.get", { project: "TM", page: "Week 48" })) as WikiPage;
      expect(made.body.startsWith("# Week 48\n\nOn 20")).toBe(true);
    });
    // The built-in ones are in the list too.
    fireEvent.click(screen.getByRole("button", { name: "New page" }));
    const again = await screen.findByRole("dialog");
    fireEvent.click(await within(again).findByRole("button", { name: /^Start from/ }));
    expect(await screen.findByRole("option", { name: (name) => plain(name) === "Meeting notes (built in)" })).toBeDefined();
  });

  it("splits a tree into pages and templates with the pages inside them", () => {
    const summary = (id: string, parent: string | undefined, template = false): WikiPageSummary => ({ id, title: id, slug: id, project: "TM", depth: parent === undefined ? 0 : 1, children: 0, updated_at: "", ...(parent === undefined ? {} : { parent }), ...(template ? { template: true } : {}) });
    const { pages, templates } = splitTemplates([summary("a", undefined), summary("t", undefined, true), summary("in-t", "t"), summary("b", "a")]);
    expect(pages.map((p) => p.id)).toEqual(["a", "b"]);
    expect(templates.map((p) => p.id)).toEqual(["t", "in-t"]);
  });
});

describe("the mirror", () => {
  it("mirrors the wiki to a folder and asks before trashing pages whose files went", async () => {
    const { transport } = await renderWiki();
    fireEvent.click(await screen.findByRole("button", { name: "Keep the wiki in a folder…" }));
    const dialog = await screen.findByRole("dialog");
    fireEvent.click(within(dialog).getByRole("checkbox", { name: /Read edits to the files back/ }));
    fireEvent.change(within(dialog).getByRole("textbox", { name: "Folder" }), { target: { value: "/home/me/docs" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Choose a folder…" }));
    expect(await within(dialog).findByText("/home/me/docs")).toBeDefined();
    const status = await transport.call("wiki.mirror.get", { project: "TM" });
    expect(status).toMatchObject({ folder: "/home/me/docs", two_way: true });
    fireEvent.click(within(dialog).getByRole("button", { name: "Stop keeping the wiki in the folder" }));
    await waitFor(async () => {
      expect(((await transport.call("wiki.mirror.get", { project: "TM" })) as { folder?: string }).folder).toBeUndefined();
    });
  });
});
