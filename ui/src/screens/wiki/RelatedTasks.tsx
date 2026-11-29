// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { ChevronDown } from "lucide-react";
import { useId, useState } from "react";

import { classes } from "../../classes";
import { PriorityGlyph, usePriorityName } from "../../components/Glyphs";
import { useCall } from "../../data/hooks";
import { opKey } from "../../data/queries";
import { type Category, type RelatedGroup, type RelatedTask, type WikiRelatedTasks } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { readPref, writePref } from "../../prefs/store";
import { useDayFormat } from "../board/CardView";
import styles from "./Wiki.module.css";

/** The groups of the panel, in order. */
export const RELATED_GROUPS = ["link_here", "mentioned", "from_macros"] as const satisfies readonly (keyof WikiRelatedTasks)[];
export type RelatedGroupName = (typeof RELATED_GROUPS)[number];

/** The personal preference that keeps which groups are folded. */
const COLLAPSED_PREF = "wikiRelatedCollapsed";

/** The folded groups, as kept for this person. */
export function loadCollapsed(): RelatedGroupName[] {
  const stored = readPref(COLLAPSED_PREF);
  return Array.isArray(stored) ? RELATED_GROUPS.filter((name) => stored.includes(name)) : [];
}

/** A status category's hue, for the chip. */
function categoryHue(category: Category): string {
  switch (category) {
    case "in_progress":
      return "hue-blue";
    case "done":
      return "hue-green";
    default:
      return "hue-grey";
  }
}

/**
 * The tasks connected to a page, under it in the aside: those that link to
 * it, those it names by key, and those its task lists find. Each group can
 * be folded, which is kept for the person; closed tasks are counted, and
 * shown when asked for.
 */
export function RelatedTasks({ page, onOpenTask }: { page: string; onOpenTask: (key: string) => void }) {
  const t = useT();
  const [closed, setClosed] = useState(false);
  const [collapsed, setCollapsed] = useState<RelatedGroupName[]>(loadCollapsed);
  const call = useCall();
  const input = { page, closed };
  // The groups stay while closed tasks come or go, so nothing jumps.
  const related = useQuery({ queryKey: opKey("wiki.related_tasks", input), queryFn: () => call("wiki.related_tasks", input), placeholderData: keepPreviousData });
  const closedId = useId();
  const toggle = (name: RelatedGroupName) => {
    setCollapsed((was) => {
      const next = was.includes(name) ? was.filter((other) => other !== name) : [...was, name];
      writePref(COLLAPSED_PREF, next);
      return next;
    });
  };
  const data = related.data;
  const hidden = data === undefined ? 0 : RELATED_GROUPS.reduce((sum, name) => sum + data[name].closed, 0);
  return (
    <section className={styles.asideGroup} aria-label={t("wiki-related")} data-related="">
      <span className={classes("caption", styles.asideCaption)}>{t("wiki-related")}</span>
      {data !== undefined &&
        RELATED_GROUPS.map((name) => (
          <Group key={name} name={name} group={data[name]} showClosed={closed} folded={collapsed.includes(name)} onToggle={() => { toggle(name); }} onOpenTask={onOpenTask} />
        ))}
      {(hidden > 0 || closed) && (
        <label className={classes(styles.relatedClosed, styles.small)} htmlFor={closedId}>
          <input id={closedId} type="checkbox" className="check" checked={closed} onChange={(event) => { setClosed(event.target.checked); }} />
          {closed ? t("wiki-related-closed-shown") : t("wiki-related-closed", { count: hidden })}
        </label>
      )}
    </section>
  );
}

interface GroupProps {
  name: RelatedGroupName;
  group: RelatedGroup;
  showClosed: boolean;
  folded: boolean;
  onToggle: () => void;
  onOpenTask: (key: string) => void;
}

function Group({ name, group, showClosed, folded, onToggle, onOpenTask }: GroupProps) {
  const t = useT();
  const listId = useId();
  const shown = showClosed ? group.total : group.total - group.closed;
  return (
    <div className={styles.relatedGroup} data-related-group={name}>
      <button type="button" className={styles.relatedHead} aria-expanded={!folded} aria-controls={listId} onClick={onToggle}>
        <ChevronDown className={classes("ic s muted", styles.chevronIcon, folded && styles.closed)} aria-hidden="true" />
        <span className="grow truncate">{t(`wiki-related-${name.replaceAll("_", "-")}`)}</span>
        <span className={classes("faint", styles.relatedCount)} data-count={shown}>
          {t("wiki-related-count", { count: shown })}
        </span>
      </button>
      {!folded && (
        <ul id={listId} className={styles.relatedList}>
          {group.items.length === 0 && <li className={classes("faint", styles.small)}>{t(`wiki-related-none-${name.replaceAll("_", "-")}`)}</li>}
          {group.items.map((task) => (
            <li key={task.key}>
              <Row task={task} onOpenTask={onOpenTask} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function Row({ task, onOpenTask }: { task: RelatedTask; onOpenTask: (key: string) => void }) {
  const t = useT();
  const priorityName = usePriorityName();
  const day = useDayFormat();
  return (
    <button type="button" className={classes(styles.relatedRow, task.closed === true && styles.relatedDone)} data-related-task={task.key} onClick={() => { onOpenTask(task.key); }}>
      <span className={styles.relatedLine}>
        <span className="key">{task.key}</span>
        <span className="muted truncate grow">{task.title}</span>
      </span>
      <span className={styles.relatedMeta}>
        <span className={classes("chip", categoryHue(task.status.category))}>{task.status.name}</span>
        {task.priority !== "none" && <PriorityGlyph priority={task.priority} label={priorityName(task.priority)} />}
        {task.due_date !== undefined && <span className="faint">{t("wiki-related-due", { date: day(task.due_date) })}</span>}
      </span>
    </button>
  );
}
