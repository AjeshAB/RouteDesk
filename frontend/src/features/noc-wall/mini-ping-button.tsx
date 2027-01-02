"use client";

import { Radar } from "lucide-react";
import { useState } from "react";

import { useCan } from "@/features/auth/current-user-provider";
import { PingDialog } from "@/features/monitoring/ping-dialog";

/** Looks of the small icon buttons on a row of the small wall. */
export const ROW_BUTTON_LOOK =
  "text-ink-muted hover:bg-panel hover:text-ink aria-pressed:text-brand grid size-8 shrink-0 place-items-center rounded-lg transition-colors duration-150";

/**
 * Pings a link right now, from a row of the small wall, where a button with a
 * word would not fit. Only for people who may, and links with an address.
 */
export function MiniPingButton({
  linkId,
  name,
}: {
  linkId: string;
  name: string;
}) {
  const [isOpen, setIsOpen] = useState(false);
  if (!useCan("monitoring.ping")) return null;
  return (
    <>
      <button
        type="button"
        aria-label={`Ping ${name}`}
        title="Ping now"
        onClick={() => setIsOpen(true)}
        className={ROW_BUTTON_LOOK}
      >
        <Radar size={16} aria-hidden />
      </button>
      {isOpen && (
        <PingDialog
          linkId={linkId}
          name={name}
          onClose={() => setIsOpen(false)}
        />
      )}
    </>
  );
}
