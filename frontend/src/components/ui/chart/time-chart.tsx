"use client";

import { useState } from "react";

import { formatDateTime } from "@/lib/format/date-time";

import { ChartMarks } from "./chart-marks";
import { niceTop, tickLabel, timeTicks } from "./scale";
import type { ChartPoint } from "./segments";
import { useWidth } from "./use-width";

const HEIGHT = 200;
const PLOT = { top: 10, right: 8, bottom: 24, left: 56 };

interface TimeChartProps {
  /** Says what the chart shows, for screen readers. */
  label: string;
  points: ChartPoint[];
  /** Start and end of the time axis, in milliseconds. */
  from: number;
  to: number;
  /** Milliseconds that each point covers. */
  step: number;
  /** A line for levels, columns for what should be zero. */
  look: "line" | "columns";
  format: (value: number) => string;
  /** Highest value that is possible, such as 100%. */
  maximum?: number;
  /** A line across the chart, such as a limit. */
  limit?: { label: string; value: number };
  /** More to say about the point under the pointer. */
  describe?: (index: number) => string;
}

/**
 * One measure over time. Shows the values of the nearest point under the pointer,
 * or moves through them with the arrow keys.
 */
export function TimeChart(props: TimeChartProps) {
  const { points, from, to, step, format, limit } = props;
  const [ref, width] = useWidth<HTMLDivElement>();
  const [active, setActive] = useState<number | null>(null);
  const top = chartTop(props);
  const plotWidth = Math.max(0, width - PLOT.left - PLOT.right);
  const plotHeight = HEIGHT - PLOT.top - PLOT.bottom;
  const x = (at: number) =>
    PLOT.left + ((at - from) / (to - from || 1)) * plotWidth;
  const y = (value: number) =>
    PLOT.top + plotHeight * (1 - Math.min(value, top) / top);
  const middle = (point: ChartPoint) =>
    x(Math.min(to, Math.max(from, point.at + step / 2)));
  const current = active === null ? undefined : points[active];

  function pick(position: number) {
    const distances = points.map((point) => Math.abs(middle(point) - position));
    setActive(points.length ? distances.indexOf(Math.min(...distances)) : null);
  }

  return (
    <div ref={ref} className="relative min-w-0">
      <svg
        width="100%"
        height={HEIGHT}
        role="img"
        aria-label={props.label}
        tabIndex={0}
        onPointerMove={(event) =>
          pick(event.clientX - event.currentTarget.getBoundingClientRect().left)
        }
        onPointerLeave={() => setActive(null)}
        onBlur={() => setActive(null)}
        onKeyDown={(event) => {
          const move = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
          if (!move || points.length === 0) return;
          event.preventDefault();
          const next = (active ?? points.length) + move;
          setActive(Math.min(points.length - 1, Math.max(0, next)));
        }}
      >
        {[0, 0.5, 1].map((share) => (
          <g key={share}>
            <line
              x1={PLOT.left}
              x2={width - PLOT.right}
              y1={y(top * share)}
              y2={y(top * share)}
              className="stroke-line"
            />
            <text
              x={PLOT.left - 8}
              y={y(top * share) + 4}
              textAnchor="end"
              className="fill-ink-muted text-xs"
            >
              {format(top * share)}
            </text>
          </g>
        ))}
        {width > 0 &&
          timeTicks(from, to)
            // Labels at the very edge would be cut off.
            .filter((tick) => x(tick) < width - 24 && x(tick) > PLOT.left + 12)
            .filter((_, index) => width > 480 || index % 2 === 0)
            .map((tick) => (
              <text
                key={tick}
                x={x(tick)}
                y={HEIGHT - 6}
                textAnchor="middle"
                className="fill-ink-muted text-xs"
              >
                {tickLabel(tick, from, to)}
              </text>
            ))}
        {width > 0 && (
          <ChartMarks
            look={props.look}
            points={points}
            step={step}
            x={middle}
            y={y}
            columnWidth={Math.max(1, (step / (to - from)) * plotWidth - 1)}
          />
        )}
        {limit && limit.value <= top && (
          <g>
            <line
              x1={PLOT.left}
              x2={width - PLOT.right}
              y1={y(limit.value)}
              y2={y(limit.value)}
              strokeWidth={1.5}
              strokeDasharray="6 4"
              className="stroke-ink-muted"
            />
            <text
              x={width - PLOT.right}
              y={y(limit.value) - 5}
              textAnchor="end"
              strokeWidth={4}
              paintOrder="stroke"
              className="stroke-panel fill-ink-muted text-xs"
            >
              {limit.label} {format(limit.value)}
            </text>
          </g>
        )}
        {current && (
          <g>
            <line
              x1={middle(current)}
              x2={middle(current)}
              y1={PLOT.top}
              y2={HEIGHT - PLOT.bottom}
              className="stroke-line-strong"
            />
            {current.value !== null && props.look === "line" && (
              <circle
                cx={middle(current)}
                cy={y(current.value)}
                r={4}
                strokeWidth={2}
                className="fill-brand stroke-panel"
              />
            )}
          </g>
        )}
      </svg>
      {current && active !== null && (
        <div
          role="status"
          className="rounded-control border-line bg-panel pointer-events-none absolute top-0 border px-3 py-2 text-sm whitespace-nowrap shadow-sm"
          style={
            middle(current) > width / 2
              ? { right: width - middle(current) + 10 }
              : { left: middle(current) + 10 }
          }
        >
          <strong className="block">
            {current.value === null ? "No answer" : format(current.value)}
          </strong>
          {props.describe?.(active)}
          <span className="text-ink-muted block">
            {formatDateTime(new Date(current.at).toISOString())}
          </span>
        </div>
      )}
    </div>
  );
}

/**
 * Top of the value axis. It follows the values, not the band around them: a
 * single answer after 2 seconds would otherwise flatten a month of 10 ms.
 */
function chartTop({ points, maximum, limit }: TimeChartProps): number {
  const highest = Math.max(0, ...points.map(({ value }) => value ?? 0));
  const room = points.some(({ range }) => range) ? highest * 1.6 : highest;
  // A limit far above all values would flatten them as well.
  const withLimit =
    limit && limit.value <= highest * 3 ? Math.max(room, limit.value) : room;
  const top = niceTop(withLimit);
  return maximum === undefined ? top : Math.min(top, maximum);
}
