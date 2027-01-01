import { Badge } from "@/components/ui/badge";
import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import type { IspPayment } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { PaymentStatusBadge } from "./payment-status";

/** Payments to ISPs. */
export function PaymentTable({
  payments,
  emptyMessage,
}: {
  payments: IspPayment[];
  emptyMessage: string;
}) {
  const columns: Column<IspPayment>[] = [
    {
      header: "Date",
      render: (payment) => (
        <TextLink href={`/operations/isp-payments/${payment.id}`}>
          {formatDate(payment.paid_on)}
        </TextLink>
      ),
    },
    { header: "ISP", render: (payment) => payment.isp_name ?? "No ISP" },
    {
      header: "For",
      render: (payment) => (
        <>
          {payment.summary}
          <span className="text-ink-muted block text-sm">{payment.places}</span>
        </>
      ),
    },
    {
      header: "Amount",
      render: (payment) => (
        <>
          {formatMoney(payment.net + payment.tax, payment.currency)}
          {payment.refunded > 0 && (
            <span className="text-ink-muted block text-sm">
              {formatMoney(payment.refunded, payment.currency)} refunded
            </span>
          )}
        </>
      ),
    },
    {
      header: "ISP's invoice",
      render: (payment) => (
        <span className="flex flex-wrap items-center gap-2">
          {payment.bill_number}
          {payment.status === "paid" && !payment.has_bill && (
            <Badge tone="warn">File missing</Badge>
          )}
        </span>
      ),
    },
    {
      header: "Status",
      render: (payment) => (
        <>
          <PaymentStatusBadge status={payment.status} />
          {payment.reason && (
            <span className="text-ink-muted block text-sm">
              {payment.reason}
            </span>
          )}
        </>
      ),
    },
  ];
  return (
    <DataTable
      caption="Payments to ISPs"
      columns={columns}
      rows={payments}
      rowKey={(payment) => payment.id}
      emptyMessage={emptyMessage}
    />
  );
}
