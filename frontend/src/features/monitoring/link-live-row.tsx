"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";
import { formatDateTime } from "@/lib/format/date-time";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { ChecksBar } from "./checks-bar";
import { PingButton } from "./ping-button";
import { StatusBadge } from "./status-badge";
import { useMonitoredLinks } from "./use-monitored-links";

interface LinkLiveRowProps {
  linkId: string;
  locationId: string;
  /** Names the link in the ping window. */
  code: string;
}

/** Live status and latest checks of one link, in a single row. */
export function LinkLiveRow(props: LinkLiveRowProps) {
  return useCan("monitoring.view") ? <Row {...props} /> : null;
}

function Row({ linkId, locationId, code }: LinkLiveRowProps) {
  // All links of the location at once, so that its cards share one request.
  const links = useMonitoredLinks({ location_id: locationId, page_size: 100 });
  const link = links.data?.items.find((item) => item.link_id === linkId);
  const last = link?.recent.at(-1);
  if (!link) return <ErrorAlert error={links.error} />;
  return (
    <div className="bg-well flex flex-wrap items-center gap-x-5 gap-y-2 rounded-xl px-3 py-2">
      <StatusBadge status={link.status} />
      {link.status_since && link.status !== "unmonitored" && (
        <span className="text-ink-muted text-sm">
          since {formatDateTime(link.status_since)}
        </span>
      )}
      {last && (
        <>
          {typeof last.avg_ms === "number" && (
            <span>{formatMs(last.avg_ms)} latency</span>
          )}
          <span>{formatLoss(last.loss_percent)} loss</span>
          <ChecksBar checks={link.recent} />
        </>
      )}
      {link.address && (
        <span className="ml-auto">
          <PingButton linkId={linkId} name={code} isCompact />
        </span>
      )}
    </div>
  );
}
