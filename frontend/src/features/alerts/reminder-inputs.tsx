"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { TextField } from "@/components/ui/text-field";
import type { AlertEscalation, AlertEventInfo } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

import { RecipientInputs } from "./recipient-inputs";

interface ReminderInputsProps {
  event: AlertEventInfo;
  repeatMinutes: number | null;
  escalation: AlertEscalation | null;
  errors?: Record<string, string>;
  onRepeatChange: (minutes: number | null) => void;
  onEscalationChange: (escalation: AlertEscalation | null) => void;
}

/** What happens while nobody takes care of an alert. */
export function ReminderInputs({
  event,
  repeatMinutes,
  escalation,
  errors = {},
  onRepeatChange,
  onEscalationChange,
}: ReminderInputsProps) {
  return (
    <>
      <TextField
        label="Remind every (minutes)"
        hint="Until it is over or somebody takes care of it. Leave empty for no reminders."
        type="number"
        min={5}
        error={errors.repeat_minutes}
        value={repeatMinutes}
        onChange={(text) => onRepeatChange(toNumber(text))}
      />
      <Checkbox
        label="Tell somebody else if nobody takes care of it"
        isChecked={escalation !== null}
        onChange={(isOn) =>
          onEscalationChange(
            isOn ? { after_minutes: 60, recipients: {} } : null,
          )
        }
      />
      {escalation && (
        <div className="border-line flex flex-col gap-4 border-l-2 pl-4">
          <TextField
            label="After (minutes)"
            type="number"
            min={5}
            required
            error={errors.escalation_after}
            value={escalation.after_minutes}
            onChange={(text) =>
              onEscalationChange({
                ...escalation,
                after_minutes: toNumber(text) ?? 0,
              })
            }
          />
          <RecipientInputs
            value={escalation.recipients}
            event={event}
            isEscalation
            emailsError={errors.escalation_emails}
            onChange={(recipients) =>
              onEscalationChange({ ...escalation, recipients })
            }
          />
          {errors.escalation_recipients && (
            <p className="text-bad text-sm">{errors.escalation_recipients}</p>
          )}
        </div>
      )}
    </>
  );
}
