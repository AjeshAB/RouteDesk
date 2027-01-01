"use client";

import { usePathname } from "next/navigation";
import { Suspense, useState, type ReactNode } from "react";

import { useCurrentUser } from "@/features/auth/current-user-provider";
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
 */
export function PortalFrame({
  startsHidden,
  children,
}: {
  startsHidden: boolean;
  children: ReactNode;
}) {
  const areas = navigationFor(useCurrentUser());
  const place = findPlace(areas, usePathname());
  const [isHidden, setIsHidden] = useState(startsHidden);
  const page = usePageEnter<HTMLElement>();
  // A bar with a single page in it would only take space.
  const hasSubMenu = place !== undefined && place.area.items.length > 1;

  const toggle = () => {
    savePreference(SUB_MENU_COOKIE, isHidden ? "shown" : HIDDEN);
    setIsHidden(!isHidden);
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
        />
        <main ref={page} className="flex flex-col gap-3 pb-6">
          {children}
        </main>
      </div>
    </div>
  );
}
