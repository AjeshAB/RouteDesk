"use client";

import { CheckCheck, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Fold } from "@/components/ui/fold";
import { Checkbox } from "@/components/ui/checkbox";
import type { ModuleGroup, ModuleResponse } from "@/lib/api/generated";

import {
  moduleState,
  toggleAction,
  toggleModules,
  type Selection,
} from "./permission-selection";

const GROUP_LABELS: Record<ModuleGroup, string> = {
  overview: "Overview",
  network: "Network",
  work: "Work",
  finance: "Finance",
  administration: "Administration",
};

interface PermissionMatrixProps {
  /** Modules of the role's portal, in display order. */
  modules: ModuleResponse[];
  selection: Selection;
  isReadOnly: boolean;
  /** Whether the person editing may give this permission to others. */
  canGrant: (permission: string) => boolean;
  onChange: (selection: Selection) => void;
}

/** Every module as a row, with a tick box for each thing that can be allowed. */
export function PermissionMatrix({
  modules,
  selection,
  isReadOnly,
  canGrant,
  onChange,
}: PermissionMatrixProps) {
  const groups = [...new Set(modules.map((module) => module.group))];
  const total = modules.flatMap((module) => module.actions).length;

  return (
    <div className="flex flex-col">
      <div className="flex flex-wrap items-center justify-between gap-3 pb-3">
        <p className="text-ink-muted" role="status">
          {selection.size} of {total} permissions selected
        </p>
        {!isReadOnly && (
          <div className="flex gap-2">
            <Button
              icon={CheckCheck}
              onClick={() =>
                onChange(toggleModules(selection, modules, true, canGrant))
              }
            >
              Select all
            </Button>
            <Button
              icon={X}
              onClick={() =>
                onChange(toggleModules(selection, modules, false, canGrant))
              }
            >
              Clear all
            </Button>
          </div>
        )}
      </div>

      {groups.map((group) => (
        <Fold
          key={group}
          className="border-line border-t"
          // Nobody reads 20 modules at once, so only the first group is open.
          isOpen={group === groups[0]}
          title={GROUP_LABELS[group]}
          note={describeSelection(
            selection,
            modules.filter((module) => module.group === group),
          )}
        >
          <div className="pb-4">
            <div className="divide-line rounded-control border-line divide-y border">
              {modules
                .filter((module) => module.group === group)
                .map((module) => {
                  const state = moduleState(selection, module);
                  return (
                    <fieldset
                      key={module.key}
                      className="grid gap-x-6 gap-y-1 px-4 py-3 md:grid-cols-[15rem_1fr]"
                    >
                      <legend className="sr-only">{module.label}</legend>
                      <Checkbox
                        label={
                          <span className="font-semibold">{module.label}</span>
                        }
                        description={module.description}
                        isChecked={state === "all"}
                        isPartlyChecked={state === "some"}
                        isDisabled={
                          isReadOnly ||
                          !module.actions.some((item) =>
                            canGrant(item.permission),
                          )
                        }
                        onChange={(isOn) =>
                          onChange(
                            toggleModules(selection, [module], isOn, canGrant),
                          )
                        }
                      />
                      <div className="grid gap-x-4 sm:grid-cols-2 xl:grid-cols-3">
                        {module.actions.map((action) => (
                          <Checkbox
                            key={action.permission}
                            label={action.label}
                            description={action.description}
                            isChecked={selection.has(action.permission)}
                            isDisabled={
                              isReadOnly || !canGrant(action.permission)
                            }
                            onChange={(isOn) =>
                              onChange(
                                toggleAction(
                                  selection,
                                  module,
                                  action.permission,
                                  isOn,
                                ),
                              )
                            }
                          />
                        ))}
                      </div>
                    </fieldset>
                  );
                })}
            </div>
          </div>
        </Fold>
      ))}
    </div>
  );
}

/** How much of a group is ticked, for its heading. */
function describeSelection(selection: Selection, modules: ModuleResponse[]) {
  const actions = modules.flatMap((module) => module.actions);
  const ticked = actions.filter((item) => selection.has(item.permission));
  return `${ticked.length} of ${actions.length}`;
}
