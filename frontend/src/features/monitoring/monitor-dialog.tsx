"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { MonitorInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { useSetLinkMonitor } from "./use-set-link-monitor";

/** Switches the monitoring of a link on or off, and sets what is pinged. */
export function MonitorDialog({
  linkId,
  settings,
  onClose,
}: {
  linkId: string;
  settings: MonitorInput;
  onClose: () => void;
}) {
  const save = useSetLinkMonitor(linkId);
  const [values, setValue] = useFormState<MonitorInput>(settings);
  const error = save.error ? ApiError.from(save.error) : null;
  return (
    <FormDialog
      title="Monitoring settings"
      submitLabel="Save changes"
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <Checkbox
        label="Check this link every minute"
        description="While this is off, the time counts neither for nor against its uptime."
        isChecked={values.is_on}
        onChange={(isOn) => setValue("is_on", isOn)}
      />
      <TextField
        label="Address to ping"
        hint="Leave this empty to use the first static IP address of the link. Some routers do not answer pings: then enter the gateway."
        error={error?.fields.address}
        value={values.address}
        onChange={(text) => setValue("address", text)}
      />
    </FormDialog>
  );
}
