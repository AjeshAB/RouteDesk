"use client";

import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";

import { LiveLinks } from "./live-links";

/** Live status of the links at one location. */
export function LocationStatusPanel({ locationId }: { locationId: string }) {
  if (!useCan("monitoring.view")) return null;
  return (
    <Panel title="Live status">
      <LiveLinks
        query={{ location_id: locationId, page_size: 100 }}
        isOneLocation
      />
    </Panel>
  );
}
