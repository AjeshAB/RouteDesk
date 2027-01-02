import type { NavigationArea } from "@/components/layout/navigation";
import type { Portal, SearchGroup, SearchKind } from "@/lib/api/generated";

import { listPath } from "./target-path";

/** A chip that narrows the search to one kind. */
export interface KindChip {
  kind: SearchKind;
  /** How many matches there are, once something was searched. */
  total?: number;
}

/** Kinds that always have a chip, if the person has their list in the menu. */
const MAIN_KINDS = ["link", "location", "project", "ticket", "isp"] as const;

/**
 * The chips above the search: the main kinds that the person can open, then
 * any other kind that has matches, and always the chosen one.
 */
export function chipKinds(
  portal: Portal,
  menu: NavigationArea[],
  groups: SearchGroup[] | undefined,
  chosen: SearchKind | null,
): KindChip[] {
  const hrefs = new Set(
    menu.flatMap((area) => area.items.map((item) => item.href)),
  );
  const totals = new Map(groups?.map((group) => [group.kind, group.total]));
  const kinds: SearchKind[] = MAIN_KINDS.filter(
    (kind) => hrefs.has(listPath(portal, kind)) || totals.has(kind),
  );
  for (const group of groups ?? []) {
    if (!kinds.includes(group.kind)) kinds.push(group.kind);
  }
  if (chosen && !kinds.includes(chosen)) kinds.push(chosen);
  return kinds.map((kind) => ({ kind, total: totals.get(kind) }));
}
