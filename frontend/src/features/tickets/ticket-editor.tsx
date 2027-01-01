"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useTeams } from "@/features/teams/use-teams";

import { placeOf } from "./place";
import { TicketForm } from "./ticket-form";
import { useTicket } from "./use-ticket";
import { useTicketOptions } from "./use-ticket-options";
import { useUpdateTicket } from "./use-update-ticket";

/** Page body for changing a ticket. */
export function TicketEditor({ id }: { id: string }) {
  const router = useRouter();
  const ticket = useTicket(id);
  const options = useTicketOptions();
  const teams = useTeams();
  const update = useUpdateTicket(id);
  const page = `/operations/tickets/${id}`;
  const error = ticket.error ?? options.error ?? teams.error;
  return (
    <>
      <PageHeader
        title={ticket.data ? `Edit ${ticket.data.code}` : "Edit ticket"}
      />
      <ErrorAlert error={error} />
      {/* Waits for a fresh copy, so nobody saves over a colleague's change. */}
      {ticket.data &&
      ticket.isFetchedAfterMount &&
      options.data &&
      teams.data ? (
        <TicketForm
          initial={ticket.data}
          initialPlace={placeOf(ticket.data)}
          options={options.data}
          teams={teams.data}
          submitLabel="Save changes"
          cancelHref={page}
          isBusy={update.isPending}
          error={update.error}
          onSubmit={(body) =>
            update.mutate(body, { onSuccess: () => router.push(page) })
          }
        />
      ) : (
        !error && <Loading />
      )}
    </>
  );
}
