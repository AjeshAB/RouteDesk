"use client";

import { Ban, Pencil } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SectionTabs } from "@/components/ui/section-tabs";
import { useCan } from "@/features/auth/current-user-provider";
import { FilesPanel } from "@/features/files/files-panel";
import { HistoryPanel } from "@/features/history/history-panel";
import { PAYMENT_METHODS } from "@/features/payment-methods/payment-methods";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { EditPaymentDialog } from "./edit-payment-dialog";
import { PaymentLines } from "./payment-lines";
import { PaymentStatusBadge } from "./payment-status";
import { RefundsPanel } from "./refunds-panel";
import { RejectDialog } from "./reject-dialog";
import { useIspPayment } from "./use-isp-payment";

/** Page body for one payment to an ISP. */
export function IspPaymentPage({ id }: { id: string }) {
  const { data: payment, error } = useIspPayment(id);
  const canCreate = useCan("isp_payments.create");
  const canEdit = useCan("isp_payments.edit");
  const canReject = useCan("isp_payments.reject");
  const canOpenLinks = useCan("links.view");
  const [open, setOpen] = useState<"edit" | "reject" | null>(null);
  if (!payment) return error ? <ErrorAlert error={error} /> : <Loading />;

  const isPaid = payment.status === "paid";
  const total = payment.net + payment.tax;
  const money = (amount: number) => formatMoney(amount, payment.currency);
  const isp = payment.isp_name ?? "No ISP";
  return (
    <>
      <PageHeader
        title={payment.net + payment.tax ? `${money(total)} to ${isp}` : isp}
        description={payment.summary}
        actions={
          <>
            <span className="self-center">
              <PaymentStatusBadge status={payment.status} />
            </span>
            {canReject && payment.status !== "rejected" && (
              <Button icon={Ban} onClick={() => setOpen("reject")}>
                Reject
              </Button>
            )}
            {canEdit && isPaid && (
              <Button
                icon={Pencil}
                look="primary"
                onClick={() => setOpen("edit")}
              >
                Edit
              </Button>
            )}
          </>
        }
      />
      <Panel>
        <FactList
          facts={[
            {
              label: payment.method ? "Paid on" : "Entered on",
              value: formatDate(payment.paid_on),
            },
            { label: "Reason", value: payment.reason },
            {
              label: "Paid by",
              value: payment.method && PAYMENT_METHODS[payment.method],
            },
            { label: "Reference", value: payment.reference },
            { label: "ISP's invoice number", value: payment.bill_number },
            {
              label: "Invoice date",
              value: payment.billed_on && formatDate(payment.billed_on),
            },
            {
              label: "Income tax held back (TDS)",
              value: payment.withheld > 0 && money(payment.withheld),
            },
            {
              label: "Sent to the ISP",
              value: payment.withheld > 0 && money(total - payment.withheld),
            },
            {
              label: "Refunded",
              value: payment.refunded > 0 && money(payment.refunded),
            },
            { label: "Recorded by", value: payment.created_by_name },
            { label: "Note", value: payment.note },
          ].filter((fact) => fact.value !== false)}
        />
        <PaymentLines payment={payment} canOpenLinks={canOpenLinks} />
      </Panel>
      <SectionTabs
        label="Parts of this payment"
        sections={[
          {
            key: "files",
            label: "Files",
            content: (
              <FilesPanel
                owner={{ kind: "isp_payment", id }}
                canEdit={canEdit}
                canAdd={canEdit || canCreate}
              />
            ),
          },
          {
            key: "refunds",
            label: "Refunds",
            isHidden: !isPaid,
            content: <RefundsPanel payment={payment} />,
          },
          {
            key: "history",
            label: "History",
            content: <HistoryPanel entityType="isp_payment" id={id} />,
          },
        ]}
      />

      {open === "edit" && (
        <EditPaymentDialog payment={payment} onClose={() => setOpen(null)} />
      )}
      {open === "reject" && (
        <RejectDialog paymentId={id} onClose={() => setOpen(null)} />
      )}
    </>
  );
}
