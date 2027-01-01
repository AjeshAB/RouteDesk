/** A point on the screen. */
export interface Point {
  x: number;
  y: number;
}

/**
 * Puts items that would cover each other on the screen into one group. The first
 * item of a group decides where it is, so that groups do not wander.
 */
export function groupMarkers<Item>(
  items: Item[],
  pointOf: (item: Item) => Point,
  distance: number,
): Item[][] {
  const groups: { at: Point; items: Item[] }[] = [];
  for (const item of items) {
    const point = pointOf(item);
    const near = groups.find(
      ({ at }) => Math.hypot(at.x - point.x, at.y - point.y) < distance,
    );
    if (near) near.items.push(item);
    else groups.push({ at: point, items: [item] });
  }
  return groups.map((group) => group.items);
}
