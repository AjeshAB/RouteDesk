import type { CSSProperties } from "react";
import { Search } from "lucide-react";

/** The search box, typing an IP address and finding the link and its ticket. */
export function SearchPreview() {
  return (
    <div className="border-line bg-panel flex h-full flex-col gap-2 rounded-2xl border p-3">
      <div className="border-brand flex items-center gap-2 rounded-[10px] border px-2.5 py-2 text-[13px]">
        <Search size={14} />
        <span
          className="site-type font-code border-brand inline-block w-[10ch] overflow-hidden border-r-2 whitespace-nowrap"
          style={{ "--site-letters": 10 } as CSSProperties}
        >
          10.24.8.17
        </span>
        <span className="text-ink-muted ml-auto text-[11px]">Ctrl K</span>
      </div>
      <div className="bg-brand-soft text-brand-dark rounded-lg px-2.5 py-1.5 text-xs font-semibold">
        Link · Branch 014, primary
      </div>
      <div className="text-ink-muted px-2.5 py-1.5 text-xs">
        Ticket · Slow speed at Branch 014
      </div>
    </div>
  );
}
