"use client";

import { Settings } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan } from "@/features/auth/current-user-provider";
import { MonitorDialog } from "@/features/monitoring/monitor-dialog";
import { useLinkMonitoring } from "@/features/monitoring/use-link-monitoring";

/** Opens the monitoring settings of a link, for people who may change them. */
export function WallMonitorButton({ linkId }: { linkId: string }) {
  const [isOpen, setIsOpen] = useState(false);
  if (!useCan("monitoring.toggle")) return null;
  return (
    <>
      <Button icon={Settings} size="small" onClick={() => setIsOpen(true)}>
        Settings
      </Button>
      {isOpen && (
        <LoadedMonitorDialog linkId={linkId} onClose={() => setIsOpen(false)} />
      )}
    </>
  );
}

/** Loads what is set for the link before the window can show it. */
function LoadedMonitorDialog({
  linkId,
  onClose,
}: {
  linkId: string;
  onClose: () => void;
}) {
  const monitoring = useLinkMonitoring(linkId);
  if (monitoring.error) return <ErrorAlert error={monitoring.error} />;
  if (!monitoring.data) return null;
  return (
    <MonitorDialog
      linkId={linkId}
      settings={monitoring.data.settings}
      onClose={onClose}
    />
  );
}
