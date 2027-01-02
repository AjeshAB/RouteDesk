"use client";

import { hashKey, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { findNewlyDown } from "@/features/noc-wall/find-newly-down";
import { LIVE_WALL_KEY, useLiveWall } from "@/features/noc-wall/use-live-wall";
import type { NocWall, WallLink } from "@/lib/api/generated";
import { classNames } from "@/lib/class-names";

import { describeDownLinks } from "./describe-down-links";
import { readKnownDownLinks, saveKnownDownLinks } from "./known-down-links";
import { announceLinksDown } from "./link-down-event";
import { LinkDownToast } from "./link-down-toast";

/** More toasts than this at once would cover the page. The oldest go first. */
const MOST_AT_ONCE = 3;

interface Toast {
  id: number;
  links: WallLink[];
}

/**
 * Watches the links on every page of the operations portal and raises a toast
 * when some go down. All links that went down at the same look share one
 * toast, so that a power cut brings one message and not fifty. Each toast flies
 * into the alert bell when its time is up.
 */
export function LinkDownToasts({
  besideMiniWall,
}: {
  /** Whether the small wall takes the right of wide screens, to keep clear of. */
  besideMiniWall: boolean;
}) {
  const client = useQueryClient();
  const [toasts, setToasts] = useState<Toast[]>([]);
  // The toasts read the same answers as the small wall. This keeps them coming
  // while that wall is closed.
  useLiveWall({ isEnabled: true });

  useEffect(() => {
    let known = readKnownDownLinks();
    const hash = hashKey(LIVE_WALL_KEY);
    return client.getQueryCache().subscribe((event) => {
      if (event.type !== "updated" || event.action.type !== "success") return;
      if (event.query.queryHash !== hash) return;
      const wall = event.query.state.data as NocWall | undefined;
      if (!wall) return;
      const change = findNewlyDown(known, wall.links);
      known = new Set(change.downIds);
      saveKnownDownLinks(change.downIds);
      // Old figures would only bring old news.
      if (wall.is_stopped || change.newlyDown.length === 0) return;
      const links = change.newlyDown;
      setToasts((shown) =>
        [...shown, { id: event.query.state.dataUpdatedAt, links }].slice(
          -MOST_AT_ONCE,
        ),
      );
      announceLinksDown({
        count: links.length,
        cutOff: describeDownLinks(links).cutOff,
      });
    });
  }, [client]);

  function remove(id: number) {
    setToasts((shown) => shown.filter((toast) => toast.id !== id));
    // The alerts about these links are likely in by now.
    void client.invalidateQueries({ queryKey: ["alerts"] });
  }

  return (
    <ol
      aria-label="Links that went down"
      aria-live="polite"
      className={classNames(
        "pointer-events-none fixed top-20 right-3 z-50 flex w-[min(24rem,calc(100vw-1.5rem))] flex-col gap-2",
        // The small wall is 30% of the window wide there, and at least 20rem,
        // with the gaps around it.
        besideMiniWall && "xl:right-[calc(max(30vw,20rem)+1.5rem)]",
      )}
    >
      {toasts.map((toast) => (
        <LinkDownToast
          key={toast.id}
          links={toast.links}
          onGone={() => remove(toast.id)}
        />
      ))}
    </ol>
  );
}
