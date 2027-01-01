"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { AlertOwner, EffectiveAlertRule } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { ConditionInputs } from "./condition-inputs";
import { FormSection } from "@/components/ui/form-section";
import { RecipientInputs } from "./recipient-inputs";
import { ReminderInputs } from "./reminder-inputs";
import { useSetAlertRule } from "./use-set-alert-rule";
import { WindowInputs } from "./window-inputs";

interface AlertRuleDialogProps {
  /** The record that gets the rule. */
  owner: AlertOwner;
  /** The rule that counts now, which the form starts from. */
  current: EffectiveAlertRule;
  onClose: () => void;
}

/** Everything that can be set about one event. */
export function AlertRuleDialog({
  owner,
  current: { event, rule },
  onClose,
}: AlertRuleDialogProps) {
  const save = useSetAlertRule(owner, event.event);
  const [values, setValue] = useFormState({
    ...rule,
    // The standard wording is shown, so that it can be changed in place.
    subject: rule.subject ?? event.default_subject,
    message: rule.message ?? event.default_message,
  });
  const error = save.error ? ApiError.from(save.error) : null;

  function submit() {
    const own = (text: string, standard: string) =>
      text.trim() === standard ? null : text;
    save.mutate(
      {
        ...values,
        subject: own(values.subject, event.default_subject),
        message: own(values.message, event.default_message),
      },
      { onSuccess: onClose },
    );
  }

  return (
    <FormDialog
      title={event.label}
      submitLabel="Save alert"
      isBusy={save.isPending}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <p className="text-ink-muted">{event.description}</p>
      <Checkbox
        label="Tell people about this"
        isChecked={values.is_on}
        onChange={(isOn) => setValue("is_on", isOn)}
      />
      {values.is_on && (
        <>
          {event.conditions.length > 0 && (
            <FormSection title="When">
              <ConditionInputs
                conditions={event.conditions}
                value={values.conditions ?? {}}
                errors={error?.fields}
                onChange={(conditions) => setValue("conditions", conditions)}
              />
            </FormSection>
          )}
          <FormSection title="How" error={error?.fields.on_screen}>
            <div>
              <Checkbox
                label="In RouteDesk"
                description="Staff see it under Alerts."
                isChecked={values.on_screen}
                onChange={(isOn) => setValue("on_screen", isOn)}
              />
              <Checkbox
                label="By email"
                description="Needed for customers and other addresses."
                isChecked={values.by_email}
                onChange={(isOn) => setValue("by_email", isOn)}
              />
            </div>
          </FormSection>
          <FormSection title="Who" error={error?.fields.recipients}>
            <RecipientInputs
              value={values.recipients ?? {}}
              event={event}
              emailsError={error?.fields.emails}
              onChange={(recipients) => setValue("recipients", recipients)}
            />
          </FormSection>
          <FormSection title="Hours">
            <WindowInputs
              value={values.window ?? null}
              errors={error?.fields}
              onChange={(window) => setValue("window", window)}
            />
          </FormSection>
          {event.is_lasting && (
            <FormSection title="Reminders">
              <ReminderInputs
                event={event}
                repeatMinutes={values.repeat_minutes ?? null}
                escalation={values.escalation ?? null}
                errors={error?.fields}
                onRepeatChange={(minutes) =>
                  setValue("repeat_minutes", minutes)
                }
                onEscalationChange={(escalation) =>
                  setValue("escalation", escalation)
                }
              />
            </FormSection>
          )}
          <FormSection title="Wording">
            <TextField
              label="Title"
              error={error?.fields.subject}
              value={values.subject}
              onChange={(text) => setValue("subject", text)}
            />
            <TextAreaField
              label="Text"
              hint="You can use {project}, {location}, {link}, {isp}, {ticket}, {person}, {what}, {date}, {when} and {amount}. Empty the text to return to the standard one."
              error={error?.fields.message}
              value={values.message}
              onChange={(text) => setValue("message", text)}
            />
          </FormSection>
        </>
      )}
    </FormDialog>
  );
}
