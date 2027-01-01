"use client";

import { SectionTabs } from "@/components/ui/section-tabs";
import { SettingsList } from "@/components/ui/settings-list";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { ColourBadge } from "@/features/tickets/colour-badge";
import { TicketIcon } from "@/features/tickets/ticket-icon";
import { useTicketOptions } from "@/features/tickets/use-ticket-options";

import { EntryTypeDialog } from "./entry-type-dialog";
import { GeneralPanel } from "./general-panel";
import { PriorityDialog } from "./priority-dialog";
import { TicketStatusDialog } from "./status-dialog";
import { STATUS_GROUPS } from "./status-groups";
import { TypeDialog } from "./type-dialog";

/** Every list that shapes tickets. */
export function TicketSettings() {
  const { data: options, error } = useTicketOptions();
  if (!options) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <SectionTabs
      label="Parts of the ticket settings"
      sections={[
        {
          key: "statuses",
          label: "Statuses",
          content: (
            <SettingsList
              title="Statuses"
              description="Where a ticket can stand, and what that means."
              items={options.statuses}
              render={(status) => (
                <>
                  <ColourBadge colour={status.colour}>
                    {status.name}
                  </ColourBadge>
                  <span className="text-ink-muted ml-2 text-sm">
                    Counts as {STATUS_GROUPS[status.group].label.toLowerCase()}
                  </span>
                </>
              )}
              renderDialog={(props) => <TicketStatusDialog {...props} />}
            />
          ),
        },
        {
          key: "types",
          label: "Ticket types",
          content: (
            <SettingsList
              title="Ticket types"
              description="Kinds of work, each with its own team, statuses and details."
              items={options.types}
              render={(type) => (
                <span className="flex flex-wrap items-center gap-2">
                  <TicketIcon name={type.icon} />
                  {type.name}
                  <span className="text-ink-muted text-sm">
                    {type.default_team_name ?? "No team"}
                  </span>
                </span>
              )}
              renderDialog={(props) => (
                <TypeDialog {...props} options={options} />
              )}
            />
          ),
        },
        {
          key: "priorities",
          label: "Priorities",
          content: (
            <SettingsList
              title="Priorities"
              description="How urgent a ticket can be, the most urgent first."
              items={options.priorities}
              render={(priority) => (
                <ColourBadge colour={priority.colour}>
                  {priority.name}
                </ColourBadge>
              )}
              renderDialog={(props) => <PriorityDialog {...props} />}
            />
          ),
        },
        {
          key: "entries",
          label: "Timeline entries",
          content: (
            <SettingsList
              title="Timeline entries"
              description="What people can add to a timeline besides a note."
              items={options.entry_types}
              render={(type) => type.name}
              renderDialog={(props) => <EntryTypeDialog {...props} />}
            />
          ),
        },
        {
          key: "general",
          label: "How tickets start",
          content: <GeneralPanel options={options} />,
        },
      ]}
    />
  );
}
