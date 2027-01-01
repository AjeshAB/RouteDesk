import type { Situation } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatPercent } from "@/lib/format/percent";

import type { RateSet } from "./rate-sets";
import { SITUATIONS } from "./situations";

/** One set of rates: which taxes apply when. */
export function RateSetView({ set }: { set: RateSet }) {
  return (
    <div>
      <p className="text-ink-muted text-sm">From {formatDate(set.validFrom)}</p>
      <ul>
        {(Object.keys(SITUATIONS) as Situation[]).map((situation) => {
          const rates = set.rates.filter(
            (rate) => rate.situation === situation,
          );
          return (
            <li key={situation} className="flex justify-between gap-3">
              <span>{SITUATIONS[situation]}</span>
              <span className="text-right font-medium">
                {rates
                  .map((rate) => `${rate.name} ${formatPercent(rate.rate_bp)}`)
                  .join(" + ") || "No tax"}
              </span>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
