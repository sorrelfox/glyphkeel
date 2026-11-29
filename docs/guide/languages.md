<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Languages

## The interface language

Glyphkeel speaks English and Russian. Every word it shows, in the app and on
the command line, comes from translation files, so other languages can be added
without changing the program. A [Russian version of the getting-started
guide](../ru/guide/getting-started.md) is there too.

Choose the language in Preferences › **Language** › **Language of the
interface**; each language is listed by its own name (**Русский**). **System**
follows your computer, and falls back to English when Glyphkeel has no text in
that language. The change applies at once.
It applies to the app's own windows, notifications and tray menu too.

The command line uses the same choice. To give it another language, set
`GLYPHKEEL_LANG` (for example `GLYPHKEEL_LANG=ru`) or add `--lang ru` to one
command; see [the command line](../cli.md). What the MCP server tells agents
stays in English.

## Dates, numbers and durations

In the app, dates, times and numbers are written as your system's locale writes
them, whatever the language of the text. Preferences › Language shows the
locale in use. The command line writes them in the formats of its language
(`27 нояб. 2026` with `--lang ru`). The first day of the week is a workspace
setting (Preferences › Time), not part of the language.

Dates and durations that you type take these forms:

- dates as `2026-12-31`, or in words such as `today`, `fri`, `next mon`,
  `in 2 weeks` or `dec 1`;
- durations as `90m`, `1.5h` (or `1,5h`), `1h 30m`, `1:30`, `2d` or `1w`.

These words are English in every language: `завтра` or `пт` are not read as
dates. The same goes for repeating rules typed as text (`every 2 weeks`).

The [query language](../query-language.md) and the names of command-line options
and MCP tools stay in English, so that scripts and agents work everywhere.

## Searching in other languages

Search finds whole words, and parts of words of three letters or more, in any
script; capitals don't matter. Only English has word forms: `tasks` finds
`task`. In Russian, type the start of a word to find all its forms: `задач`
finds «задача», «задачи» and «задачам», while `задачи` finds only «задачи».
«ё» and «е» are different letters to search.

## Spelling

The editor checks spelling as you type. Right-click a marked word for
suggestions.

- **On Linux** it uses the system's English (US) Hunspell dictionary:
  `hunspell-en-US` on Fedora, `hunspell-en-us` on Debian and Ubuntu. Without
  one, nothing is marked.
- **On Windows** it uses the languages added in Settings › Time & language ›
  Language & region.

## Translating Glyphkeel

The texts are [Fluent](https://projectfluent.org/) files, with one folder per
language:

- `ui/src/i18n/en/` holds the app's texts;
- `crates/*/i18n/en/` hold the texts of the command line, the MCP server and the
  engine's messages.

A translation is a copy of these folders under its language code, such as
`ru/`. Fluent handles plurals and word order, so a translation never needs to
glue words together. [Translating Glyphkeel](../translating.md) has the rules,
the checks and the Russian glossary. If you would like to translate Glyphkeel,
please open an issue first; [CONTRIBUTING.md](../../CONTRIBUTING.md) describes
how to send a change.
