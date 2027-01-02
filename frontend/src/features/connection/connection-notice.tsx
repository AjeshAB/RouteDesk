"use client";

import { RotateCw } from "lucide-react";
import { useQueryClient } from "@tanstack/react-query";

import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";

import { useConnection, type Connection } from "./use-connection";

/** What the note says for each state of the connection. */
const MESSAGES: Record<Exclude<Connection, "connected">, string> = {
  offline:
    "You are offline. RouteDesk will carry on when the connection is back.",
  unreachable:
    "RouteDesk cannot be reached right now. Please check your connection.",
  retrying: "Reconnecting to RouteDesk…",
};

/**
 * A note at the bottom of the window while RouteDesk cannot reach its server,
 * so that people know why nothing loads and that it will recover. It slides in
 * when the connection is lost and goes away by itself once it is back.
 */
export function ConnectionNotice() {
  const queryClient = useQueryClient();
  const connection = useConnection();
  if (connection === "connected") return null;

  const tryAgain = () =>
    void queryClient.refetchQueries({
      predicate: (query) => query.state.status === "error",
    });

  return (
    <div
      role="status"
      className="slide-up rounded-panel border-line bg-panel fixed inset-x-3 bottom-3 z-50 mx-auto flex max-w-md items-center gap-3 border px-4 py-3 shadow-lg"
    >
      {connection === "retrying" ? (
        <Spinner className="text-warn" />
      ) : (
        <span
          aria-hidden
          className="pulse-dot bg-warn-mark size-2.5 shrink-0 rounded-full"
        />
      )}
      <p className="flex-1 font-medium">{MESSAGES[connection]}</p>
      {connection === "unreachable" && (
        <Button
          icon={RotateCw}
          look="quiet"
          onClick={tryAgain}
          className="shrink-0"
        >
          Try again
        </Button>
      )}
    </div>
  );
}
