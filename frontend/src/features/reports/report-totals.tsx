import { StatTile } from "@/components/ui/stat-tile";
import type { ReportSums } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";

/** What came in, what it cost and what is left, for one currency. */
export function ReportTotals({ sums }: { sums: ReportSums }) {
  const tiles = [
    { label: "Income", amount: sums.income, note: "Invoices, less credits" },
    {
      label: "ISP costs",
      amount: sums.isp_costs,
      note: "Payments, less refunds",
    },
    {
      label: "Expenses",
      amount: sums.expenses,
      note: "Office and locations",
    },
    { label: "Margin", amount: sums.margin, note: "Income less all costs" },
  ];
  return (
    <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
      {tiles.map(({ label, amount, note }) => (
        <StatTile
          key={label}
          label={label}
          value={formatMoney(amount, sums.currency)}
          note={note}
        />
      ))}
    </dl>
  );
}
