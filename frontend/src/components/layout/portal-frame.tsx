"use client";

import { usePathname } from "next/navigation";
import { Suspense, useState, type ReactNode } from "react";

import { LinkDownToasts } from "@/features/alerts/link-down-toasts";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { MiniWall } from "@/features/noc-wall/mini-wall";
import { MINI_WALL_COOKIE, SHOWN } from "@/features/noc-wall/mini-wall-state";
import { savePreference } from "@/lib/save-preference";

import { AreaBar } from "./area-bar";
import { findPlace } from "./find-place";
import { navigationFor } from "./navigation";
import { NavigationProgress } from "./navigation-progress";
import { PhoneMenu } from "./phone-menu";
import { SubMenu } from "./sub-menu";
import { HIDDEN, SUB_MENU_COOKIE } from "./sub-menu-state";
import { TopBar } from "./top-bar";
import { usePageEnter } from "./use-page-enter";

/**
 * Menu, top bar and page. On wide screens the menu is two bars: the areas as
 * icons, and next to them the pages of the open area. On narrow ones both are
 * behind one button. A line at the top shows while the next page is on its
 * way, and the page rises into place when it arrives.
 *
 * Staff who may see the NOC wall also get a toast on any page when links go
 * down, and can keep a small wall of links open on the right.
 */
export function PortalFrame({
  startsHidden,
  startsWithMiniWall,
  children,
}: {
  startsHidden: boolean;
  startsWithMiniWall: boolean;
  children: ReactNode;
}) {
  const user = useCurrentUser();
  const areas = navigationFor(user);
  const canWatch = useCan("noc_wall.view") && user.portal === "operations";
  const [hasMiniWall, setHasMiniWall] = useState(startsWithMiniWall);
  const showsMiniWall = canWatch && hasMiniWall;
  const place = findPlace(areas, usePathname());
  const [isHidden, setIsHidden] = useState(startsHidden);
  const page = usePageEnter<HTMLElement>();
  // A bar with a single page in it would only take space.
  const hasSubMenu = place !== undefined && place.area.items.length > 1;

  const toggle = () => {
    savePreference(SUB_MENU_COOKIE, isHidden ? "shown" : HIDDEN);
    setIsHidden(!isHidden);
  };

  const toggleMiniWall = () => {
    savePreference(MINI_WALL_COOKIE, hasMiniWall ? "hidden" : SHOWN);
    setHasMiniWall(!hasMiniWall);
  };

  return (
    <div className="flex min-h-screen flex-col gap-3 p-3 lg:flex-row lg:items-start">
      {/* It reads the address, which Next.js wants behind a boundary. */}
      <Suspense>
        <NavigationProgress />
      </Suspense>
      <PhoneMenu areas={areas} place={place} />
      <AreaBar areas={areas} current={place?.area} />
      {hasSubMenu && !isHidden && <SubMenu place={place} />}
      <div className="flex min-w-0 flex-1 flex-col gap-3">
        <TopBar
          place={place}
          subMenu={hasSubMenu ? { isHidden, onToggle: toggle } : undefined}
          miniWall={
            canWatch
              ? { isShown: hasMiniWall, onToggle: toggleMiniWall }
              : undefined
          }
        />
        <main ref={page} className="flex flex-col gap-3 pb-6">
          {children}
        </main>
      </div>
      {showsMiniWall && <MiniWall onClose={toggleMiniWall} />}
      {canWatch && <LinkDownToasts besideMiniWall={showsMiniWall} />}
    </div>
  );
}
