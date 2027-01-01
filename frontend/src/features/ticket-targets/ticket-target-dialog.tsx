"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { FormDialog } from "@/components/ui/form-dialog";
import type { ItemDialogProps } from "@/components/ui/settings-list";
import { SelectField } from "@/components/ui/select-field";
import { TimeSpanField } from "@/components/ui/time-span-field";
import { ProjectPicker } from "@/features/projects/project-picker";
import { useFieldChoices } from "@/features/ticket-views/use-field-choices";
import { useWorkCalendars } from "@/features/work-calendars/use-work-calendars";
import { ApiError } from "@/lib/api/api-error";
import type {
  TicketTarget,
  TicketTargetInput,
  UserProject,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSaveTicketTarget } from "./use-save-ticket-target";

/** Which tickets a target is for, its two times and the hours that count. */
export function TicketTargetDialog({
  item,
  onClose,
}: ItemDialogProps<TicketTarget & { name: string }>) {
  const save = useSaveTicketTarget(item?.id);
  const calendars = useWorkCalendars();
  const choicesOf = useFieldChoices();
  const [projects, setProjects] = useState<UserProject[]>(
    item?.project_id
      ? [{ id: item.project_id, name: item.project_name ?? "" }]
      : [],
  );
  const [values, setValue] = useFormState<TicketTargetInput>(
    item ?? { calendar_id: "" },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  const choices = (key: "type" | "priority", chosen?: string | null) =>
    choicesOf({ key, kind: "choice", options: [] }).filter(
      (choice) => !choice.isOld || choice.value === chosen,
    );
  return (
    <FormDialog
      title={item ? "Edit time target" : "New time target"}
      submitLabel={item ? "Save changes" : "Add time target"}
      isBusy={save.isPending}
      isIncomplete={!calendars.data}
      error={error}
      onSubmit={() =>
        save.mutate(
          { ...values, project_id: projects[0]?.id ?? null },
          { onSuccess: onClose },
        )
      }
      onClose={onClose}
    >
      <ErrorAlert error={calendars.error} />
      <p className="text-ink-muted">
        Choose which tickets it is for. Leave all three open for every ticket
        without a closer target.
      </p>
      <div className="grid gap-4 sm:grid-cols-2">
        <SelectField
          label="Type"
          emptyLabel="Every type"
          options={choices("type", values.type_id)}
          value={values.type_id}
          onChange={(id) => setValue("type_id", id || null)}
        />
        <SelectField
          label="Priority"
          emptyLabel="Every priority"
          options={choices("priority", values.priority_id)}
          value={values.priority_id}
          onChange={(id) => setValue("priority_id", id || null)}
        />
      </div>
      <div>
        <p className="mb-1.5 font-medium">Project</p>
        <ProjectPicker
          selected={projects}
          emptyMessage="Every project."
          // A target is for one project at most, so a new one takes its place.
          onChange={(chosen) => setProjects(chosen.slice(-1))}
        />
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <TimeSpanField
          label="First reply within"
          hint="For tickets that the customer sees."
          error={error?.fields.first_reply_minutes}
          value={values.first_reply_minutes}
          onChange={(minutes) => setValue("first_reply_minutes", minutes)}
        />
        <TimeSpanField
          label="Done within"
          hint="Time in a waiting status does not count."
          error={error?.fields.resolution_minutes}
          value={values.resolution_minutes}
          onChange={(minutes) => setValue("resolution_minutes", minutes)}
        />
      </div>
      <SelectField
        label="Hours that count"
        emptyLabel="Choose"
        required
        error={error?.fields.calendar_id}
        options={(calendars.data ?? []).map(({ id, name }) => ({
          value: id,
          label: name,
        }))}
        value={values.calendar_id}
        onChange={(id) => setValue("calendar_id", id)}
      />
    </FormDialog>
  );
}
