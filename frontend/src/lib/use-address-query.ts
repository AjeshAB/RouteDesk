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
  window.history.replaceState(null, "", addressWith(query));
  listeners.forEach((listener) => listener());
}

/**
 * Changes that part as a new step in the history, without asking the server
 * for the page again. "Back" then undoes it, as for something that opens over
 * the page.
 */
export function pushAddressQuery(query: URLSearchParams) {
  window.history.pushState(null, "", addressWith(query));
  listeners.forEach((listener) => listener());
}

/** The current page with another query. An empty one leaves no "?" behind. */
function addressWith(query: URLSearchParams) {
  const text = query.toString();
  return text ? `?${text}` : window.location.pathname;
}
