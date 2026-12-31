/** Joins a number and a noun: "1 user", "3 users". */
export function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}
