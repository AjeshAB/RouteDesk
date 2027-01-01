"use client";

import type { ReactNode } from "react";

import { FormFooter } from "@/components/ui/form-footer";
import { Panel } from "@/components/ui/panel";
import { TextField } from "@/components/ui/text-field";
import { DetailsForm } from "@/features/fields/details-form";
import { IspSelect } from "@/features/isps/isp-select";
import { ListOptionSelect } from "@/features/lists/list-option-select";
import { ApiError } from "@/lib/api/api-error";
import type { LinkInput } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";
import { useFormState } from "@/lib/use-form-state";

interface LinkFormProps {
  initial: LinkInput;
  submitLabel: string;
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
  onSubmit: (link: LinkInput) => void;
  /** More panels to put first. */
  children?: ReactNode;
}

/** ISP, role, speed and every other detail of a link. */
export function LinkForm({
  initial,
  submitLabel,
  cancelHref,
  isBusy,
  error: rawError,
  onSubmit,
  children,
}: LinkFormProps) {
  const [values, setValue] = useFormState(initial);
  const error = rawError ? ApiError.from(rawError) : null;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit(values);
      }}
      className="flex flex-col gap-4"
    >
      {children}
      <Panel title="Link">
        <div className="grid gap-4 md:grid-cols-2">
          <IspSelect
            error={error?.fields.isp_id}
            value={values.isp_id}
            onChange={(id) => setValue("isp_id", id)}
          />
          <ListOptionSelect
            list="link_role"
            label="Role"
            hint="For example: Primary or Secondary."
            error={error?.fields.role_id}
            value={values.role_id}
            onChange={(id) => setValue("role_id", id)}
          />
          <ListOptionSelect
            list="connection_type"
            label="Connection type"
            error={error?.fields.connection_type_id}
            value={values.connection_type_id}
            onChange={(id) => setValue("connection_type_id", id)}
          />
          <TextField
            label="Circuit ID"
            hint="The ISP's number for this link."
            error={error?.fields.circuit_id}
            value={values.circuit_id}
            onChange={(text) => setValue("circuit_id", text)}
          />
          <TextField
            label="Download speed (Mbps)"
            type="number"
            step="any"
            error={error?.fields.download_mbps}
            value={values.download_mbps}
            onChange={(text) => setValue("download_mbps", toNumber(text))}
          />
          <TextField
            label="Upload speed (Mbps)"
            type="number"
            step="any"
            error={error?.fields.upload_mbps}
            value={values.upload_mbps}
            onChange={(text) => setValue("upload_mbps", toNumber(text))}
          />
        </div>
      </Panel>
      <DetailsForm
        record="link"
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
