// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { FluentBundle, FluentResource } from "@fluent/bundle";

import { PSEUDO_LOCALE, pseudoResource } from "./pseudo";

import enAgents from "./en/agents.ftl?raw";
import enApp from "./en/app.ftl?raw";
import enApprovals from "./en/approvals.ftl?raw";
import enAutomation from "./en/automation.ftl?raw";
import enCalendar from "./en/calendar.ftl?raw";
import enCsv from "./en/csv.ftl?raw";
import enDashboards from "./en/dashboards.ftl?raw";
import enDev from "./en/dev.ftl?raw";
import enDigest from "./en/digest.ftl?raw";
import enEditor from "./en/editor.ftl?raw";
import enFields from "./en/fields.ftl?raw";
import enFolders from "./en/folders.ftl?raw";
import enFirstRun from "./en/first-run.ftl?raw";
import enGantt from "./en/gantt.ftl?raw";
import enImporters from "./en/importers.ftl?raw";
import enGit from "./en/git.ftl?raw";
import enList from "./en/list.ftl?raw";
import enMyWork from "./en/mywork.ftl?raw";
import enPalette from "./en/palette.ftl?raw";
import enPrefs from "./en/prefs.ftl?raw";
import enReader from "./en/reader.ftl?raw";
import enRepeat from "./en/repeat.ftl?raw";
import enReports from "./en/reports.ftl?raw";
import enRules from "./en/rules.ftl?raw";
import enRoadmap from "./en/roadmap.ftl?raw";
import enSafety from "./en/safety.ftl?raw";
import enScheduling from "./en/scheduling.ftl?raw";
import enSearch from "./en/search.ftl?raw";
import enSecurity from "./en/security.ftl?raw";
import enSprints from "./en/sprints.ftl?raw";
import enSwimlanes from "./en/swimlanes.ftl?raw";
import enToday from "./en/today.ftl?raw";
import enWiki from "./en/wiki.ftl?raw";
import ruAgents from "./ru/agents.ftl?raw";
import ruApp from "./ru/app.ftl?raw";
import ruApprovals from "./ru/approvals.ftl?raw";
import ruAutomation from "./ru/automation.ftl?raw";
import ruCalendar from "./ru/calendar.ftl?raw";
import ruCsv from "./ru/csv.ftl?raw";
import ruDashboards from "./ru/dashboards.ftl?raw";
import ruDev from "./ru/dev.ftl?raw";
import ruDigest from "./ru/digest.ftl?raw";
import ruEditor from "./ru/editor.ftl?raw";
import ruFields from "./ru/fields.ftl?raw";
import ruFolders from "./ru/folders.ftl?raw";
import ruFirstRun from "./ru/first-run.ftl?raw";
import ruGantt from "./ru/gantt.ftl?raw";
import ruImporters from "./ru/importers.ftl?raw";
import ruGit from "./ru/git.ftl?raw";
import ruList from "./ru/list.ftl?raw";
import ruMyWork from "./ru/mywork.ftl?raw";
import ruPalette from "./ru/palette.ftl?raw";
import ruPrefs from "./ru/prefs.ftl?raw";
import ruReader from "./ru/reader.ftl?raw";
import ruRepeat from "./ru/repeat.ftl?raw";
import ruReports from "./ru/reports.ftl?raw";
import ruRules from "./ru/rules.ftl?raw";
import ruRoadmap from "./ru/roadmap.ftl?raw";
import ruSafety from "./ru/safety.ftl?raw";
import ruScheduling from "./ru/scheduling.ftl?raw";
import ruSearch from "./ru/search.ftl?raw";
import ruSecurity from "./ru/security.ftl?raw";
import ruSprints from "./ru/sprints.ftl?raw";
import ruSwimlanes from "./ru/swimlanes.ftl?raw";
import ruToday from "./ru/today.ftl?raw";
import ruWiki from "./ru/wiki.ftl?raw";
// The engine's messages about queries, kept with the query language in Rust.
import enQuery from "../../../crates/gk-query/i18n/en/query.ftl?raw";
// The engine's messages about search, Today, the wiki and dates.
import enEngine from "../../../crates/gk-engine/i18n/en/engine.ftl?raw";
// The desktop app's own messages: its dialogs, notifications and the errors
// of its own commands, which the page shows.
import enDesktop from "../../../crates/gk-app/i18n/en/app.ftl?raw";
import ruQuery from "../../../crates/gk-query/i18n/ru/query.ftl?raw";
import ruEngine from "../../../crates/gk-engine/i18n/ru/engine.ftl?raw";
import ruDesktop from "../../../crates/gk-app/i18n/ru/app.ftl?raw";

/** The languages the app has text for, with their message files. */
export const MESSAGES: Readonly<Record<string, readonly string[]>> = {
  en: [enAgents, enApp, enApprovals, enAutomation, enCalendar, enCsv, enDashboards, enDesktop, enDev, enDigest, enEditor, enEngine, enFields, enFolders, enFirstRun, enGantt, enGit, enImporters, enList, enMyWork, enPalette, enPrefs, enQuery, enReader, enRepeat, enReports, enRoadmap, enRules, enSafety, enScheduling, enSearch, enSecurity, enSprints, enSwimlanes, enToday, enWiki],
  ru: [ruAgents, ruApp, ruApprovals, ruAutomation, ruCalendar, ruCsv, ruDashboards, ruDesktop, ruDev, ruDigest, ruEditor, ruEngine, ruFields, ruFolders, ruFirstRun, ruGantt, ruGit, ruImporters, ruList, ruMyWork, ruPalette, ruPrefs, ruQuery, ruReader, ruRepeat, ruReports, ruRoadmap, ruRules, ruSafety, ruScheduling, ruSearch, ruSecurity, ruSprints, ruSwimlanes, ruToday, ruWiki],
};

/** The language the app falls back to. */
export const SOURCE_LANGUAGE = "en";

/**
 * Whether this build offers the pseudo-locale: development builds, and the
 * builds for the development bridge and the sample data, which the
 * screenshot runs use. Release builds don't.
 */
export const PSEUDO_AVAILABLE: boolean = import.meta.env.DEV || __BRIDGE__ || __FAKE__;

/** Picks the best language with messages for a BCP 47 locale. */
export function messageLanguage(locale: string): string {
  if (PSEUDO_AVAILABLE && locale === PSEUDO_LOCALE) {
    return PSEUDO_LOCALE;
  }
  const language = locale.split("-")[0]?.toLowerCase() ?? SOURCE_LANGUAGE;
  return language in MESSAGES ? language : SOURCE_LANGUAGE;
}

/** The languages a person can choose, by tag: those with messages, and the pseudo-locale where offered. */
export function choosableLanguages(): string[] {
  return [...Object.keys(MESSAGES), ...(PSEUDO_AVAILABLE ? [PSEUDO_LOCALE] : [])];
}

/**
 * Builds the message bundle for a language; the pseudo-locale is English,
 * transformed. A syntax error in a file is a bug, so it throws.
 */
export function createBundle(language: string): FluentBundle {
  const pseudo = language === PSEUDO_LOCALE;
  const bundle = new FluentBundle(pseudo ? SOURCE_LANGUAGE : language);
  for (const source of MESSAGES[pseudo ? SOURCE_LANGUAGE : language] ?? []) {
    const resource = new FluentResource(source);
    const errors = bundle.addResource(pseudo ? pseudoResource(resource) : resource);
    if (errors.length > 0) {
      throw new Error(`messages for ${language}: ${errors.map((e) => e.message).join("; ")}`);
    }
  }
  return bundle;
}

/** Languages written right to left, for engines without `Intl.Locale` text info. */
const RTL_LANGUAGES = new Set(["ar", "arc", "ckb", "dv", "fa", "he", "iw", "ks", "ku-arab", "mzn", "nqo", "pnb", "ps", "sd", "syr", "ug", "ur", "yi"]);
/** Scripts written right to left. */
const RTL_SCRIPTS = new Set(["adlm", "arab", "hebr", "mand", "mend", "nkoo", "rohg", "samr", "syrc", "thaa"]);

interface TextInfo {
  direction?: string;
}

/**
 * The writing direction of a BCP 47 locale: what `Intl.Locale` says where it
 * knows (`getTextInfo()`, or the older `textInfo`), else the script, else the
 * language.
 */
export function textDirection(locale: string): "ltr" | "rtl" {
  let tag: Intl.Locale;
  try {
    tag = new Intl.Locale(locale);
  } catch {
    return "ltr";
  }
  const withInfo = tag as Intl.Locale & { getTextInfo?: () => TextInfo; textInfo?: TextInfo };
  const info = typeof withInfo.getTextInfo === "function" ? withInfo.getTextInfo() : withInfo.textInfo;
  if (info?.direction === "rtl" || info?.direction === "ltr") {
    return info.direction;
  }
  const script = (tag.script ?? tag.maximize().script)?.toLowerCase();
  if (script !== undefined) {
    return RTL_SCRIPTS.has(script) ? "rtl" : "ltr";
  }
  const language = tag.language.toLowerCase();
  return RTL_LANGUAGES.has(language) ? "rtl" : "ltr";
}

/**
 * Writes the page's language and direction onto `<html>`: the language of
 * the messages shown, and the direction of the active locale (the language
 * chosen in Preferences, else the system's), so that the layout and every
 * part that follows the root's direction mirror together.
 */
export function applyLanguage(activeLocale: string, root: HTMLElement): void {
  root.lang = messageLanguage(activeLocale);
  root.dir = textDirection(activeLocale);
}
