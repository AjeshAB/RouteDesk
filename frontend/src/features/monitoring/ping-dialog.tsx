"use client";

import { RotateCw, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FactList } from "@/components/ui/fact-list";
import { formatLoss, formatMs } from "@/lib/format/measurements";

import { RoundTrips } from "./round-trips";
import { usePingLink } from "./use-ping-link";

/** Pings a link as soon as it opens, and shows every answer. */
export function PingDialog({
  linkId,
  name,
  onClose,
}: {
  linkId: string;
  name: string;
  onClose: () => void;
}) {
  const ping = usePingLink(linkId);
  const result = ping.isFetching ? undefined : ping.data;
  return (
    <Dialog title={`Ping ${name}`} onClose={onClose}>
      <div className="flex flex-col gap-4">
        {ping.isFetching && (
          <p role="status" className="text-ink-muted">
            Sending 10 pings. This takes about 5 seconds…
          </p>
        )}
        {!ping.isFetching && <ErrorAlert error={ping.error} />}
        {result && (
          <>
            <FactList
              facts={[
                { label: "Address", value: result.address },
                {
                  label: "Answered",
                  value: `${result.received} of ${result.sent}`,
                },
                {
                  label: "Packet loss",
                  value: formatLoss(result.loss_percent),
                },
                { label: "Fastest", value: formatMs(result.min_ms) },
                { label: "Average", value: formatMs(result.avg_ms) },
                { label: "Slowest", value: formatMs(result.max_ms) },
              ]}
            />
            <div>
              <p className="text-ink-muted mb-1 text-sm">Each ping, in ms</p>
              <RoundTrips times={result.round_trips} />
            </div>
            <p className="text-ink-muted text-sm">
              This is a test. It does not count for the uptime.
            </p>
          </>
        )}
        <div className="flex justify-end gap-2">
          <Button icon={X} onClick={onClose}>
            Close
          </Button>
          <Button
            icon={RotateCw}
            look="primary"
            isBusy={ping.isFetching}
            onClick={() => void ping.refetch()}
          >
            Ping again
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
