/** One point of a chart. */
export interface ChartPoint {
  /** Start of the time it covers, in milliseconds. */
  at: number;
  /** Empty if there is nothing to show. */
  value: number | null;
  /** Lowest and highest value around it, drawn as a band. */
  range?: [number, number];
}

/**
 * Splits points into pieces that can be drawn without a break. A line across a
 * time without data would claim something nobody measured.
 */
export function segments(points: ChartPoint[], step: number): ChartPoint[][] {
  const pieces: ChartPoint[][] = [];
  let last: ChartPoint | undefined;
  for (const point of points) {
    if (point.value === null) {
      last = undefined;
      continue;
    }
    if (last && point.at - last.at <= step * 1.5) pieces.at(-1)?.push(point);
    else pieces.push([point]);
    last = point;
  }
  return pieces;
}
