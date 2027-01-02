"use client";

import { Trash2 } from "lucide-react";
import { useState } from "react";

import { Button } from "./button";
import { DeleteDialog, type Deletion } from "./delete-dialog";

/** A button that removes a record after asking. */
export function DeleteButton(deletion: Deletion) {
  const [isAsking, setIsAsking] = useState(false);
  return (
    <>
      <Button
        icon={Trash2}
        aria-label={`Delete ${deletion.noun} ${deletion.name}`}
        onClick={() => {
          deletion.removal.reset();
          setIsAsking(true);
        }}
      >
        Delete
      </Button>
      {isAsking && (
        <DeleteDialog {...deletion} onClose={() => setIsAsking(false)} />
      )}
    </>
  );
}
