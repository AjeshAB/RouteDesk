"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SettingsList } from "@/components/ui/settings-list";
import { plural } from "@/lib/format/plural";

import { describeHours } from "./describe-hours";
import { DeleteWorkCalendar } from "./delete-work-calendar";
import { useWorkCalendars } from "./use-work-calendars";
import { WorkCalendarDialog } from "./work-calendar-dialog";

/** Every calendar: the hours in which targets count. */
export function WorkCalendarsPanel() {
  const { data, error } = useWorkCalendars();
  if (!data) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <SettingsList
      title="Working hours"
      description="Time targets only count during these hours, and not on holidays."
      emptyMessage="There is no calendar yet."
      items={data}
      render={(item) => (
        <>
          <span className="font-medium">{item.name}</span>
          <span className="text-ink-muted block text-sm">
            {describeHours(item)}
            {(item.holidays ?? []).length > 0 &&
              `. ${plural((item.holidays ?? []).length, "holiday")}`}
          </span>
        </>
      )}
      renderActions={(item) => (
        <DeleteWorkCalendar id={item.id} name={item.name} />
      )}
      renderDialog={(props) => <WorkCalendarDialog {...props} />}
    />
  );
}
