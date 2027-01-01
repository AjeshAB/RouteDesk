import type { Cycle, CycleUnit } from "@/lib/api/generated";

/** Writes a length of time: "month", "3 months", "year". */
function describeSpan(count: number, unit: CycleUnit): string {
  if (unit === "month" && count === 12) return "year";
  return count === 1 ? unit : `${count} ${unit}s`;
}

/** Says what a price covers, such as "per month". Empty for a one-off price. */
export function describePricePeriod({ unit, price_every }: Cycle): string {
  return unit === "once" ? "" : `per ${describeSpan(price_every, unit)}`;
}

/** Says when a charge is invoiced, such as "Every 3 months, in advance". */
export function describeCycle({ unit, bill_every, timing }: Cycle): string {
  if (unit === "once") return "Once";
  const when = timing === "advance" ? "in advance" : "afterwards";
  return `Every ${describeSpan(bill_every, unit)}, ${when}`;
}
