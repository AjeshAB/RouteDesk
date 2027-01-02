"use client";

import { Radar } from "lucide-react";
import { type ComponentProps, useState } from "react";

import { Button } from "@/components/ui/button";
import { useCan } from "@/features/auth/current-user-provider";

import { PingDialog } from "./ping-dialog";

interface PingButtonProps {
  linkId: string;
  /** Names the link in the window. */
  name: string;
  /** Uses a short text, for tables. */
  isCompact?: boolean;
  /** `small` fits a dense row, such as the footer of a NOC wall tile. */
  size?: ComponentProps<typeof Button>["size"];
}

/** Pings a link right now, for people who may. */
export function PingButton({ linkId, name, isCompact, size }: PingButtonProps) {
  const [isOpen, setIsOpen] = useState(false);
  if (!useCan("monitoring.ping")) return null;
  return (
    <>
      <Button size={size} icon={Radar} onClick={() => setIsOpen(true)}>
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
