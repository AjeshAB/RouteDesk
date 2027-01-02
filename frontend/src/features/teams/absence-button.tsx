"use client";

import { CalendarCheck, CalendarOff } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import type { StaffAbsence } from "@/lib/api/generated";

import { AbsenceDialog } from "./absence-dialog";
import { useSetStaffAbsence } from "./use-set-staff-absence";

interface AbsenceButtonProps {
  /** Leave out the name for yourself. */
  person: { id: string; name?: string };
  absence: StaffAbsence;
}

/** Says that somebody is away, or with one click that they are back. */
export function AbsenceButton({ person, absence }: AbsenceButtonProps) {
  const change = useSetStaffAbsence(person.id);
  const [isAsking, setIsAsking] = useState(false);
  const about = person.name && <span className="sr-only">: {person.name}</span>;
  return (
    <>
      {absence.is_away ? (
        <Button
          icon={CalendarCheck}
          isBusy={change.isPending}
          onClick={() => change.mutate({ is_away: false })}
        >
          {person.name ? "Back" : "I am back"}
          {about}
        </Button>
      ) : (
        <Button
          look={person.name ? "quiet" : "secondary"}
          icon={CalendarOff}
          onClick={() => setIsAsking(true)}
        >
          {person.name ? "Away" : "I am away"}
          {about}
        </Button>
      )}
      {isAsking && (
        <AbsenceDialog person={person} onClose={() => setIsAsking(false)} />
      )}
    </>
  );
}
