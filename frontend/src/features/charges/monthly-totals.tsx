"use client";

import { FactList } from "@/components/ui/fact-list";
import type { MonthlyTotal } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";

interface MonthlyTotalsProps {
  totals: MonthlyTotal[];
  canSeePrices: boolean;
  canSeeCosts: boolean;
}

/** What running charges come to per month, and what is left for us. */
export function MonthlyTotals({
  totals,
  canSeePrices,
  canSeeCosts,
}: MonthlyTotalsProps) {
  return totals.map(({ currency, price, cost }) => (
    <FactList
      key={currency}
      facts={[
        {
          label: "Customer pays per month",
          value: canSeePrices && formatMoney(price, currency),
        },
        {
          label: "We pay per month",
          value: canSeeCosts && formatMoney(cost, currency),
        },
        {
          label: "Margin per month",
          value:
            canSeePrices && canSeeCosts && formatMoney(price - cost, currency),
        },
      ].filter((fact) => fact.value !== false)}
    />
  ));
}
