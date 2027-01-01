/** Reads a number input. An empty one holds no number. */
export function toNumber(text: string): number | null {
  return text.trim() === "" ? null : Number(text);
}
