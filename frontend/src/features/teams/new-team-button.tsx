"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";

import { TeamDialog } from "./team-dialog";

/** Opens the form for a new team. */
export function NewTeamButton() {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <>
      <Button look="primary" onClick={() => setIsOpen(true)}>
        New team
      </Button>
      {isOpen && <TeamDialog onClose={() => setIsOpen(false)} />}
    </>
  );
}
