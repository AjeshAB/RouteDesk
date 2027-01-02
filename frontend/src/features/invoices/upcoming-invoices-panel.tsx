"use client";

import { Receipt } from "lucide-react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import { today } from "@/lib/format/date";
import { plural } from "@/lib/format/plural";

import { UpcomingInvoice } from "./upcoming-invoice";
import { useCreateDueInvoices } from "./use-create-due-invoices";
import { useUpcomingInvoices } from "./use-upcoming-invoices";

/** How far the list looks ahead. */
const DAYS = 100;

/** Which invoices a project gets next, and what is missing for them. */
export function UpcomingInvoicesPanel({ projectId }: { projectId: string }) {
  const plan = useUpcomingInvoices(projectId, DAYS);
  const create = useCreateDueInvoices(projectId);
  const canCreate = useCan("customer_invoices.create");
  const isDue = plan.data?.invoices.some(
    (invoice) => invoice.bill_on <= today(),
  );
  const created = create.data?.created.length ?? 0;
  return (
    <Panel
      title="Upcoming invoices"
      description={`The next ${DAYS} days. Invoices are made by themselves on their day.`}
      actions={
        canCreate &&
        isDue && (
          <Button
            icon={Receipt}
            isBusy={create.isPending}
            onClick={() => create.mutate()}
          >
            Create due invoices now
          </Button>
        )
      }
    >
      <ErrorAlert error={plan.error ?? create.error} />
      {plan.isPending && <Loading />}
      {created > 0 && (
        <Alert tone="good">{plural(created, "invoice")} created.</Alert>
      )}
      {[
        ...new Set([
          ...(plan.data?.problems ?? []),
          ...(create.data?.problems ?? []),
        ]),
      ].map((problem) => (
        <Alert key={problem} tone="warn">
          {problem}
        </Alert>
      ))}
      {plan.data?.invoices.length === 0 && (
        <p className="text-ink-muted">
          No invoices are coming. Add a price to this project, a location or a
          link to change that.
        </p>
      )}
      {plan.data && plan.data.invoices.length > 0 && (
        <ul className="flex flex-col gap-3">
          {plan.data.invoices.map((invoice, index) => (
            <UpcomingInvoice key={index} invoice={invoice} />
          ))}
        </ul>
      )}
    </Panel>
  );
}
