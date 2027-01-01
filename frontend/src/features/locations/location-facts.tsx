"use client";

import { FactList } from "@/components/ui/fact-list";
import { Panel } from "@/components/ui/panel";
import { TextLink } from "@/components/ui/text-link";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { Location } from "@/lib/api/generated";

/** What and where a location is. */
export function LocationFacts({ location }: { location: Location }) {
  const isStaff = useCurrentUser().portal === "operations";
  const canOpenProject = useCan("projects.view") && isStaff;
  const hasPosition =
    typeof location.latitude === "number" &&
    typeof location.longitude === "number";
  const position = `${location.latitude},${location.longitude}`;
  return (
    <Panel title="Location">
      <FactList
        facts={[
          {
            label: "Project",
            value: canOpenProject ? (
              <TextLink href={`/operations/projects/${location.project_id}`}>
                {location.project_name}
              </TextLink>
            ) : (
              location.project_name
            ),
          },
          { label: "Type", value: location.type_name },
          { label: "Product", value: location.product_name },
          { label: "Billing profile", value: location.billing_profile_name },
          {
            label: "Address",
            value: [
              location.address,
              [location.city, location.postal_code].filter(Boolean).join(" "),
              location.region_name,
            ]
              .filter(Boolean)
              .join("\n"),
          },
          {
            label: "Position",
            value: hasPosition && (
              <a
                href={`https://www.google.com/maps/search/?api=1&query=${position}`}
                target="_blank"
                rel="noreferrer"
                className="text-brand font-semibold underline-offset-4 hover:underline"
              >
                Open in Google Maps
              </a>
            ),
          },
        ]}
      />
    </Panel>
  );
}
