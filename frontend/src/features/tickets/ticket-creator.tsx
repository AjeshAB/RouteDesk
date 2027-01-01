"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useTeams } from "@/features/teams/use-teams";

import { TicketForm } from "./ticket-form";
import { useCreateTicket } from "./use-create-ticket";
import { useTicketOptions } from "./use-ticket-options";

/** Page body for raising a ticket. */
export function TicketCreator() {
  const router = useRouter();
  const options = useTicketOptions();
  const teams = useTeams();
  const create = useCreateTicket();
  const error = options.error ?? teams.error;
  const type = options.data?.types.find((item) => item.is_active);
  return (
    <>
      <PageHeader title="New ticket" />
      <ErrorAlert error={error} />
      {options.data && teams.data && type ? (
        <TicketForm
          isNew
          initial={{
            subject: "",
            type_id: type.id,
            priority_id: type.default_priority_id,
            team_id: type.default_team_id,
          }}
          options={options.data}
          teams={teams.data}
          submitLabel="Raise ticket"
          cancelHref="/operations/tickets"
          isBusy={create.isPending}
          error={create.error}
          onSubmit={(ticket) =>
            create.mutate(ticket, {
              onSuccess: ({ id }) => router.push(`/operations/tickets/${id}`),
            })
          }
        />
      ) : (
        !error && <Loading />
      )}
    </>
  );
}
