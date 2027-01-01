import { Panel } from "@/components/ui/panel";
import type { HourOfDay } from "@/lib/api/generated";
import { formatLoss, formatMs } from "@/lib/format/measurements";

/** Average latency for each hour of the day, which shows when a link is busy. */
export function HoursPanel({
  hours,
  timeZone,
}: {
  hours: HourOfDay[];
  timeZone: string;
}) {
  const highest = Math.max(1, ...hours.map(({ avg_ms }) => avg_ms ?? 0));
  const slowest = hours.find(({ avg_ms }) => avg_ms === highest);
  return (
    <Panel
      title="Busiest hours"
      description={`Average latency by hour of the day, in the time of ${timeZone.replace("_", " ")}.`}
    >
      {/* Goes sideways on a phone, so that each hour stays readable. */}
      <div className="overflow-x-auto">
        <ol className="flex h-44 min-w-[36rem] items-end gap-0.5">
          {Array.from({ length: 24 }, (_, hour) => {
            const found = hours.find((item) => item.hour === hour);
            const value = found?.avg_ms ?? null;
            const text =
              value === null
                ? "no answer"
                : `${formatMs(value)}, ${formatLoss(found?.loss_percent)} lost`;
            return (
              <li
                key={hour}
                tabIndex={0}
                title={`${hour}:00 to ${hour}:59: ${text}`}
                aria-label={`${hour}:00 to ${hour}:59: ${text}`}
                className="group flex h-full flex-1 flex-col items-center justify-end"
              >
                <span
                  className={`text-ink-soft text-xs whitespace-nowrap ${
                    found === slowest && value !== null
                      ? ""
                      : "invisible group-hover:visible group-focus:visible"
                  }`}
                >
                  {value !== null && Math.round(value)}
                </span>
                <span
                  className="bg-brand group-hover:bg-brand-dark w-full max-w-6 rounded-t"
                  style={{ height: `${((value ?? 0) / highest) * 75}%` }}
                />
                <span className="text-ink-muted border-line mt-px w-full border-t pt-1 text-center text-xs">
                  {hour % 3 === 0 ? hour : "\u00a0"}
                </span>
              </li>
            );
          })}
        </ol>
      </div>
    </Panel>
  );
}
