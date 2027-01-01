import type { PlannedInvoice } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";
import { formatPeriod } from "@/lib/format/period";

/** One invoice that is coming, with its lines folded away. */
export function UpcomingInvoice({ invoice }: { invoice: PlannedInvoice }) {
  const money = (amount: number) => formatMoney(amount, invoice.currency);
  return (
    <li className="border-line border-t pt-3">
      <details>
        <summary className="cursor-pointer">
          <span className="font-semibold">{formatDate(invoice.bill_on)}</span>
          {": "}
          {money(invoice.net + invoice.tax)} with tax, to {invoice.buyer_name}
          <span className="text-ink-muted"> ({invoice.place_name})</span>
        </summary>
        <ul className="mt-2 flex flex-col gap-1.5 pl-4">
          {invoice.lines.map((line, index) => (
            <li key={index} className="flex justify-between gap-4">
              <span>
                {line.description}
                <span className="text-ink-muted block text-sm">
                  {[
                    line.place,
                    formatPeriod(line.period_start, line.period_end),
                  ]
                    .filter(Boolean)
                    .join(", ")}
                </span>
              </span>
              <span>{money(line.net)}</span>
            </li>
          ))}
        </ul>
      </details>
    </li>
  );
}
