"use client";

import { Pencil, Undo2 } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";
import type { AlertOwner, EffectiveAlertRule } from "@/lib/api/generated";

import { AlertRuleDialog } from "./alert-rule-dialog";
import { OWNER_NAMES } from "./owner-names";
import { useResetAlertRule } from "./use-reset-alert-rule";

interface AlertRuleRowProps {
  /** The record whose rules are shown. */
  owner: AlertOwner;
  current: EffectiveAlertRule;
}

/** One event with its rule, and where the rule comes from. */
export function AlertRuleRow({ owner, current }: AlertRuleRowProps) {
  const { event, rule, source } = current;
  const canEdit = useCan("alerts.edit");
  const reset = useResetAlertRule(owner, event.event);
  const [isEditing, setIsEditing] = useState(false);
  const isCompany = owner.kind === "company";
  const isOwn = source.kind === owner.kind;
  return (
    <li className="border-line flex flex-wrap items-center gap-2 border-t py-2">
      <div className="min-w-48 flex-1">
        <p className="font-medium">{event.label}</p>
        <p className="text-ink-muted text-sm">
          {event.description}
          {event.waits_for && ` Starts with ${event.waits_for}.`}
        </p>
        <ErrorAlert error={reset.error} />
      </div>
      {!isCompany && (
        <Badge tone={isOwn ? "info" : "neutral"}>
          {isOwn ? "Own rule" : `From ${OWNER_NAMES[source.kind]}`}
        </Badge>
      )}
      <Badge tone={rule.is_on ? "good" : "neutral"}>
        {rule.is_on ? "On" : "Off"}
      </Badge>
      {canEdit && !isCompany && isOwn && (
        <Button
          icon={Undo2}
          look="quiet"
          isBusy={reset.isPending}
          aria-label={`Remove the own rule for ${event.label}`}
          onClick={() => reset.mutate()}
        >
          Undo own rule
        </Button>
      )}
      {canEdit && (
        <Button
          icon={Pencil}
          look="quiet"
          aria-label={`Edit ${event.label}`}
          onClick={() => setIsEditing(true)}
        >
          Edit
        </Button>
      )}
      {isEditing && (
        <AlertRuleDialog
          owner={owner}
          current={current}
          onClose={() => setIsEditing(false)}
        />
      )}
    </li>
  );
}
