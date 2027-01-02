"use client";

import { useRouter } from "next/navigation";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { useTeams } from "@/features/teams/use-teams";

import type { PlaceKey } from "./place";
import { TicketForm } from "./ticket-form";
import { useCreateTicket } from "./use-create-ticket";
import { usePlace } from "./use-place";
import { useTicketOptions } from "./use-ticket-options";

interface TicketCreatorProps {
  about: PlaceKey | null;
  /** A subject to start from, such as the problem that live monitoring saw. */
  subject?: string;
}

/** Page body for raising a ticket, maybe about a place that is known already. */
export function TicketCreator({ about, subject = "" }: TicketCreatorProps) {
  const router = useRouter();
  const options = useTicketOptions();
  const teams = useTeams();
  const place = usePlace(about);
  const create = useCreateTicket();
  const error = options.error ?? teams.error ?? place.error;
  const type = options.data?.types.find((item) => item.is_active);
  return (
    <>
      <PageHeader title="New ticket" />
      <ErrorAlert error={error} />
      {options.data && teams.data && type && place.isSuccess ? (
        <TicketForm
          isNew
          initial={{
            subject,
            type_id: type.id,
            priority_id: type.default_priority_id,
            team_id: type.default_team_id,
            is_for_customer: type.is_for_customers,
          }}
          initialPlace={place.data}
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
