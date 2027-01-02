"use client";

import { usePathname, useSearchParams } from "next/navigation";
import { useEffect, useRef, useState } from "react";

/** After this long the line gives up, in case the click opened nothing. */
const GIVE_UP_AFTER_MS = 15_000;

/**
 * A thin line at the top of the window while the next page is on its way, so
 * that a click on a link never seems to do nothing.
 *
 * It starts on a click on one of our links and ends as soon as the address
 * changes. Downloads, new tabs and links to the same page leave it alone.
 */
export function NavigationProgress() {
  const address = `${usePathname()}?${useSearchParams()}`;
  const [isActive, setIsActive] = useState(false);
  const [lastAddress, setLastAddress] = useState(address);
  const giveUp = useRef<ReturnType<typeof setTimeout>>(undefined);

  // The new page has arrived. Set during drawing, so the line never lingers.
  if (lastAddress !== address) {
    setLastAddress(address);
    setIsActive(false);
  }

  useEffect(() => {
    function onClick(event: MouseEvent) {
      if (!isPageChange(event)) return;
      setIsActive(true);
      clearTimeout(giveUp.current);
      giveUp.current = setTimeout(() => setIsActive(false), GIVE_UP_AFTER_MS);
    }
    document.addEventListener("click", onClick);
    return () => {
      document.removeEventListener("click", onClick);
      clearTimeout(giveUp.current);
    };
  }, []);

  return (
    <div
      aria-hidden
      className="navigation-progress"
      data-active={isActive || undefined}
    />
  );
}

/** Whether a click follows a link to another page of ours in this tab. */
function isPageChange(event: MouseEvent): boolean {
  // The link handled the click itself, such as a ticket opening over a list.
  if (event.defaultPrevented || event.button !== 0) return false;
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
    return false;
  }
  const link =
    event.target instanceof Element ? event.target.closest("a[href]") : null;
  if (!(link instanceof HTMLAnchorElement)) return false;
  if (link.hasAttribute("download")) return false;
  if (link.target && link.target !== "_self") return false;
  const url = new URL(link.href);
  const here = window.location;
  if (url.origin !== here.origin || url.pathname.startsWith("/api/")) {
    return false;
  }
  return url.pathname !== here.pathname || url.search !== here.search;
}
