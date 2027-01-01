import { MapPin, X } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { StatusBadge } from "@/features/monitoring/status-badge";
import type { DashboardSite } from "@/lib/api/generated";
import { formatMs } from "@/lib/format/measurements";

import { linkName } from "./link-name";
import { RecordLink } from "./record-link";
import { siteState } from "./site-state";

interface SiteCardProps {
  site: DashboardSite;
  /** Whether the map only knows its city. */
  isApproximate: boolean;
  onClose: () => void;
}

/** A chosen site with its links. */
export function SiteCard({ site, isApproximate, onClose }: SiteCardProps) {
  const state = siteState(site);
  const address = [site.address, site.city, site.region_name]
    .filter(Boolean)
    .join(", ");
  return (
    <article className="bg-well rounded-control flex flex-col gap-3 p-4">
      <header className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <h3 className="text-base">
            <RecordLink path={`/locations/${site.id}`}>{site.name}</RecordLink>
          </h3>
          <p className="text-ink-muted text-sm">{address || site.code}</p>
        </div>
        <Button look="quiet" aria-label="Close" onClick={onClose}>
          <X size={18} aria-hidden />
        </Button>
      </header>
      <span>
        <Badge tone={state.tone}>{state.label}</Badge>
      </span>
      {site.links.length === 0 && <p>No links here yet.</p>}
      <ul className="flex flex-col gap-2">
        {site.links.map((link) => (
          <li key={link.id} className="flex items-center justify-between gap-3">
            <span className="min-w-0">
              <RecordLink path={`/links/${link.id}/monitoring`}>
                {linkName(link)}
              </RecordLink>
              <span className="text-ink-muted block text-sm">
                {[
                  link.download_mbps && `${link.download_mbps} Mbps`,
                  link.avg_ms && formatMs(link.avg_ms),
                ]
                  .filter(Boolean)
                  .join(", ") || link.code}
              </span>
            </span>
            <StatusBadge status={link.status} />
          </li>
        ))}
      </ul>
      {isApproximate && (
        <p className="text-ink-muted flex gap-2 text-sm">
          <MapPin size={16} aria-hidden className="mt-0.5 shrink-0" />
          Shown in the middle of its city, as its exact position is not known.
        </p>
      )}
    </article>
  );
}
