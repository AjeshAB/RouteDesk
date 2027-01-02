"use client";

import { useSyncExternalStore } from "react";

/** Where this device keeps the links pinned to the small wall. */
const KEY = "routedesk:pinned-links";

/** Sent within this tab when the pins change, as "storage" is only sent to others. */
const CHANGED = "routedesk:pinned-links-changed";

/** More pins than this would push the problems out of the small wall. */
export const MOST_PINS = 8;

/** A pinned link. The code is kept to find it again among the live links. */
export interface PinnedLink {
  id: string;
  code: string;
}

const NONE: PinnedLink[] = [];
let cached: { saved: string | null; pins: PinnedLink[] } = {
  saved: null,
  pins: NONE,
};

/** Reads the pins, and gives the same list back while nothing changed. */
function read(): PinnedLink[] {
  let saved: string | null = null;
  try {
    saved = window.localStorage.getItem(KEY);
  } catch {
    // Storage can be switched off. Then nothing stays pinned.
  }
  if (saved === cached.saved) return cached.pins;
  let pins = NONE;
  try {
    pins = saved ? (JSON.parse(saved) as PinnedLink[]) : NONE;
  } catch {
    // Something unreadable counts as no pins.
  }
  cached = { saved, pins };
  return pins;
}

function subscribe(onChange: () => void) {
  window.addEventListener("storage", onChange);
  window.addEventListener(CHANGED, onChange);
  return () => {
    window.removeEventListener("storage", onChange);
    window.removeEventListener(CHANGED, onChange);
  };
}

function save(pins: PinnedLink[]) {
  try {
    window.localStorage.setItem(KEY, JSON.stringify(pins));
  } catch {
    // Without storage, pins are not kept.
  }
  window.dispatchEvent(new Event(CHANGED));
}

/**
 * The links someone pinned to the top of the small wall, on this device, so
 * that they can watch them whether they work or not. Every tab follows along.
 */
export function usePinnedLinks() {
  const pins = useSyncExternalStore(subscribe, read, () => NONE);
  return {
    pins,
    isFull: pins.length >= MOST_PINS,
    isPinned: (id: string) => pins.some((pin) => pin.id === id),
    toggle: (pin: PinnedLink) =>
      save(
        pins.some((saved) => saved.id === pin.id)
          ? pins.filter((saved) => saved.id !== pin.id)
          : [...pins, pin].slice(-MOST_PINS),
      ),
  };
}
