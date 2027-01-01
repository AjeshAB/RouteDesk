import type { ReactNode } from "react";

import { formatUptime } from "@/lib/format/measurements";

/** A link or site with what it is judged by. */
export interface RankedItem {
  id: string;
  name: ReactNode;
  /** Where it is, or how many links it has. */
  note: string;
  quality: number | null | undefined;
  uptime: number | null | undefined;
}

interface RankingListProps {
  title: string;
  items: RankedItem[];
  emptyMessage: string;
}

/** A few links or sites with their figures, in the given order. */
export function RankingList({ title, items, emptyMessage }: RankingListProps) {
  return (
    <div className="min-w-0">
      <h3 className="text-ink-muted mb-1 text-sm font-medium">{title}</h3>
      {items.length === 0 && <p className="py-2">{emptyMessage}</p>}
      <ol>
        {items.map((item) => (
          <li
            key={item.id}
            className="border-line flex items-start justify-between gap-3 border-b py-2.5 last:border-0"
          >
            <span className="min-w-0">
              {item.name}
              <span className="text-ink-muted block text-sm">{item.note}</span>
            </span>
            <span className="shrink-0 text-right">
              <strong className="block">{formatUptime(item.quality)}</strong>
              <span className="text-ink-muted block text-sm">
                up {formatUptime(item.uptime)}
              </span>
            </span>
          </li>
        ))}
      </ol>
    </div>
  );
}
