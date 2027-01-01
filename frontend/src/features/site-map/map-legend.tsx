import { STATUS_ORDER } from "@/features/monitoring/statuses";

import { MARKER_LOOKS } from "./marker-looks";
import type { PlacedSite } from "./place-sites";

/** Explains the markers that are on the map. */
export function MapLegend({ sites }: { sites: PlacedSite[] }) {
  const shown = STATUS_ORDER.filter((status) =>
    sites.some(({ site }) => site.status === status),
  );
  return (
    <ul
      aria-label="Markers"
      className="text-ink-soft flex flex-wrap gap-x-5 gap-y-1 text-sm"
    >
      {shown.map((status) => {
        const { label, sign, className } = MARKER_LOOKS[status];
        return (
          <li key={status} className="flex items-center gap-2">
            <span
              aria-hidden
              className={`grid size-5 place-items-center rounded-full text-xs font-bold ${className}`}
            >
              {sign}
            </span>
            {label}
          </li>
        );
      })}
    </ul>
  );
}
