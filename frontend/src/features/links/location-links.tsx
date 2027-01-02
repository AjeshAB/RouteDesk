"use client";

import { Plus } from "lucide-react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { ButtonLink } from "@/components/ui/button";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";

import { LinkCard } from "./link-card";
import { useLinks } from "./use-links";

/** The ISP links at one location, each with its main details. */
export function LocationLinks({ locationId }: { locationId: string }) {
  const canAdd = useCan("links.create");
  const links = useLinks({ location_id: locationId, page_size: 100 });
  const addButton = canAdd && (
    <ButtonLink
      icon={Plus}
      href={`/operations/links/new?location=${locationId}`}
    >
      Add link
    </ButtonLink>
  );
  if (!links.data) {
    return links.error ? <ErrorAlert error={links.error} /> : <Loading />;
  }
  if (links.data.items.length === 0) {
    return (
      <Panel title="ISP links" actions={addButton}>
        <p className="text-ink-muted">No links yet.</p>
      </Panel>
    );
  }
  return (
    <>
      {addButton && <div className="flex justify-end">{addButton}</div>}
      {links.data.items.map((link) => (
        <LinkCard key={link.id} link={link} />
      ))}
    </>
  );
}
