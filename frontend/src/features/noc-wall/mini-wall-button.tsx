"use client";

import { MonitorDot } from "lucide-react";

import { classNames } from "@/lib/class-names";

import { useLiveWall } from "./use-live-wall";

interface MiniWallButtonProps {
  isShown: boolean;
  onToggle: () => void;
}

/**
 * Opens and closes the small wall of links beside the pages. A red dot on it
 * says that links are down, so it warns even while the wall is closed.
 */
export function MiniWallButton({ isShown, onToggle }: MiniWallButtonProps) {
  const down = useLiveWall({ isEnabled: true }).data?.down ?? 0;
  const label = isShown ? "Hide live links" : "Show live links";
  return (
    <button
      type="button"
      aria-pressed={isShown}
      aria-label={down > 0 ? `${label}, ${down} down` : label}
      title={label}
      onClick={onToggle}
      className={classNames(
        "relative grid size-11 shrink-0 place-items-center rounded-[10px] transition-colors duration-150 lg:size-9",
        isShown
          ? "bg-brand-soft text-brand-dark"
          : "text-ink-soft hover:bg-well",
      )}
    >
      <MonitorDot size={18} aria-hidden />
      {down > 0 && (
        <span
          aria-hidden
          className="bg-bad-mark ring-panel absolute top-1.5 right-1.5 size-2 rounded-full ring-2"
        />
      )}
    </button>
  );
}
