"use client";

import { usePathname } from "next/navigation";
import { useEffect, useRef } from "react";

/**
 * Lets a new page rise softly into place when someone moves to it.
 *
 * Plays the animation on the box that holds the page, rather than drawing the
 * page again, so nothing on it loses what was typed or chosen. Not on the first
 * page, which the browser has just drawn, and not for people who asked their
 * device for less motion.
 */
export function usePageEnter<T extends HTMLElement>() {
  const box = useRef<T>(null);
  const pathname = usePathname();
  const shown = useRef<string | null>(null);

  useEffect(() => {
    const previous = shown.current;
    shown.current = pathname;
    if (previous === null || previous === pathname || !box.current) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    box.current.animate(
      [
        { opacity: 0, transform: "translateY(6px)" },
        { opacity: 1, transform: "none" },
      ],
      { duration: 220, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" },
    );
  }, [pathname]);

  return box;
}
