"use client";

import type { TicketView } from "@/lib/api/generated";
import { replaceAddressQuery, useAddressQuery } from "@/lib/use-address-query";

import {
  completeSettings,
  isSameSettings,
  parseSettings,
  type ViewSettings,
} from "./view-settings";

/**
 * The open view and what was changed in it since.
 *
 * Both are kept in the address. Going back from a ticket returns to the same
 * list, and the address can be sent to a colleague.
 */
export function useViewState(views: [TicketView, ...TicketView[]]) {
  const params = useAddressQuery();
  const view = views.find((item) => item.id === params.get("view")) ?? views[0];
  const saved = completeSettings(view.settings);
  const settings = parseSettings(params.get("settings")) ?? saved;

  /** Puts the open view and its changes in the address. */
  function write(viewId: string, changed: ViewSettings | null) {
    const next = new URLSearchParams({ view: viewId });
    if (changed) next.set("settings", JSON.stringify(changed));
    replaceAddressQuery(next);
  }

  return {
    view,
    settings,
    isChanged: !isSameSettings(saved, settings),
    /** Changes what is shown, without saving it. */
    change: (part: Partial<ViewSettings>) => {
      const next = { ...settings, ...part };
      write(view.id, isSameSettings(saved, next) ? null : next);
    },
    /** Opens a view as it was saved. */
    open: (id: string) => write(id, null),
  };
}
