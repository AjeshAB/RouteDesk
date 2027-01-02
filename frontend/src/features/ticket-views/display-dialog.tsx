"use client";

import { Check } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { OrderedChoice } from "@/components/ui/ordered-choice";
import type { TicketField } from "@/lib/api/generated";

import { boardColumns } from "./board-columns";
import { useFieldChoices } from "./use-field-choices";
import type { ViewSettings } from "./view-settings";

interface DisplayDialogProps {
  settings: ViewSettings;
  fields: TicketField[];
  /** The field that gives the board its columns. */
  boardBy: TicketField;
  onChange: (part: Partial<ViewSettings>) => void;
  onClose: () => void;
}

/** Chooses what rows or cards show, and which columns the board has. */
export function DisplayDialog({
  settings,
  fields,
  boardBy,
  onChange,
  onClose,
}: DisplayDialogProps) {
  const choices = useFieldChoices()(boardBy);
  const offered = fields
    // Every row and card starts with these two.
    .filter(({ key }) => key !== "code" && key !== "subject")
    .map(({ key, label }) => ({ value: key, label }));
  const columns = boardColumns(boardBy, choices, [], settings.column_order);
  const isBoard = settings.layout === "board";
  return (
    <Dialog title={isBoard ? "Cards and columns" : "Columns"} onClose={onClose}>
      <div className="flex flex-col gap-4">
        {isBoard ? (
          <>
            <OrderedChoice
              legend="Columns of the board"
              options={columns}
              value={columns
                .map((column) => column.value)
                .filter((value) => !settings.hidden_columns.includes(value))}
              onChange={(shown) => {
                const hidden = columns
                  .map((column) => column.value)
                  .filter((value) => !shown.includes(value));
                onChange({ column_order: shown, hidden_columns: hidden });
              }}
            />
            <OrderedChoice
              legend="Shown on each card"
              options={offered}
              value={settings.card_fields}
              onChange={(keys) => onChange({ card_fields: keys })}
            />
          </>
        ) : (
          <OrderedChoice
            legend="Shown after the subject"
            options={offered}
            value={settings.columns}
            onChange={(keys) => onChange({ columns: keys })}
          />
        )}
        <div className="flex justify-end">
          <Button icon={Check} look="primary" onClick={onClose}>
            Done
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
