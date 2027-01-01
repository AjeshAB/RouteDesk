"use client";

import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { ApiError } from "@/lib/api/api-error";
import type { ProjectInput, ProjectStatus } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { PROJECT_STATUSES } from "./project-status";

interface ProjectFormProps {
  initial: ProjectInput;
  submitLabel: string;
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
  onSubmit: (project: ProjectInput) => void;
}

/** Name, status and details of a project. */
export function ProjectForm({
  initial,
  submitLabel,
  cancelHref,
  isBusy,
  error: rawError,
  onSubmit,
}: ProjectFormProps) {
  const [values, setValue] = useFormState<ProjectInput>({
    name: initial.name,
    status: initial.status,
    details: initial.details,
  });
  const error = rawError ? ApiError.from(rawError) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit(values);
      }}
      className="flex flex-col gap-4"
    >
      <Panel title="Project">
        <div className="grid gap-4 md:grid-cols-2">
          <TextField
            label="Name"
            hint="Usually the name of the customer."
            required
            error={error?.fields.name}
            value={values.name}
            onChange={(name) => setValue("name", name)}
          />
          <SelectField
            label="Status"
            options={PROJECT_STATUSES}
            value={values.status}
            onChange={(status) => setValue("status", status as ProjectStatus)}
          />
        </div>
      </Panel>
      <DetailsForm
        record="project"
        value={values.details ?? {}}
        errors={error?.fields}
        onChange={(details) => setValue("details", details)}
      />
      <FormFooter
        submitLabel={submitLabel}
        cancelHref={cancelHref}
        isBusy={isBusy}
        error={error}
      />
    </form>
  );
}
