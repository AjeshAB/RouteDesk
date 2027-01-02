"use client";

import { X } from "lucide-react";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { useCan } from "@/features/auth/current-user-provider";
import type { Ticket, TicketsChanged } from "@/lib/api/generated";

import { BULK_ACTIONS, type BulkAction } from "./bulk-actions";
import { BulkDialog } from "./bulk-dialog";

/** What can be done with the ticked tickets. */
export function BulkBar({
  tickets,
  onDone,
}: {
  tickets: Ticket[];
  onDone: () => void;
}) {
  const canEdit = useCan("tickets.edit");
  const canAssign = useCan("tickets.assign");
  const [action, setAction] = useState<BulkAction | null>(null);
  const [result, setResult] = useState<TicketsChanged | null>(null);
  const actions = BULK_ACTIONS.filter(({ key }) =>
    key === "assignees" ? canAssign : canEdit,
  );
  return (
    <div className="rounded-control bg-brand-soft flex flex-col gap-3 p-3">
      <div className="flex flex-wrap items-center gap-2">
        <span className="px-1 font-semibold">{tickets.length} selected</span>
        {actions.map((item) => (
          <Button
            key={item.key}
            icon={item.icon}
            onClick={() => setAction(item)}
          >
            {item.label}
          </Button>
        ))}
        <Button icon={X} look="quiet" onClick={onDone}>
          Clear selection
        </Button>
      </div>
      {result && (
        <Alert tone="bad">
          {result.changed_count} changed. {result.problems.length} did not:
          <ul className="mt-1 list-disc pl-5">
            {result.problems.map((problem) => (
              <li key={problem.ticket_id}>
                {problem.code && `${problem.code}: `}
                {problem.message}
              </li>
            ))}
          </ul>
        </Alert>
      )}
      {action && (
        <BulkDialog
          action={action}
          tickets={tickets}
          onClose={() => setAction(null)}
          onChanged={(changed) => {
            setAction(null);
            // With a problem, the selection stays so that it can be solved.
            if (changed.problems.length > 0) setResult(changed);
            else onDone();
          }}
        />
      )}
    </div>
  );
}
