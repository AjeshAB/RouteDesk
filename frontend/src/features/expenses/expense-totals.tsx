import { FactList } from "@/components/ui/fact-list";
import { StatTile } from "@/components/ui/stat-tile";
import type { ExpenseSummary } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";

/** What expenses come to, by time and by type. */
export function ExpenseTotals({
  summary,
  isFiltered,
}: {
  summary: ExpenseSummary;
  isFiltered: boolean;
}) {
  return (
    <>
      {summary.totals.map((total) => {
        const money = (amount: number) => formatMoney(amount, total.currency);
        return (
          <dl
            key={total.currency}
            className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4"
          >
            <StatTile label="This month" value={money(total.this_month)} />
            <StatTile label="Last month" value={money(total.last_month)} />
            <StatTile
              label="This financial year"
              value={money(total.this_year)}
            />
            <StatTile
              label={isFiltered ? "All that match" : "All time"}
              value={money(total.listed)}
            />
          </dl>
        );
      })}
      {summary.types.length > 1 && (
        <details>
          <summary className="cursor-pointer font-medium">By type</summary>
          <div className="pt-3">
            <FactList
              facts={summary.types.map((type) => ({
                label:
                  summary.totals.length > 1
                    ? `${type.type_name}, ${type.currency}`
                    : type.type_name,
                value: formatMoney(type.amount, type.currency),
              }))}
            />
          </div>
        </details>
      )}
    </>
  );
}
