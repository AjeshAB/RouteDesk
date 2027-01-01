"use client";

import { useSearchParams } from "next/navigation";
import { useSyncExternalStore } from "react";

const listeners = new Set<() => void>();

/** Calls back when the address changes by `replaceAddressQuery` or "back". */
function subscribe(listener: () => void) {
  listeners.add(listener);
  window.addEventListener("popstate", listener);
  return () => {
    listeners.delete(listener);
    window.removeEventListener("popstate", listener);
  };
}

/**
 * The part of the address after "?", for state that inputs are bound to.
 *
 * Next.js reports changes of it a moment later. An input would jump back to its
 * old value in between, and lose letters of somebody who types fast. So this
 * reads the address itself, and only uses Next.js to notice its links.
 */
export function useAddressQuery(): URLSearchParams {
  const fromNext = useSearchParams().toString();
  const text = useSyncExternalStore(
    subscribe,
    () => window.location.search,
    () => fromNext,
  );
  return new URLSearchParams(text);
}

/** Replaces that part without asking the server for the page again. */
export function replaceAddressQuery(query: URLSearchParams) {
  window.history.replaceState(null, "", `?${query}`);
  listeners.forEach((listener) => listener());
}
