import type { LucideIcon } from "lucide-react";

import { pageName, type NavigationArea } from "@/components/layout/navigation";
import type {
  NocWall,
  Portal,
  SearchGroup,
  SearchHit,
  SearchKind,
  WallLink,
} from "@/lib/api/generated";

import { SEARCH_KINDS } from "./search-kinds";
import { targetPath } from "./target-path";

/** One line that can be chosen with the arrow keys. */
export type SearchEntry = { key: string } & (
  | { type: "page"; label: string; href: string }
  | { type: "hit"; kind: SearchKind; hit: SearchHit; href: string }
  | { type: "more"; kind: SearchKind; total: number }
  | { type: "watched"; link: WallLink; href: string }
  // Puts its text in the search box, for recent searches and examples.
  | { type: "ask"; text: string }
);

/** Lines under one heading. */
export interface SearchSection {
  key: string;
  label: string;
  icon?: LucideIcon;
  entries: SearchEntry[];
}

/**
 * The pages of the menu whose names, together with their area, have every word
 * of the search. So "settings" finds all settings.
 */
export function pageSection(
  menu: NavigationArea[],
  text: string,
): SearchSection {
  const words = text.toLowerCase().split(/\s+/);
  const pages = menu
    .flatMap((area) =>
      area.items.map((item) => ({
        label: pageName(area, item),
        href: item.href,
      })),
    )
    .filter(({ label }) =>
      words.every((word) => label.toLowerCase().includes(word)),
    );
  return {
    key: "pages",
    label: "Pages",
    entries: pages.map(({ label, href }) => ({
      key: href,
      type: "page",
      label,
      href,
    })),
  };
}

/**
 * Puts pages and matches in the order they are shown. Each kind with more
 * matches than fit ends with a line that shows all of them.
 */
export function searchSections(
  portal: Portal,
  menu: NavigationArea[],
  text: string,
  groups: SearchGroup[],
  only: SearchKind | null,
): SearchSection[] {
  const sections = groups.map(({ kind, total, hits }): SearchSection => {
    const entries: SearchEntry[] = hits.map((hit) => ({
      key: `${kind}-${hit.id}`,
      type: "hit",
      kind,
      hit,
      href: targetPath(portal, hit.target),
    }));
    if (!only && total > hits.length) {
      entries.push({ key: `${kind}-more`, type: "more", kind, total });
    }
    return { key: kind, ...SEARCH_KINDS[kind], entries };
  });
  const pages = only ? [] : [pageSection(menu, text)];
  return [...pages, ...sections].filter(
    (section) => section.entries.length > 0,
  );
}

/** Lines to start from while nothing is typed: recent searches and examples. */
export function startSections(
  recent: string[],
  examples: string[],
): SearchSection[] {
  const asks = (key: string, label: string, texts: string[]) => ({
    key,
    label,
    entries: texts.map((text): SearchEntry => ({
      key: `${key}-${text}`,
      type: "ask",
      text,
    })),
  });
  return [
    asks("recent", "Recent searches", recent),
    asks("examples", "Try asking", examples),
  ].filter((section) => section.entries.length > 0);
}

/** Matches of one kind that stand where the search asked. */
export function filteredSection(
  portal: Portal,
  kind: SearchKind,
  hits: SearchHit[],
): SearchSection[] {
  if (hits.length === 0) return [];
  return [
    {
      key: kind,
      ...SEARCH_KINDS[kind],
      entries: hits.map((hit) => ({
        key: `${kind}-${hit.id}`,
        type: "hit",
        kind,
        hit,
        href: targetPath(portal, hit.target),
      })),
    },
  ];
}

/** Links that are down or weak, as the NOC wall lists them. */
export function watchedSection(portal: Portal, wall: NocWall): SearchSection[] {
  if (wall.links.length === 0) return [];
  return [
    {
      key: "watched",
      ...SEARCH_KINDS.link,
      entries: wall.links.map((link) => ({
        key: `watched-${link.link.link_id}`,
        type: "watched",
        link,
        href: targetPath(portal, { page: "link", id: link.link.link_id }),
      })),
    },
  ];
}
