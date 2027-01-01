"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { ListField } from "@/components/ui/list-field";
import { OptionCheckboxes } from "@/components/ui/option-checkboxes";
import { useRecipientOptions } from "@/features/alerts/use-recipient-options";
import type { ReportRecipients } from "@/lib/api/generated";

interface ReportRecipientsInputsProps {
  value: ReportRecipients;
  emailsError?: string;
  onChange: (value: ReportRecipients) => void;
}

/** Who gets a report: staff by role or name, and other addresses. */
export function ReportRecipientsInputs({
  value,
  emailsError,
  onChange,
}: ReportRecipientsInputsProps) {
  const options = useRecipientOptions();
  return (
    <>
      <ErrorAlert error={options.error} />
      <p className="text-ink-muted">
        A report covers all customers. So choose only people who may see
        everything in it.
      </p>
      <OptionCheckboxes
        legend="Everyone with the role"
        options={options.data?.roles ?? []}
        value={value.role_ids ?? []}
        onChange={(role_ids) => onChange({ ...value, role_ids })}
      />
      <OptionCheckboxes
        legend="People"
        options={options.data?.users ?? []}
        value={value.user_ids ?? []}
        onChange={(user_ids) => onChange({ ...value, user_ids })}
      />
      <ListField
        label="Other email addresses"
        hint="Put a comma between them."
        error={emailsError}
        value={value.emails ?? []}
        onChange={(emails) => onChange({ ...value, emails })}
      />
    </>
  );
}
