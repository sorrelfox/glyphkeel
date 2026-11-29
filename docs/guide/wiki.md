<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# The wiki

Each project has a wiki: Markdown pages in a tree. Open it with **Wiki** in the
header bar, or Ctrl+4.

## Pages

- **New page** adds a page at the top of the tree. **New page inside**, in a
  page's menu, adds one inside it. A title is unique in its project.
- Choose **Edit**, or press E, to change a page. Ctrl+Enter saves and Esc
  discards. Unsaved text is kept on this device until you save. When saving,
  you can add a **Note about this change**.
- **Rename** changes the title. Links that use the old title keep finding the
  page.
- **Move to trash** moves the page, with the pages inside it, to the trash.
- **Open in its own window** shows the page in a window of its own.

**Arranging the tree:** drag pages, or use **Move up**, **Move down**, **Move
into the page above** and **Move out of its parent** in the page menu. With the
keyboard: Alt+Up and Alt+Down move a page among its siblings, Alt+Right moves it
into the page above, and Alt+Left moves it out of its parent.

**Home page:** **Make this the home page** makes the wiki open on that page.
Otherwise it opens on its first page.

The side panel, **About this page**, shows the page's outline (**On this
page**), the pages and tasks that link to it (**Linked from**, **Tasks that link
here**) and the links on the page.

## Revisions

**History** lists the page's revisions. Open one to read it, compare it with
another, or **Restore this revision**. If someone else, such as an agent,
changed the page while you edited it, Glyphkeel merges the changes. When it
can't, your text is kept as a conflict copy, which you resolve at the top of the
page.

## Links

| Write | Links to |
|---|---|
| `[[Page]]` | A page of the same project |
| `[[Page#Heading]]` | A heading on a page |
| `[[Page#Heading\|text]]` | The same, shown as *text* |
| `[[KEY:Page]]` | A page of project `KEY` |
| `TM-41` | A task |
| `TM-41#c-1a2b3c4d` | A comment of a task |

The editor completes pages after `[[` and tasks after `#`. A link to a page that
doesn't exist yet is marked; follow it to create the page. Each heading has a
button to copy a link to it. [Links in Markdown](../reference/links.md) has the
details.

## Macros

A macro stands alone on its line. The editor completes macros after `{{`.

| Macro | Shows |
|---|---|
| `{{toc}}` | The page's headings as links |
| `{{children}}` | Links to the pages inside this page |
| `{{include Page}}` | Another page's text, as it is now |
| `{{tasks <query>}}` | A live list of the tasks a query finds |

For example, a release page could hold:

```markdown
## Still open

{{tasks fix-version:"1.2" is:open sort:priority}}
```

Includes go at most three levels deep, and a page includes at most 20 pages. A
task list shows up to 50 tasks. A query without `project:` looks in the page's
project and its sub-projects.

## Related tasks

**Related tasks**, beside the page (under it in a narrow window), lists the
tasks connected to the page in three groups:

- **Link here**: tasks whose description or comments link to the page, with
  `[[Page]]` or `[[Page#Heading]]`;
- **Mentioned on this page**: tasks the page names by key, such as `TM-41`;
- **From task lists**: the tasks the page's `{{tasks}}` macros find now.

Each row shows the task's key, title, status, priority and due date; click it
to open the task beside the page. Each group shows how many tasks it has and
can be folded; Glyphkeel remembers which groups you folded. Closed tasks are
counted but hidden until you choose **Show closed tasks**.

From the command line: `glyphkeel wiki related <page>`. Agents ask
`get_wiki_page` with `include: ["related_tasks"]`.

## Templates

**Use as a template**, in a page's menu, turns a page into a template. Templates
leave the page tree for a **Templates** section of their own, under the tree,
and stay out of the page search, link completion and search across the
workspace. They are still ordinary pages: edit them, see their history and
export them as usual.

When you make a new page, **Start from** lists the project's templates, then
the ones that come with Glyphkeel: **Meeting notes**, **Decision**,
**Runbook** and **Retrospective**. A preview shows the template's text. The new
page is a copy; changing it leaves the template alone.

A template's text can hold placeholders, filled in when the page is made:

| Placeholder | Becomes |
|---|---|
| `{{date}}` | Today, as `2026-11-28` |
| `{{title}}` | The new page's title |
| `{{project}}` | The project's name |
| `{{version}}` | The project's next version that isn't closed |

Anything else in `{{…}}`, such as `{{toc}}`, stays as written; so does
`{{version}}` when the project has no open version.

From the command line: `glyphkeel wiki templates <project>`, and
`glyphkeel wiki new --project TM --title "Kick-off" --template meeting-notes`.

## Export

**Export…**, in a page's menu, exports **This page**, the page **With the pages
inside**, or **The whole wiki**, as:

- **Markdown files**, which read well in other editors, with the attached files.
  Links between the exported pages become relative links. Macros stay as
  written, so the files can be imported again;
- **Web pages**, which open in any browser without the app, with the attached
  files and a list of the pages. Macros show their result at the time of the
  export.

In an encrypted workspace the dialog also has **Encrypt this export**, on by
default: the `.zip` file then opens only with the workspace's passphrase
([Encryption](encryption-and-lock.md#exports-and-imports)). Turn it off for
files that other programs read.

From the command line: `glyphkeel wiki export <page>`.

## Import

**Import a folder of Markdown files…** (in the wiki), or **Import a folder into
this page…** (in a page's menu), makes a page of each Markdown file:

- a sub-folder becomes a page that holds the pages of its files;
- relative links between the files, and `[[…]]` links, become wiki links;
- linked pictures and files are attached to their pages.

Glyphkeel checks the folder first and shows **What the import makes**, including
pages it had to rename. The import is one change, so a single Undo takes it
back.

## Docs as code: keep the wiki in a folder

A project's wiki can be kept in step with a folder of Markdown files, for
example the `docs` folder of a repository, so that its pages can be reviewed in
pull requests and still be edited and linked in Glyphkeel. Open **Keep the wiki
in a folder…** above the page tree, or from the command line:

```sh
glyphkeel wiki mirror TM --to ~/code/app/docs            # one way
glyphkeel wiki mirror TM --to ~/code/app/docs --two-way  # both ways
glyphkeel wiki sync TM                                   # now, for scripts and hooks
glyphkeel wiki mirror-status TM
glyphkeel wiki unmirror TM                               # the files stay
```

The folder looks like a Markdown export of the whole wiki:

- each page is `<slug>.md`, starting with front matter: its `title`, `id`,
  `parent` (for a page inside another) and when it was last `updated`;
- the pages inside a page go into a folder of the same name;
- links between pages become relative links (`[Setup](guide/setup.md#install)`);
- the files attached to the pages are copied to a `files` folder, and links to
  them point there.

**One way**, every change to a page writes its file again, and a renamed or
moved page moves its file and the links to it. Edits made to the files are
replaced the next time their page changes.

**Both ways**, Glyphkeel also reads the folder: when the app is open it looks
for changes every few seconds, and `glyphkeel wiki sync` reads it at once.

- An edited file becomes a new revision of its page, noted as edited outside
  Glyphkeel. If the page changed in the app meanwhile, the two are merged; when
  both changed the same lines, the file's text is kept as a conflict copy of the
  page, which you resolve on the page. The file is left alone until then.
- A new Markdown file becomes a new page, inside the page of its folder. It is
  renamed after the page's slug once it has been read.
- A deleted file never deletes its page on its own. Glyphkeel asks first:
  **Move the page to the trash**, or **Keep the pages and write their files
  again** (`glyphkeel wiki sync TM --delete-missing` or `--restore-missing`).
- Changing a file's `title` renames its page. Pages are moved in Glyphkeel, not
  by moving files.

Safety:

- Glyphkeel never runs git or any other tool: committing the files is up to you.
- It only replaces or removes files it wrote itself. A file in the way that it
  didn't write is left alone and reported, and its page isn't written.
- Everything stays inside the folder: links inside it are not followed. If the
  folder is gone, for example on a drive that isn't connected, nothing in the
  wiki changes.
- Only you choose the folder. Agents can't set up, change or start a mirror.
- The folder is a setting of your computer, kept with your personal settings,
  not in the workspace. Another computer that opens the same workspace, a
  backup or an archive copy writes nowhere until someone chooses a folder
  there. `glyphkeel wiki sync` on the same computer uses the same setting.
- An **encrypted workspace** writes its pages as plain files only after you
  confirm it (`--plain-files`): anyone who can open the folder can read them.

## The agent brief

**Use as the agent brief** marks a page as the project's instructions for
agents. Agents read it before they work on the project. See
[Working with AI agents](../mcp.md).

## When the wiki is switched off

If a project's **Parts** don't include the wiki, its pages can be read but not
changed. Switch it on in the project's settings.
