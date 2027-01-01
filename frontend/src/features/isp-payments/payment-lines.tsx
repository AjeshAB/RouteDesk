import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import type { IspPaymentDetails, IspPaymentLine } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { formatPeriod } from "@/lib/format/period";

/** What a payment was for, one row per link and charge. */
export function PaymentLines({
  payment,
  canOpenLinks,
}: {
  payment: IspPaymentDetails;
  canOpenLinks: boolean;
}) {
  const money = (amount: number) => formatMoney(amount, payment.currency);
  const columns: Column<IspPaymentLine>[] = [
    {
      header: "For",
      render: (line) => (
        <>
          <strong className="font-semibold">{line.description}</strong>
          <span className="text-ink-muted block text-sm">
            {canOpenLinks && line.link_id ? (
              <TextLink href={`/operations/links/${line.link_id}`}>
                {line.place}
              </TextLink>
            ) : (
              line.place
            )}
          </span>
        </>
      ),
    },
    {
      header: "Period",
      render: (line) => formatPeriod(line.period_start, line.period_end),
    },
    { header: "Was due", render: (line) => formatDate(line.due_on) },
    { header: "Before tax", render: (line) => money(line.net) },
    { header: "Tax", render: (line) => money(line.tax) },
    { header: "Total", render: (line) => money(line.net + line.tax) },
  ];
  return (
    <DataTable
      caption="What was paid"
      columns={columns}
      rows={payment.lines}
      rowKey={(line) => line.id}
      emptyMessage="Nothing is on this payment."
    />
  );
}
