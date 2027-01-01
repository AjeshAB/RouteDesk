"use client";

import { Badge } from "@/components/ui/badge";
import { useCurrentUser } from "@/features/auth/current-user-provider";

import { AbsenceButton } from "./absence-button";
import { describeAbsence } from "./describe-absence";
import { useStaffAbsence } from "./use-staff-absence";

/** Tells you that you are away, and lets you change it. */
export function MyAbsence() {
  const me = useCurrentUser().id;
  const absence = useStaffAbsence(me).data;
  if (!absence) return null;
  return (
    <span className="flex items-center gap-2">
      {absence.is_away && <Badge tone="warn">{describeAbsence(absence)}</Badge>}
      <AbsenceButton person={{ id: me }} absence={absence} />
    </span>
  );
}
