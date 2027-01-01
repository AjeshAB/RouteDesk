import type { TrailStep } from "@/components/ui/trail";
import { useCan } from "@/features/auth/current-user-provider";
import { usePortalPath } from "@/features/auth/use-portal-path";
import { useProjectStep } from "@/features/projects/use-project-step";
import type { Link } from "@/lib/api/generated";

/** The project and the location above a link. */
export function useLinkTrail(): (link: Link) => TrailStep[] {
  const portalPath = usePortalPath();
  const projectStep = useProjectStep();
  const canOpenLocation = useCan("locations.view");
  return (link) => [
    projectStep(link),
    {
      label: link.location_name,
      href: canOpenLocation
        ? portalPath(`/locations/${link.location_id}`)
        : undefined,
    },
  ];
}
