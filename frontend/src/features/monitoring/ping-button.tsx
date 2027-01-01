"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { useCan } from "@/features/auth/current-user-provider";

import { PingDialog } from "./ping-dialog";

interface PingButtonProps {
  linkId: string;
  /** Names the link in the window. */
  name: string;
  /** Uses a short text, for tables. */
  isCompact?: boolean;
}

/** Pings a link right now, for people who may. */
export function PingButton({ linkId, name, isCompact }: PingButtonProps) {
  const [isOpen, setIsOpen] = useState(false);
  if (!useCan("monitoring.ping")) return null;
  return (
    <>
      <Button onClick={() => setIsOpen(true)}>
        {isCompact ? "Ping" : "Ping now"}
      </Button>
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
