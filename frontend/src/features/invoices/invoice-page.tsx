"use client";

import { Download } from "lucide-react";

import { ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { TextLink } from "@/components/ui/text-link";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { HistoryPanel } from "@/features/history/history-panel";
import { formatDate } from "@/lib/format/date";

import { InvoiceActions } from "./invoice-actions";
import { InvoiceLines } from "./invoice-lines";
import { InvoiceStatusBadge } from "./invoice-status";
import { InvoiceSums } from "./invoice-sums";
import { PartyFacts } from "./party-facts";
import { PaymentsPanel } from "./payments-panel";
import { useInvoice } from "./use-invoice";

/** Page body for an invoice or credit note, in both portals. */
export function InvoicePage({ id }: { id: string }) {
  const portalPath = usePortalPath();
  const isStaff = useCurrentUser().portal === "operations";
  const canOpenProject = useCan("projects.view") && isStaff;
  const canEdit = useCan("customer_invoices.edit");
  const { data: invoice, error } = useInvoice(id);
  if (!invoice) return error ? <ErrorAlert error={error} /> : <Loading />;

  const kind = invoice.kind === "invoice" ? "Invoice" : "Credit note";
  const isPayable = invoice.kind === "invoice" && invoice.status !== "draft";
  return (
    <>
      <PageHeader
        title={invoice.number ? `${kind} ${invoice.number}` : "Draft invoice"}
        description={`${invoice.buyer_name}, ${invoice.project_name}`}
        actions={
          <>
            <span className="self-center">
              <InvoiceStatusBadge invoice={invoice} />
            </span>
            <ButtonLink
              href={`/api/invoices/${id}/pdf`}
              prefetch={false}
              download
            >
              <Download size={18} aria-hidden />
              PDF
            </ButtonLink>
            <InvoiceActions invoice={invoice} />
          </>
        }
      />
      <Panel>
        <div className="grid gap-6 sm:grid-cols-2">
          <PartyFacts label="From" party={invoice.seller} />
          <PartyFacts label="To" party={invoice.buyer} />
        </div>
        <FactList
          facts={[
            {
              label: "Date",
              value: invoice.issued_on && formatDate(invoice.issued_on),
            },
            {
              label: "Pay by",
              value: invoice.due_on && formatDate(invoice.due_on),
            },
            { label: "Place of supply", value: invoice.place_of_supply },
            {
              label: "Project",
              value: canOpenProject && (
                <TextLink href={`/operations/projects/${invoice.project_id}`}>
                  {invoice.project_name}
                </TextLink>
              ),
            },
            {
              label: "For invoice",
              value: invoice.corrects && (
                <TextLink href={portalPath(`/invoices/${invoice.corrects.id}`)}>
                  {invoice.corrects.number}
                </TextLink>
              ),
            },
            {
              label: "Credit notes",
              value: invoice.credit_notes.length > 0 && (
                <span className="flex flex-wrap gap-x-3">
                  {invoice.credit_notes.map((note) => (
                    <TextLink
                      key={note.id}
                      href={portalPath(`/invoices/${note.id}`)}
                    >
                      {note.number}
                    </TextLink>
                  ))}
                </span>
              ),
            },
            {
              label: invoice.corrects ? "Reason" : "Note",
              value: invoice.note,
            },
          ].filter((fact) => fact.value !== false)}
        />
        <InvoiceLines invoice={invoice} />
        <InvoiceSums invoice={invoice} />
      </Panel>
      <SectionTabs
        label="Parts of this invoice"
        sections={[
          {
            key: "payments",
            label: "Payments",
            isHidden: !isPayable,
            content: <PaymentsPanel invoice={invoice} canEdit={canEdit} />,
          },
          {
            key: "history",
            label: "History",
            isHidden: !isStaff,
            content: <HistoryPanel entityType="invoice" id={id} />,
          },
        ]}
      />
    </>
  );
}
