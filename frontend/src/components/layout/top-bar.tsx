"use client";

import { PanelLeftClose, PanelLeftOpen } from "lucide-react";

import { AlertBell } from "@/features/alerts/alert-bell";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { MiniWallButton } from "@/features/noc-wall/mini-wall-button";
import { SearchButton } from "@/features/search/search-button";

import { AccountMenu } from "./account-menu";
import { Breadcrumb } from "./breadcrumb";
import type { Place } from "./find-place";

interface TopBarProps {
  place: Place | undefined;
  /** The second bar of the menu. Left out where there is none. */
  subMenu?: { isHidden: boolean; onToggle: () => void };
  /** The small wall of links. Left out for people who may not see it. */
  miniWall?: { isShown: boolean; onToggle: () => void };
}

/**
 * Where you are, the search, new alerts, the small wall of links and your
 * account.
 */
export function TopBar({ place, subMenu, miniWall }: TopBarProps) {
  const user = useCurrentUser();
  const Icon = subMenu?.isHidden ? PanelLeftOpen : PanelLeftClose;
  const toggleLabel = subMenu?.isHidden ? "Show the menu" : "Hide the menu";
  return (
    <header className="rounded-panel border-line bg-panel flex items-center gap-2 border px-3 py-1.5">
      {subMenu && (
        <button
          type="button"
          aria-label={toggleLabel}
          title={toggleLabel}
          onClick={subMenu.onToggle}
          className="text-ink-muted hover:bg-well hover:text-ink hidden size-9 shrink-0 place-items-center rounded-[10px] lg:grid"
        >
          <Icon size={18} aria-hidden />
        </button>
      )}
      {place && (
        <Breadcrumb place={place} hasMenu={subMenu?.isHidden ?? false} />
      )}
      <span className="flex min-w-0 flex-1 items-center justify-end gap-1.5">
        <SearchButton />
        {user.portal === "operations" && <AlertBell />}
        {miniWall && <MiniWallButton {...miniWall} />}
        <AccountMenu />
      </span>
    </header>
  );
}
