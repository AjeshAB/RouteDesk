"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { FormSection } from "@/components/ui/form-section";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { useTeams } from "@/features/teams/use-teams";
import { ApiError } from "@/lib/api/api-error";
import type {
  EmailReportListResponse,
  ReportKind,
  ScheduledReportResponse,
} from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

import { inputOf, newReport } from "./report-input";
import { ReportRecipientsInputs } from "./report-recipients-inputs";
import { ScheduleInputs } from "./schedule-inputs";
import { useSaveEmailReport } from "./use-save-email-report";

interface EmailReportDialogProps {
  /** The report to change. Leave out to add one. */
  report?: ScheduledReportResponse;
  list: EmailReportListResponse;
  onClose: () => void;
}

/** What is in a report, when it goes out and who gets it. */
export function EmailReportDialog({
  report,
  list,
  onClose,
}: EmailReportDialogProps) {
  const save = useSaveEmailReport(report?.id);
  const kinds = list.kinds.filter((kind) => kind.is_allowed);
  const [values, setValue] = useFormState(
    report ? inputOf(report) : newReport(kinds[0]?.kind ?? "team_tickets"),
  );
  const kind = kinds.find((item) => item.kind === values.kind);
  const teams = useTeams();
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title={report ? `Edit ${report.name}` : "New email report"}
      submitLabel={report ? "Save changes" : "Add report"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <Checkbox
        label="Send this report"
        isChecked={values.is_on}
        onChange={(isOn) => setValue("is_on", isOn)}
      />
      <TextField
        label="Name"
        required
        maxLength={80}
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <SelectField
        label="What is in it"
        hint={kind?.description}
        options={kinds.map((item) => ({ value: item.kind, label: item.label }))}
        value={values.kind}
        onChange={(next) => setValue("kind", next as ReportKind)}
      />
      {kind?.has_team && (
        <SelectField
          label="Team"
          emptyLabel="All teams"
          error={error?.fields.team_id}
          options={(teams.data ?? [])
            .filter((team) => team.is_active || team.id === values.team_id)
            .map((team) => ({ value: team.id, label: team.name }))}
          value={values.team_id}
          onChange={(id) => setValue("team_id", id || null)}
        />
      )}
      {kind?.has_days_ahead && (
        <TextField
          label="Days to look ahead"
          hint="Lists what falls due within so many days as well. 0 adds only what is due today."
          type="number"
          min={0}
          max={90}
          required
          error={error?.fields.days_ahead}
          value={values.days_ahead}
          onChange={(text) => setValue("days_ahead", toNumber(text) ?? 0)}
        />
      )}
      <Checkbox
        label="Send nothing if there is nothing to report"
        isChecked={values.skips_empty}
        onChange={(skips) => setValue("skips_empty", skips)}
      />
      <FormSection title="When">
        <ScheduleInputs
          value={values.schedule}
          timeZone={list.time_zone}
          errors={error?.fields}
          onChange={(schedule) => setValue("schedule", schedule)}
        />
      </FormSection>
      <FormSection title="Who" error={error?.fields.recipients}>
        <ReportRecipientsInputs
          value={values.recipients ?? {}}
          emailsError={error?.fields.emails}
          onChange={(recipients) => setValue("recipients", recipients)}
        />
      </FormSection>
    </FormDialog>
  );
}
