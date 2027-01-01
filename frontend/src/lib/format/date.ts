const dateOnly = new Intl.DateTimeFormat("en-IN", {
  dateStyle: "medium",
  timeZone: "UTC",
});

/** Formats a calendar day such as "2027-01-01" as "1 Jan 2027", in any time zone. */
export function formatDate(value: string): string {
  return dateOnly.format(new Date(`${value}T00:00:00Z`));
}

/** Today where the reader is, as "2027-01-01". */
export function today(): string {
  const now = new Date();
  const local = new Date(now.getTime() - now.getTimezoneOffset() * 60_000);
  return local.toISOString().slice(0, 10);
}
