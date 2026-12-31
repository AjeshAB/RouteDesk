import type { ModuleResponse, Portal } from "@/lib/api/generated";

/**
 * The rules behind the permission editor, apart from its looks.
 *
 * Selections are never changed in place: every function returns a new set.
 */
export type Selection = ReadonlySet<string>;

/** The modules a role of this portal can use, with only the actions that apply. */
export function modulesForPortal(
  modules: ModuleResponse[],
  portal: Portal,
): ModuleResponse[] {
  return modules
    .map((module) => ({
      ...module,
      actions: module.actions.filter(
        (action) => action.audience === "both" || action.audience === portal,
      ),
    }))
    .filter((module) => module.actions.length > 0);
}

/**
 * Ticks or unticks one action.
 *
 * Every action needs "view", so ticking one ticks "view" too, and unticking
 * "view" clears the module.
 */
export function toggleAction(
  selection: Selection,
  module: ModuleResponse,
  permission: string,
  isOn: boolean,
): Selection {
  const next = new Set(selection);
  const view = module.actions[0]?.permission;
  if (isOn) {
    next.add(permission);
    if (view) next.add(view);
  } else if (permission === view) {
    module.actions.forEach((action) => next.delete(action.permission));
  } else {
    next.delete(permission);
  }
  return next;
}

/** Ticks or unticks everything in the given modules that `canGrant` allows. */
export function toggleModules(
  selection: Selection,
  modules: ModuleResponse[],
  isOn: boolean,
  canGrant: (permission: string) => boolean,
): Selection {
  const next = new Set(selection);
  for (const { permission } of modules.flatMap((module) => module.actions)) {
    if (!canGrant(permission)) continue;
    if (isOn) next.add(permission);
    else next.delete(permission);
  }
  return next;
}

/** Whether all, some or none of a module is ticked. */
export function moduleState(
  selection: Selection,
  module: ModuleResponse,
): "all" | "some" | "none" {
  const count = module.actions.filter((action) =>
    selection.has(action.permission),
  ).length;
  if (count === 0) return "none";
  return count === module.actions.length ? "all" : "some";
}
