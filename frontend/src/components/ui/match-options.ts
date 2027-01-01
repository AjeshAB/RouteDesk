import type { SelectOption } from "./select-option";

/** The entries whose name has every typed word in it, in their old order. */
export function matchOptions(
  options: SelectOption[],
  search: string,
): SelectOption[] {
  const words = search.toLowerCase().split(/\s+/).filter(Boolean);
  return options.filter(({ label }) => {
    const name = label.toLowerCase();
    return words.every((word) => name.includes(word));
  });
}

/**
 * Place of the next entry that starts with a letter, as in the drop-down lists
 * of browsers. Starts again at the top, and stays if nothing fits.
 */
export function nextByLetter(
  options: SelectOption[],
  letter: string,
  current: number,
): number {
  const order = options.map((_, step) => (current + 1 + step) % options.length);
  const found = order.find((index) =>
    options[index]?.label.toLowerCase().startsWith(letter.toLowerCase()),
  );
  return found ?? current;
}
