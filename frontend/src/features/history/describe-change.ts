import { formatPercent } from "@/lib/format/percent";

/** One field that changed, ready to read. */
export interface FieldChange {
  label: string;
  /** Old value. Empty if there was none. */
  from: string;
  to: string;
}

const ACTIONS: Record<string, string> = {
  created: "Added",
  updated: "Changed",
  deleted: "Removed",
  password_changed: "Password changed",
  password_revealed: "Password viewed",
  two_factor_enabled: "Two-step sign-in turned on",
  two_factor_disabled: "Two-step sign-in turned off",
  two_factor_reset: "Two-step sign-in reset",
  backup_codes_replaced: "New backup codes",
};

/** Says what happened, such as "Changed". */
export function describeAction(action: string): string {
  return ACTIONS[action] ?? action;
}

/** Fields that hold an amount in hundredths of the currency. */
const AMOUNTS = new Set([
  "amount",
  "withheld",
  "refunded",
  "net",
  "tax",
  "total",
  "paid",
  "credited",
  "open",
]);

/** Writes an old or new value. */
function describeValue(key: string, value: unknown): string {
  if (value === null || value === undefined) return "";
  if (typeof value === "number") {
    if (AMOUNTS.has(key)) return (value / 100).toFixed(2);
    if (key.endsWith("_bp")) return formatPercent(value);
  }
  if (typeof value === "boolean") return value ? "yes" : "no";
  if (Array.isArray(value)) return value.join(", ");
  const text = String(value);
  // Stored choices such as "bank_transfer".
  return /^[a-z]+(_[a-z]+)+$/.test(text) ? text.replaceAll("_", " ") : text;
}

/** Turns `live_on` into "Live on", for fields that are not in the catalogue. */
function humanise(key: string): string {
  const words = key
    .replace(/_(name|bp)$/, "")
    .replaceAll("_", " ")
    .replace(/\bisp\b/, "ISP")
    .replace(/\bid\b/, "ID")
    .replace(/ mbps$/, " (Mbps)");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/**
 * Lists the fields in a line of the history.
 *
 * `labels` holds the names of optional details by key. A change to a part of
 * the record is stored as "Contact Asha: phone", and keeps its first half.
 */
export function describeChanges(
  changes: unknown,
  labels: Record<string, string>,
): FieldChange[] {
  if (typeof changes !== "object" || changes === null) return [];
  return Object.entries(changes).map(([name, change]) => {
    const split = name.lastIndexOf(": ");
    const owner = split < 0 ? "" : name.slice(0, split + 2);
    const key = split < 0 ? name : name.slice(split + 2);
    const { from, to } = change as { from?: unknown; to?: unknown };
    return {
      label: owner + (labels[key] ?? humanise(key)),
      from: describeValue(key, from),
      to: describeValue(key, to) || "removed",
    };
  });
}
