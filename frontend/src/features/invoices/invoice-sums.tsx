import type { InvoiceDetails } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";
import { formatPercent } from "@/lib/format/percent";

import { taxTotals } from "./tax-totals";

/** Sums below the lines of an invoice. */
export function InvoiceSums({ invoice }: { invoice: InvoiceDetails }) {
  const money = (amount: number) => formatMoney(amount, invoice.currency);
  const rows = [
    { label: "Before tax", amount: money(invoice.net) },
    ...taxTotals(invoice.lines).map((tax) => ({
      label: `${tax.name} ${formatPercent(tax.rate_bp)}`,
      amount: money(tax.amount),
    })),
  ];
  const isIssued = invoice.kind === "invoice" && invoice.status !== "draft";
  return (
    <dl className="ml-auto w-full max-w-xs">
      {rows.map(({ label, amount }) => (
        <div key={label} className="flex justify-between gap-4 py-1">
          <dt className="text-ink-muted">{label}</dt>
          <dd>{amount}</dd>
        </div>
      ))}
      <div className="border-line flex justify-between gap-4 border-t py-2 text-lg font-semibold">
        <dt>Total</dt>
        <dd>{money(invoice.total)}</dd>
      </div>
      {isIssued && (
        <>
          {invoice.credited > 0 && (
            <div className="flex justify-between gap-4 py-1">
              <dt className="text-ink-muted">Taken back</dt>
              <dd>{money(-invoice.credited)}</dd>
            </div>
          )}
          {invoice.paid > 0 && (
            <div className="flex justify-between gap-4 py-1">
              <dt className="text-ink-muted">Paid</dt>
              <dd>{money(-invoice.paid)}</dd>
            </div>
          )}
          <div className="flex justify-between gap-4 py-1 font-semibold">
            <dt>{invoice.open < 0 ? "To give back" : "Left to pay"}</dt>
            <dd>{money(Math.abs(invoice.open))}</dd>
          </div>
        </>
      )}
    </dl>
  );
}
