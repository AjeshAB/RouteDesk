"use client";

import { Plus, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Select } from "@/components/ui/select";
import type { RuleAction } from "@/lib/api/generated";

import { ActionInput } from "./action-input";
import { ACTION_KINDS, startAction } from "./action-kinds";

interface ActionsFieldProps {
  value: RuleAction[];
  error?: string;
  onChange: (actions: RuleAction[]) => void;
}

/** What a rule does, one thing after the other. */
export function ActionsField({ value, error, onChange }: ActionsFieldProps) {
  const replace = (at: number, action: RuleAction) =>
    onChange(value.map((item, index) => (index === at ? action : item)));
  return (
    <div className="rounded-control bg-well flex flex-col gap-3 p-4">
      <ol className="flex flex-col gap-3">
        {value.map((action, index) => (
          <li
            // The same action can be there twice, and its kind decides its inputs.
            key={`${index}-${action.kind}`}
            className="grid items-start gap-2 sm:grid-cols-[1fr_2fr_auto]"
          >
            <Select
              aria-label={`Action ${index + 1}`}
              value={action.kind}
              onChange={(event) =>
                replace(
                  index,
                  startAction(event.target.value as RuleAction["kind"]),
                )
              }
            >
              {Object.entries(ACTION_KINDS).map(([kind, label]) => (
                <option key={kind} value={kind}>
                  {label}
                </option>
              ))}
            </Select>
            <div className="min-w-0">
              <ActionInput
                value={action}
                onChange={(next) => replace(index, next)}
              />
            </div>
            <Button
              look="quiet"
              aria-label={`Remove action ${index + 1}`}
              className="justify-self-start px-3"
              onClick={() => onChange(value.filter((_, at) => at !== index))}
            >
              <X size={18} aria-hidden />
            </Button>
          </li>
        ))}
      </ol>
      {error && <p className="text-bad text-sm">{error}</p>}
      <div>
        <Button onClick={() => onChange([...value, startAction("priority")])}>
          <Plus size={18} aria-hidden />
          Add action
        </Button>
      </div>
    </div>
  );
}
