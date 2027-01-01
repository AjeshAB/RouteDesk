import type { Point } from "./group-markers";

/** Rough size of a name in pixels. */
const LETTER = 6.5;
const HEIGHT = 18;

/**
 * Chooses names that fit on the map without covering each other or a marker. The
 * first ones take precedence.
 */
export function pickLabels<Item>(
  items: { item: Item; text: string; at: Point }[],
  markers: Point[],
  most: number,
): Item[] {
  const taken = markers.map(({ x, y }) => ({ x, y, half: 16, tall: 32 }));
  const picked: Item[] = [];
  for (const { item, text, at } of items) {
    if (picked.length === most) break;
    const half = (text.length * LETTER) / 2;
    const isFree = taken.every(
      (box) =>
        Math.abs(box.x - at.x) > box.half + half ||
        Math.abs(box.y - at.y) > (box.tall + HEIGHT) / 2,
    );
    if (!isFree) continue;
    taken.push({ ...at, half, tall: HEIGHT });
    picked.push(item);
  }
  return picked;
}
