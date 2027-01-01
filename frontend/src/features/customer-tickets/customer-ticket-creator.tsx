"use client";

import { useRouter } from "next/navigation";

import { Alert } from "@/components/ui/alert";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import type { PlaceKey } from "@/features/tickets/place";
import { usePlace } from "@/features/tickets/use-place";

import { CustomerTicketForm } from "./customer-ticket-form";
import { useCreateCustomerTicket } from "./use-create-customer-ticket";
import { useCustomerTicketTypes } from "./use-customer-ticket-types";

/** Page body for raising a ticket as a customer. */
export function CustomerTicketCreator({ about }: { about: PlaceKey | null }) {
  const router = useRouter();
  const types = useCustomerTicketTypes();
  const place = usePlace(about);
  const create = useCreateCustomerTicket();
  const error = types.error ?? place.error;
  return (
    <>
      <PageHeader title="New ticket" />
      <ErrorAlert error={error} />
      {types.data?.length === 0 && (
        <Alert tone="warn">
          Tickets cannot be raised here at the moment. Please call or write to
          us instead.
        </Alert>
      )}
      {types.data && types.data.length > 0 && place.isSuccess && (
        <CustomerTicketForm
          types={types.data}
          initialPlace={place.data}
          isBusy={create.isPending}
          error={create.error}
          onSubmit={(ticket) =>
            create.mutate(ticket, {
              onSuccess: ({ id }) => router.push(`/customer/tickets/${id}`),
            })
          }
        />
      )}
      {!error && (types.isPending || place.isPending) && <Loading />}
    </>
  );
}
