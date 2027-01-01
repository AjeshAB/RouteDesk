"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SettingsList } from "@/components/ui/settings-list";

import { DeleteTicketTarget } from "./delete-ticket-target";
import { describePromise, describeScope } from "./describe-target";
import { TicketTargetDialog } from "./ticket-target-dialog";
import { useTicketTargets } from "./use-ticket-targets";

/** Every time target, the general ones first. */
export function TicketTargetsPanel() {
  const { data, error } = useTicketTargets();
  if (!data) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <SettingsList
      title="Time targets"
      description="How soon customers get a first reply and work is done. A target for a project counts before one for a type, and that before one for a priority."
      emptyMessage="Without targets, no ticket is ever late."
      items={data.map((target) => ({ ...target, name: describeScope(target) }))}
      render={(target) => (
        <>
          <span className="font-medium">{target.name}</span>
          <span className="text-ink-muted block text-sm">
            {describePromise(target)}. {target.calendar_name}
          </span>
        </>
      )}
      renderActions={(target) => (
        <DeleteTicketTarget id={target.id} name={target.name} />
      )}
      renderDialog={(props) => <TicketTargetDialog {...props} />}
    />
  );
}
