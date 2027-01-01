"use client";

import {
  onlineManager,
  useIsFetching,
  useQueryClient,
} from "@tanstack/react-query";
import { useEffect, useState, useSyncExternalStore } from "react";

import { ApiError } from "@/lib/api/api-error";

/** How RouteDesk's link to its server is doing. */
export type Connection = "connected" | "offline" | "unreachable" | "retrying";

/**
 * Follows the connection from what requests report, so it needs no requests of
 * its own.
 *
 * "offline" means the device has no network. "unreachable" means the last
 * request could not reach RouteDesk, until one gets through again, and
 * "retrying" that requests are being sent again meanwhile.
 */
export function useConnection(): Connection {
  const queryClient = useQueryClient();
  const isOnline = useSyncExternalStore(
    followOnline,
    () => onlineManager.isOnline(),
    // The server always draws the page as connected.
    () => true,
  );
  const [isUnreachable, setIsUnreachable] = useState(false);
  const isFetching = useIsFetching() > 0;

  useEffect(() => {
    // A first failure counts, not only the last one after retries, so that the
    // note shows while requests are still being tried again.
    const follow = (action: { type: string; error?: unknown }) => {
      if (action.type === "success") setIsUnreachable(false);
      if (
        (action.type === "failed" || action.type === "error") &&
        ApiError.from(action.error).code === "unreachable"
      ) {
        setIsUnreachable(true);
      }
    };
    const stopQueries = queryClient.getQueryCache().subscribe((event) => {
      if (event.type === "updated") follow(event.action);
    });
    const stopMutations = queryClient.getMutationCache().subscribe((event) => {
      if (event.type === "updated") follow(event.action);
    });
    return () => {
      stopQueries();
      stopMutations();
    };
  }, [queryClient]);

  if (!isOnline) return "offline";
  if (!isUnreachable) return "connected";
  return isFetching ? "retrying" : "unreachable";
}

/** Tells React when the device goes on or off the network. */
function followOnline(onChange: () => void) {
  return onlineManager.subscribe(onChange);
}
