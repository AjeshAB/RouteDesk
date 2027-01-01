/**
 * Formats an amount that is stored in hundredths, such as paise: 1003000 in INR
 * is "₹10,030.00".
 */
export function formatMoney(amount: number, currency: string): string {
  return new Intl.NumberFormat("en-IN", {
    style: "currency",
    currency,
  }).format(amount / 100);
}

/** Writes an amount in hundredths the way people type it: 200050 is "2000.50". */
export function moneyToText(amount: number | null | undefined): string {
  if (amount === null || amount === undefined) return "";
  return (amount / 100).toFixed(2).replace(/\.00$/, "");
}

/**
 * Reads what someone typed as an amount in hundredths. Returns null if it is not
 * an amount.
 */
export function textToMoney(text: string): number | null {
  const plain = text.replaceAll(",", "").trim();
  return /^\d+(\.\d{1,2})?$/.test(plain)
    ? Math.round(Number(plain) * 100)
    : null;
}
