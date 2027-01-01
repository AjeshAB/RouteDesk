"use client";

import { ArrowDown, ArrowUp } from "lucide-react";

import { Button } from "@/components/ui/button";

interface MoveButtonsProps {
  /** What is moved. */
  name: string;
  /** Every id in the present order. */
  ids: string[];
  id: string;
  isBusy: boolean;
  onMove: (ids: string[]) => void;
}

/** Puts an entry of a list one place up or down. */
export function MoveButtons({
  name,
  ids,
  id,
  isBusy,
  onMove,
}: MoveButtonsProps) {
  const index = ids.indexOf(id);
  const button = (by: -1 | 1, label: string, Icon: typeof ArrowUp) => (
    <Button
      look="quiet"
      className="px-3"
      aria-label={`Move ${name} ${label}`}
      disabled={isBusy || index + by < 0 || index + by >= ids.length}
      onClick={() => {
        const next = ids.filter((item) => item !== id);
        next.splice(index + by, 0, id);
        onMove(next);
      }}
    >
      <Icon size={18} aria-hidden />
    </Button>
  );
  return (
    <>
      {button(-1, "up", ArrowUp)}
      {button(1, "down", ArrowDown)}
    </>
  );
}
