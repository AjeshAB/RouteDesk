"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCurrentUser } from "@/features/auth/current-user-provider";

import { useModules } from "./use-modules";

/** Lists what the signed-in person's roles let them do, module by module. */
export function AccessSummary() {
  const user = useCurrentUser();
  const modules = useModules();

  if (modules.isPending) return <Loading />;
  if (modules.isError) return <ErrorAlert error={modules.error} />;

  const held = modules.data
    .map((module) => ({
      ...module,
      actions: module.actions.filter((action) =>
        user.permissions.includes(action.permission),
      ),
    }))
    .filter((module) => module.actions.length > 0);

  return (
    <Panel
      title="Your access"
      description="What your roles allow. An administrator can change this."
    >
      <dl className="grid gap-x-8 gap-y-3 sm:grid-cols-2 xl:grid-cols-3">
        {held.map((module) => (
          <div key={module.key}>
            <dt className="font-semibold">{module.label}</dt>
            <dd className="text-ink-muted">
              {module.actions.map((action) => action.label).join(", ")}
            </dd>
          </div>
        ))}
      </dl>
    </Panel>
  );
}
