import { TrendingDown, TrendingUp, Check, type LucideIcon } from "lucide-react";

import type {
  DashboardLink,
  DashboardSite,
  Insight,
  Outlook,
} from "@/lib/api/generated";

import { describeInsight } from "./describe-insight";
import { linkName } from "./link-name";
import { RecordLink } from "./record-link";

const ICONS: Record<Outlook, { icon: LucideIcon; className: string }> = {
  at_risk: { icon: TrendingDown, className: "bg-bad-soft text-bad" },
  improving: { icon: TrendingUp, className: "bg-good-soft text-good" },
  steady: { icon: Check, className: "bg-good-soft text-good" },
};

interface InsightRowProps {
  insight: Insight;
  site: DashboardSite;
  link: DashboardLink;
}

/** What to expect from one link, and why. */
export function InsightRow({ insight, site, link }: InsightRowProps) {
  const { icon: Icon, className } = ICONS[insight.outlook];
  const { title, text } = describeInsight(insight);
  return (
    <li className="border-line flex gap-3 border-b py-3 last:border-0">
      <span
        aria-hidden
        className={`grid size-9 shrink-0 place-items-center rounded-full ${className}`}
      >
        <Icon size={18} />
      </span>
      <div className="min-w-0">
        <strong>{title}</strong>
        <p className="text-sm">
          <RecordLink path={`/links/${link.id}/monitoring`}>
            {linkName(link)}
          </RecordLink>{" "}
          at {site.name}
        </p>
        <p className="text-ink-muted text-sm">{text}</p>
      </div>
    </li>
  );
}
