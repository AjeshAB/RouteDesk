"use client";

import { Checkbox } from "@/components/ui/checkbox";
import { FormDialog } from "@/components/ui/form-dialog";
import type { ItemDialogProps } from "@/components/ui/settings-list";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { WorkCalendar, WorkCalendarInput } from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { HolidaysField } from "./holidays-field";
import { HoursField } from "./hours-field";
import { useSaveWorkCalendar } from "./use-save-work-calendar";
import { WEEKDAYS } from "@/lib/format/weekdays";

/** Monday to Saturday, as most offices in India work. */
const USUAL_HOURS = WEEKDAYS.slice(0, 6).map(({ weekday }) => ({
  weekday,
  from: "09:00",
  to: "18:00",
}));

const TIME_ZONES = Intl.supportedValuesOf("timeZone");

/** Name, hours and holidays of a calendar. */
export function WorkCalendarDialog({
  item,
  onClose,
}: ItemDialogProps<WorkCalendar>) {
  const save = useSaveWorkCalendar(item?.id);
  const [values, setValue] = useFormState<WorkCalendarInput>(
    item ?? {
      name: "",
      time_zone: "Asia/Kolkata",
      is_always: false,
      hours: USUAL_HOURS,
      holidays: [],
    },
  );
  const error = save.error ? ApiError.from(save.error) : null;
  // Browsers leave out some names that are known elsewhere.
  const zones = [...new Set([values.time_zone, ...TIME_ZONES])].sort();
  return (
    <FormDialog
      title={item ? `Edit ${item.name}` : "New calendar"}
      submitLabel={item ? "Save changes" : "Add calendar"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() => save.mutate(values, { onSuccess: onClose })}
      onClose={onClose}
    >
      <TextField
        label="Name"
        hint="For example: Office hours."
        required
        error={error?.fields.name}
        value={values.name}
        onChange={(name) => setValue("name", name)}
      />
      <SelectField
        label="Time zone"
        error={error?.fields.time_zone}
        options={zones.map((zone) => ({ value: zone, label: zone }))}
        value={values.time_zone}
        onChange={(zone) => setValue("time_zone", zone)}
      />
      <Checkbox
        label="Day and night"
        description="Every hour of every day counts, holidays too."
        isChecked={values.is_always}
        onChange={(isAlways) => setValue("is_always", isAlways)}
      />
      {!values.is_always && (
        <>
          <HoursField
            value={values.hours ?? []}
            error={error?.fields.hours}
            onChange={(hours) => setValue("hours", hours)}
          />
          <HolidaysField
            value={values.holidays ?? []}
            error={error?.fields.holidays}
            onChange={(holidays) => setValue("holidays", holidays)}
          />
        </>
      )}
    </FormDialog>
  );
}
