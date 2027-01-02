import { Ban, Check, type LucideIcon, PowerOff, Undo2, X } from "lucide-react";

import type { StageMove } from "@/lib/api/generated";

/**
 * The icon of a button that moves a link to another stage. Steps forward get
 * a tick. Steps that need a reason say what kind of step they are, so that a
 * step back does not look like an ending.
 */
export function moveIcon(move: StageMove): LucideIcon {
  switch (move.to) {
    case "blocked":
      return Ban;
    case "terminated":
      return PowerOff;
    case "not_feasible":
      return X;
    default:
      return move.needs_note ? Undo2 : Check;
  }
}
