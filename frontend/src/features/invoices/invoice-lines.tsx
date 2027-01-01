import { DataTable, type Column } from "@/components/ui/data-table";
import type { InvoiceDetails, InvoiceLine } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";
import { formatPercent } from "@/lib/format/percent";
import { formatPeriod } from "@/lib/format/period";

/** What an invoice charges, one row per line. */
export function InvoiceLines({ invoice }: { invoice: InvoiceDetails }) {
  const money = (amount: number) => formatMoney(amount, invoice.currency);
  const columns: Column<InvoiceLine>[] = [
    {
      header: "Description",
      render: (line) => (
        <>
          <strong className="font-semibold">{line.description}</strong>
          <span className="text-ink-muted block text-sm">{line.place}</span>
        </>
      ),
    },
    {
      header: "Period",
      render: (line) => formatPeriod(line.period_start, line.period_end),
    },
    { header: "Quantity", render: (line) => line.quantity_milli / 1000 },
    {
      header: "Price",
      render: (line) => (
        <>
          {money(line.unit_price)}
          {line.discount_bp > 0 && (
            <span className="text-ink-muted block text-sm">
              {formatPercent(line.discount_bp)} discount
            </span>
          )}
        </>
      ),
    },
    {
      header: "Tax",
      render: (line) =>
        line.taxes
          .map((tax) => `${tax.name} ${formatPercent(tax.rate_bp)}`)
          .join(" + ") || "None",
    },
    { header: "Before tax", render: (line) => money(line.net) },
  ];
  return (
    <DataTable
      caption="What is charged"
      columns={columns}
      rows={invoice.lines}
      rowKey={(line) => line.id}
      emptyMessage="Nothing is on this invoice."
    />
  );
}
