"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { ApiError } from "@/lib/api/api-error";
import type { IspInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

interface IspFormProps {
  initial: IspInput;
  submitLabel: string;
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
  onSubmit: (isp: IspInput) => void;
}

/** Name, support numbers and other details of an ISP. */
export function IspForm({
  initial,
  submitLabel,
  cancelHref,
  isBusy,
  error: rawError,
  onSubmit,
}: IspFormProps) {
  const [values, setValue] = useFormState<IspInput>(initial);
  const error = rawError ? ApiError.from(rawError) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit(values);
      }}
      className="flex flex-col gap-4"
    >
      <Panel title="ISP">
        <div className="max-w-md">
          <TextField
            label="Name"
            required
            error={error?.fields.name}
            value={values.name}
            onChange={(name) => setValue("name", name)}
          />
        </div>
        <Checkbox
          label="Offer for new links"
          description="Unticking hides it when a link is added. Links that use it keep it."
          isChecked={values.is_active}
          onChange={(isActive) => setValue("is_active", isActive)}
        />
      </Panel>
      <DetailsForm
        record="isp"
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
