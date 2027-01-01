import { segments, type ChartPoint } from "./segments";

interface ChartMarksProps {
  look: "line" | "columns";
  points: ChartPoint[];
  /** Milliseconds that each point covers. */
  step: number;
  x: (point: ChartPoint) => number;
  y: (value: number) => number;
  columnWidth: number;
}

/** What a chart draws for its values: a line with a band, or columns. */
export function ChartMarks({
  look,
  points,
  step,
  x,
  y,
  columnWidth,
}: ChartMarksProps) {
  if (look === "columns") {
    const width = Math.min(24, columnWidth);
    return points.map((point) =>
      point.value ? (
        <rect
          key={point.at}
          x={x(point) - width / 2}
          y={y(point.value)}
          width={width}
          height={y(0) - y(point.value)}
          rx={Math.min(3, width / 3)}
          className="fill-brand"
        />
      ) : null,
    );
  }
  return segments(points, step).map((piece) => {
    const [first] = piece;
    if (!first) return null;
    const line = piece.map((point) => `${x(point)},${y(point.value ?? 0)}`);
    const ranged = piece.filter(({ range }) => range);
    const edge = (side: 0 | 1) =>
      ranged.map((point) => `${x(point)},${y(point.range?.[side] ?? 0)}`);
    return (
      <g key={first.at}>
        {ranged.length > 1 && (
          <polygon
            points={[...edge(1), ...edge(0).reverse()].join(" ")}
            className="fill-brand opacity-15"
          />
        )}
        {piece.length > 1 ? (
          <polyline
            points={line.join(" ")}
            fill="none"
            strokeWidth={2}
            strokeLinejoin="round"
            strokeLinecap="round"
            className="stroke-brand"
          />
        ) : (
          <circle
            cx={x(first)}
            cy={y(first.value ?? 0)}
            r={2}
            className="fill-brand"
          />
        )}
      </g>
    );
  });
}
