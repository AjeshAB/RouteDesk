import type { TrailStep } from "@/components/ui/trail";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";

/** Names the project above a location or link. Customers have no page for it. */
export function useProjectStep(): (place: {
  project_id: string;
  project_name: string;
}) => TrailStep {
  const isStaff = useCurrentUser().portal === "operations";
  const canOpen = useCan("projects.view") && isStaff;
  return ({ project_id, project_name }) => ({
    label: project_name,
    href: canOpen ? `/operations/projects/${project_id}` : undefined,
  });
}
