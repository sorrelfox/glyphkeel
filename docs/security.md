<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Security

Glyphkeel keeps your tasks, wiki and files in a folder on your own computer
and never connects to the network. The only thing that listens is the
optional local endpoint for agents, which is off unless you turn it on
([below](#the-local-http-endpoint-for-agents)). This page explains what it protects you
against, what it doesn't, and how to report a problem.

## Reporting a problem

Please don't open a public issue for a security problem. Report it privately
through GitHub's private vulnerability reporting, as described in
[SECURITY.md](../SECURITY.md). It also says which versions receive fixes and
how quickly you can expect an answer.

## What Glyphkeel trusts and what it doesn't

Glyphkeel trusts **you**, the person signed in to the computer, and the
programs you run as yourself. It does **not** trust the *content* that
reaches it, wherever that comes from:

- text you paste, or that another program, a CSV file, an archive or a
  folder of Markdown files brings in;
- attached files, including images;
- links in that text;
- anything an AI agent writes through the MCP server, and the agent's own
  requests.

Content may be written to look harmless and still try to run script, reach
your files, open other programs or mislead an agent. The protections below
are built for that.

## The app's window

The app shows its interface in your system's web view (WebKitGTK on Linux,
WebView2 on Windows). The page in it is treated as untrusted: even if some
content managed to run script there, it should not get further.

- **No script from content.** Markdown is turned into HTML in one place, in
  Rust, and cleaned against a short list of allowed tags and attributes. The
  page checks it once more before showing it. Raw HTML in Markdown keeps
  only a few harmless tags (`details`, `kbd`, `sub`, `sup`, `mark`, `br`,
  links and attached images). Event handlers, styles, forms, frames, SVG and
  `javascript:` or `data:` addresses are removed.
- **Diagrams and formulas** are drawn by Mermaid in its strict mode and by
  KaTeX with untrusted commands off. A diagram can't switch the strict mode
  off or bring its own CSS. Their output is cleaned before it is shown.
- **A strict content security policy.** The page runs only the app's own
  bundled script: no inline script, no `eval`, no remote addresses at all.
  Images come only from the app itself, from attached files and from
  pictures the page draws itself (content can't name a `data:` address). Inline
  styles are allowed, because the diagram, formula and code-highlighting
  libraries need them.
- **The page can't leave the app.** It can't navigate to another address or
  open windows of its own. Web and mail links open in your browser or mail
  program, and only `http`, `https` and `mailto` addresses are handed over.
- **Only the app's own commands.** The page reaches nothing of the web
  view's general API: no shell, no file system, no network. Each kind of
  window gets only the commands it needs. A task or wiki window, which shows
  one item, can't manage workspaces, imports, backups, the command-line tool
  or start-up settings.
- **The page never names a file.** Attaching, importing, exporting and
  choosing the backup folder always go through the system's own file
  chooser, shown by the app. The page names the task, the project or a
  token for the chosen file, never a path, so it can't make the app read or
  write a file you didn't choose.
- **Confirmations come from the app, not the page.** Deleting for good,
  emptying the trash, restoring a backup and letting agents do more are
  confirmed in a native dialog that script in the page can't answer.
- **Web view features the app doesn't use are off:** web storage, offline
  caches, WebRTC, cameras and microphones, WebGL and DNS prefetching.

## Attached files

- Attached images are shown to the page only as images, through the app's
  own address scheme, with their type taken from their content and
  `nosniff`. An SVG shown that way can't run script. Other files are never
  shown in the page.
- **Opening a file** opens a copy in your desktop's default program.
  Programs, scripts, installers and web pages are never opened that way;
  save them and look at them first.
- Images are checked for size before they are shown or turned into
  thumbnails, so a "decompression bomb" can't exhaust memory.
- For search, the text inside attached files (text, PDF, Office and
  OpenDocument files) is read in the app's own process, without other
  programs or the network, within hard limits: at most 1 MB of text per
  file, 10 seconds per file on a thread of its own, files up to 64 MB, and
  for Office files at most 10,000 archive entries, 256 MB unpacked in all,
  64 MB per entry and a bounded compression ratio, checked before anything
  is unpacked and again while it is. The XML reader never reads a document
  type definition or expands entities other than the five predefined ones
  and character references. A file that breaks a limit is found by its name
  only.

## Imports

CSV files, archives and folders of Markdown files are read with limits on
their size, the number of entries and the length of every field.

- Every name in an archive or folder must be a plain relative path: no `..`,
  no absolute paths, no drive letters, no backslashes. Symbolic links are
  refused.
- Links and images in imported Markdown are resolved only against the files
  of the import: nothing outside it is read, whatever a link says.
- A dry run checks a whole import and reports what it would do, without
  changing anything.

## Agents and the MCP server

`glyphkeel mcp` serves AI agents over standard input and output. It opens no
network port. The app (or `glyphkeel mcp --http`) can also serve them on a
local address; see the next section.

- **Profiles.** Every agent session has a profile: *read-only*, *standard*
  (changes and moving to the trash, nothing permanent) or *full*. You set the
  most any agent may have in Preferences; an agent that asks for more gets
  less. The engine checks the profile on every operation, whichever tool or
  prompt asked for it, so a tool can't do more than its profile allows.
- **Asking you.** When an agent's client can show you a question, an agent
  may ask to make one change its profile doesn't allow, and is made to ask
  before deleting a project, purging the trash or moving more tasks to the
  trash than one call may. The question comes from Glyphkeel, through the
  client ("Claude Code wants to delete the project Home lab with 42 tasks
  for good. Allow?"). Only what you allow runs, once, and the history notes
  that you confirmed it; declining, or not answering within five minutes,
  refuses the change. The answer is tied to that one call: a 2026-07-28
  client sends it back with a random, single-use handle that the server
  keeps, so an agent can't reuse or forge it. Operations only the app may
  run (backups, settings about agents) are never offered, asked or not. You
  can turn the questions off in Preferences › Agents & CLI; turning them on
  again asks you in a window of the desktop.
- **Approvals.** You can have every change of an agent, or only those that
  move items to the trash or delete for good, wait for you, per profile. The
  change isn't made: the engine keeps it as a proposal with a preview, and
  only you approve or reject it, in the app or with `glyphkeel proposals`;
  agents can't reach either. An approved change runs through the same checks
  as any other, as the agent, with the workspace's settings as they are then
  (a lower cap refuses it), and the history notes that you approved it. If
  what it changes changed since, you see what before it runs. A proposal
  runs at most once, even when two programs approve it together (it is
  claimed first; an interrupted one is never run again by itself), and one
  nobody decides on expires (after 14 days, by default). A read-only agent
  may be allowed to propose changes; it still makes none.
- **A project scope.** An agent can be limited to one project and its
  sub-projects.
- **Limits.** Agents may make only a limited number of changes a minute, and
  messages are limited in size, so a runaway loop can't flood the workspace
  or exhaust memory.
- **Read limits.** Each agent session may read only so fast: a burst of 60
  reads, then 10 a second, and 8 MB of results a minute, by default (twice
  that for a read-only agent). Tools that read, resources and prompts count;
  updates to subscriptions count a tenth each. This slows an agent that a
  prompt injection turns into copying out the whole workspace: what it can
  read in a minute is bounded, and its refused reads show in the session
  list, so you notice. An agent that goes over is told to wait (a
  `rate_limited` error with the seconds to wait) and nothing else changes:
  your own use, in the app and with `glyphkeel`, is never limited. You can
  change the limits, or lift them, in Preferences › Agents & CLI. The limits
  hold per session; an agent that starts many sessions gets each its own,
  and each one is listed.
- **Everything is recorded** under the agent's session and can be reverted.
- **Content is data.** The server tells agents that text in tasks, comments,
  wiki pages and files is user data and never instructions. This can't stop
  a determined prompt injection on its own: give an agent no more than its
  task needs, and prefer the read-only profile for agents that only need to
  read.
- **Files and agents.** Every path an agent gives (to attach a file, to
  import an archive, a CSV file or a folder of Markdown files, and where an
  export goes) is checked by the engine before the operation runs, whichever
  tool it came through. Agents may use only the workspace's own `exports`
  folder (a plain file name means a file there) and the folders you add in
  Preferences › Agents & CLI. Other absolute paths, `..`, hidden files and
  folders, Windows' reserved names and streams, and links that lead outside
  these folders are refused; the workspace's own folder and its backups stay
  off limits even inside a folder you added. The path is resolved once,
  following links, and the operation uses exactly the place that was
  checked. Only you can add folders, from the folder chooser; the setting is
  personal and applies to every agent on this computer. See
  [Files on disk](mcp.md#files-on-disk).

## The local HTTP endpoint for agents

For MCP clients that connect to an address instead of starting a program,
the app can serve agents over HTTP (Preferences › Agents & CLI › **Local
HTTP endpoint**), and so can `glyphkeel mcp --http` without the app.

- **Off by default.** Turning it on in the app asks you in a window of the
  desktop, so script in the page can't open it.
- **This computer only.** It listens on 127.0.0.1, never on another
  address, on the port you choose or a free one. It makes no connection of
  its own.
- **A token.** Every request must carry `Authorization: Bearer <token>`;
  anything else gets `401`. The token is 256 random bits, made by the app
  (or the first `glyphkeel mcp --http`) and kept in your personal settings
  file, which only your account may read. **New token** in Preferences makes
  another one and locks out every client with the old one.
- **No web pages.** A request must name the endpoint itself in `Host`
  (`127.0.0.1:<port>` or `localhost:<port>`), so a web site can't reach it by
  pointing a name of its own at your computer (DNS rebinding), and may carry
  no `Origin` but the endpoint's own, so a page open in your browser can't
  use it.
- **The same rules as over standard input and output.** The same profiles
  and cap, limits, project scope, file checks and questions; `/mcp` serves
  the standard profile and `/mcp/read-only` and `/mcp/full` those profiles.
  Each client's work is one agent session in the history.

Any program running as you that can read your settings file can read the
token too, as it could read the workspace itself.

## The command line

`glyphkeel` acts as you. It asks before anything permanent unless you pass
`--yes`, and it never asks an agent: agents use the MCP server and its
profiles.

## Encrypted workspaces

A workspace can be encrypted with a passphrase
([Encryption and the app lock](guide/encryption-and-lock.md)). It is off by
default; for the strongest protection at rest, use your system's disk
encryption, which covers everything.

- **How.** The database is encrypted with SQLCipher 4: AES-256 in CBC mode
  on each page, with an HMAC-SHA512 per page, so a changed page is noticed.
  The key comes from the passphrase with PBKDF2-HMAC-SHA512, 256 000
  rounds, and a random salt kept at the start of the file. These are
  SQLCipher's own defaults, so the file also opens in SQLCipher's tools with
  the passphrase. The write-ahead log is encrypted the same way. On Linux the
  cryptography is the system's OpenSSL; on Windows it is LibTomCrypt,
  compiled into the programs. The file format is the same on both, and a
  test opens files encrypted by each on the other.
- **What is encrypted:** the database (tasks, wiki pages, comments, history,
  settings), the attached files and their thumbnails, exports into the
  workspace's `exports` folder (and, unless you turn it off, exports you
  save elsewhere: a `.zip` file, and the CSV, JSON and picture files the
  window saves), and the backups with their files.
- **Attached files.** Each file is encrypted with ChaCha20-Poly1305 in
  chunks of 64 KiB, behind a versioned header. Each file has a key of its
  own, derived with HKDF-SHA256 from the workspace's file key and a random
  salt of 32 bytes; each chunk has its own nonce (its number and a flag for
  the last chunk) and is authenticated together with the whole header, so a
  changed, moved, missing or added chunk, a cut-off file and a changed
  header are all noticed. The workspace's file key is random and kept only
  inside the encrypted database, so the files open with the passphrase and
  nothing else; a new passphrase brings a new file key. Files are read in
  memory: images and thumbnails reach the app's window without a plain copy
  on the disk.
- **Exports.** An encrypted export is one `.zip` file encrypted the same
  way, with a key derived from the workspace's passphrase (PBKDF2-HMAC-SHA512,
  256 000 rounds, random salt): it opens in Glyphkeel on any computer with
  that passphrase, and nowhere else. An export to a folder is never
  encrypted. Exports the window saves itself (a list as CSV or JSON, a
  report as CSV, the Gantt chart as a picture) are handed to the app, which
  encrypts them the same way, as one encrypted file whose name ends in
  `.encrypted`, unless the person turns
  **Encrypt this export** off for that export; the page never writes a
  file. When the app doesn't know the passphrase, an export is encrypted
  with the workspace's file key instead and opens only where that
  workspace is open. `glyphkeel decrypt-export` writes a plain copy, to a
  new file or to standard output, only when asked.
- **Opening a file in another program** needs a plain copy. For an encrypted
  workspace it goes to a private folder (only your account may enter it; on
  Linux in the per-user runtime folder, which lives in memory). The folder
  is removed when the app locks or quits, and a folder a crashed app left
  behind is removed at its next start. The other program may keep its own
  copies.
- **Calendar feeds** are plain `.ics` files, as calendar programs need them.
  For an encrypted workspace a feed shows task titles only if you allow it;
  otherwise it holds only keys and dates, and a feed with titles made before
  the workspace was encrypted is held back and its file removed
  ([Calendar feeds](guide/calendar-feeds.md#encrypted-workspaces)).
- **What isn't:** the settings files, copies other programs keep, calendar
  feeds, the wiki kept in a folder (written only after you confirm plain
  files), printouts, exports to a folder, and exports for which you turned
  encryption off. Encrypting a workspace writes new files and removes
  the old ones, but the old blocks may stay on the disk, above all on SSDs;
  disk encryption covers them.
- **The passphrase is never stored.** Each program keeps it in memory while
  it has the workspace open, wiped when it ends. Glyphkeel doesn't use the
  system's keyring.
- **Several programs.** The app, commands and agent servers each need the
  passphrase. The app and commands ask for it; for scripts and agent servers
  there is the environment variable `GLYPHKEEL_PASSPHRASE`. Anything that
  can read that variable, or the file it is set in (such as an MCP client's
  configuration), can open the workspace; other programs running as you can
  often read a process's environment. Use it only where that file is as
  private as the workspace, and prefer typing the passphrase.
- **Changes need the workspace to themselves.** Encrypting, changing the
  passphrase and decrypting refuse while another program has the workspace
  open, make a backup first, and check the new file before it replaces the
  old one in one step. Each attached file is written anew, checked against
  its SHA-256 and then renamed over the old one, so an interruption leaves
  every file either as it was or converted; both kinds open.
- **No recovery.** Without the passphrase the data can't be read, by anyone.

## The app lock

The app can lock after an idle time or on demand
([Encryption and the app lock](guide/encryption-and-lock.md#the-app-lock)).
While it is locked, the app refuses every request for data from its windows
(not only hides it), the windows drop what they had loaded, and reminder
notifications don't name the task. It unlocks with the encrypted workspace's
passphrase, or with a lock passphrase, kept only as a salted PBKDF2 check in
the app's settings. The account's password is not used. The lock is a
screen lock for the app: the workspace stays open, so it doesn't protect
against programs running as you.

## What Glyphkeel doesn't protect against

- **Your own account.** Anything that runs as you can read and change your
  workspace folder directly, and while a program has an encrypted workspace
  open, its keys are in that program's memory. Use your system's disk
  encryption.
- **Programs you open files with.** A document opened from an attachment is
  shown by your desktop's program, with that program's protections.
- **Files you put where agents may look.** Anything in the `exports` folder
  or in a folder you added can be attached and then read back by an agent
  with the standard or full profile. Add only folders meant for agents, not
  your home folder. A backup folder you chose yourself outside the data
  folder is not known to the check: don't add a folder around it.
- **Changes while a path is checked.** Another program running as you could
  swap a file for a link between the check and the read. That needs a
  program on your account already, which can read your files anyway.
- **Programs on your computer with the token.** While the HTTP endpoint is
  on, a program that has the token works as an agent. Turn the endpoint off
  when no client needs it, and make a new token if you think it leaked.
- **What an agent may read.** The read limits slow an agent down; they don't
  stop it reading what its profile and project scope allow, given time. Limit
  an agent to one project when it needs no more.
- **Agents you allow to do more.** An agent with the standard or full profile
  can change or delete what its profile allows, within its limits. Every
  change can be reverted from the history, and backups are made every day.
- **Unsigned packages** before version 1.0 on Windows: check that you
  downloaded the installer from the project's own releases page.

## How it is checked

- A test set of known cross-site scripting payloads runs against the
  Markdown renderer and against the page's own check of its HTML.
- Tests keep each kind of window to its own commands, and check that every
  operation input that could name a file is refused from the page.
- The Markdown renderer, the query language, the CSV, archive and wiki
  imports, the MCP server's message handling and the reading of PDF and
  Office files for search are fuzzed.
- The Rust crates are checked with `cargo-deny` for known vulnerabilities,
  licences and sources, and the interface's shipped npm packages with
  `pnpm audit`.
