import type { InvoiceLine } from "@/lib/api/generated";

/** One tax added up over an invoice. */
export interface TaxTotal {
  name: string;
  rate_bp: number;
  amount: number;
}

/** Adds up each tax of an invoice, in the order they first appear. */
export function taxTotals(lines: Pick<InvoiceLine, "taxes">[]): TaxTotal[] {
  const totals = new Map<string, TaxTotal>();
  for (const tax of lines.flatMap((line) => line.taxes)) {
    const key = `${tax.name} ${tax.rate_bp}`;
    const amount = (totals.get(key)?.amount ?? 0) + tax.amount;
    totals.set(key, { name: tax.name, rate_bp: tax.rate_bp, amount });
  }
  return [...totals.values()];
}
