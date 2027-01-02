"use client";

import { Maximize2, X } from "lucide-react";
import Link from "next/link";

import { ICON_BUTTON_LOOK } from "@/components/ui/icon-button-look";
import { Loading } from "@/components/ui/loading";
import { TextLink } from "@/components/ui/text-link";
import { useCan } from "@/features/auth/current-user-provider";
import { formatCheckTime } from "@/features/monitoring/format-check-time";
import type { NocWall } from "@/lib/api/generated";
import { classNames } from "@/lib/class-names";

import { MiniWallRow } from "./mini-wall-row";
import { useLiveWall } from "./use-live-wall";

/** More rows than this belong on the full wall. */
const MOST_ROWS = 40;

/**
 * A small NOC wall beside every page: the counts, and the links that are down
 * or weak, newest problem first. On wide screens it is a column on the right.
 * On narrower ones it lies over the page, with its own button to close it.
 */
export function MiniWall({ onClose }: { onClose: () => void }) {
  const wall = useLiveWall({ isEnabled: true });
  const canOpen = useCan("monitoring.view");
  const data = wall.data;
  const rows = data?.links.slice(0, MOST_ROWS) ?? [];
  const more = (data?.links.length ?? 0) - rows.length;
  return (
    <aside
      aria-label="Live links"
      className="slide-in-right rounded-panel border-line bg-panel fixed inset-y-3 right-3 z-40 flex w-[min(20rem,calc(100vw-1.5rem))] flex-col overflow-hidden border shadow-xl xl:sticky xl:top-3 xl:right-auto xl:bottom-auto xl:z-auto xl:h-[calc(100vh-1.5rem)] xl:w-72 xl:shrink-0 xl:shadow-none"
    >
      <header className="border-line flex items-center gap-2 border-b py-2 pr-2 pl-4">
        <LiveDot wall={data} />
        <h2 className="flex-1 font-semibold">Live links</h2>
        <Link
          href="/operations/noc-wall"
          aria-label="Open the NOC wall"
          title="Open the NOC wall"
          className={ICON_BUTTON_LOOK}
        >
          <Maximize2 size={16} aria-hidden />
        </Link>
        <button
          type="button"
          aria-label="Hide live links"
          title="Hide live links"
          onClick={onClose}
          className={ICON_BUTTON_LOOK}
        >
          <X size={18} aria-hidden />
        </button>
      </header>
      {!data ? (
        wall.isError ? (
          <p className="text-ink-muted px-4 py-6 text-sm">
            The links could not be loaded. It tries again by itself.
          </p>
        ) : (
          <Loading />
        )
      ) : (
        <>
          <MiniCounts wall={data} />
          {data.is_stopped && (
            <p className="bg-warn-soft text-warn mx-3 mb-2 rounded-xl px-3 py-2 text-sm">
              No link was checked lately, so this may be out of date.
            </p>
          )}
          <div className="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
            {rows.length === 0 ? (
              <p className="text-ink-muted flex items-center gap-2 px-2 py-4 text-sm">
                <span
                  aria-hidden
                  className="bg-good-mark size-2.5 rounded-full"
                />
                Every link works.
              </p>
            ) : (
              <ol aria-label="Links with a problem">
                {rows.map((entry) => (
                  <MiniWallRow
                    key={entry.link.link_id}
                    entry={entry}
                    now={wall.dataUpdatedAt}
                    canOpen={canOpen}
                  />
                ))}
              </ol>
            )}
            {(more > 0 || data.is_cut) && (
              <p className="px-2 py-2 text-sm">
                <TextLink href="/operations/noc-wall">
                  See the rest on the NOC wall
                </TextLink>
              </p>
            )}
          </div>
          <footer className="border-line text-ink-muted border-t px-4 py-2 text-xs">
            {data.last_checked_at
              ? `Last check ${formatCheckTime(data.last_checked_at)}. Refreshes by itself.`
              : "No link was checked yet."}
          </footer>
        </>
      )}
    </aside>
  );
}

/** A dot that pulses red while links are down, and stays green otherwise. */
function LiveDot({ wall }: { wall: NocWall | undefined }) {
  const isDown = (wall?.down ?? 0) > 0;
  return (
    <span
      aria-hidden
      className={classNames(
        "size-2.5 shrink-0 rounded-full",
        isDown ? "pulse-dot bg-bad-mark" : "bg-good-mark",
      )}
    />
  );
}

/** Down, weak and up, with the sites left without a working link. */
function MiniCounts({ wall }: { wall: NocWall }) {
  const counts = [
    { label: "Down", value: wall.down, mark: "bg-bad-mark" },
    { label: "Weak", value: wall.weak, mark: "bg-warn-mark" },
    { label: "Up", value: wall.up, mark: "bg-good-mark" },
  ];
  const sites = [
    wall.locations_down > 0 &&
      `${wall.locations_down} ${wall.locations_down === 1 ? "site" : "sites"} cut off`,
    wall.locations_on_backup > 0 && `${wall.locations_on_backup} on backup`,
  ].filter(Boolean);
  return (
    <div className="flex flex-col gap-2 px-3 py-3">
      <dl className="grid grid-cols-3 gap-2">
        {counts.map(({ label, value, mark }) => (
          <div key={label} className="bg-well rounded-xl px-3 py-2">
            <dt className="text-ink-muted flex items-center gap-1.5 text-xs font-medium">
              <span aria-hidden className={`size-2 rounded-full ${mark}`} />
              {label}
            </dt>
            <dd className="text-xl font-semibold tracking-tight [font-variant-numeric:normal]">
              {value}
            </dd>
          </div>
        ))}
      </dl>
      {sites.length > 0 && (
        <p className="text-ink-soft px-1 text-sm">{sites.join(", ")}.</p>
      )}
    </div>
  );
}
