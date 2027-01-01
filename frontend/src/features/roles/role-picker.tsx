"use client";

import { Checkbox } from "@/components/ui/checkbox";
import type { Portal, RoleResponse } from "@/lib/api/generated";

const PORTALS: { key: Portal; label: string }[] = [
  { key: "operations", label: "Operations roles" },
  { key: "customer", label: "Customer roles" },
];

interface RolePickerProps {
  roles: RoleResponse[];
  selectedIds: string[];
  isDisabled?: boolean;
  onChange: (ids: string[]) => void;
}

/**
 * Tick boxes for choosing roles. Roles of one portal at a time, because a login
 * opens exactly one portal.
 */
export function RolePicker({
  roles,
  selectedIds,
  isDisabled = false,
  onChange,
}: RolePickerProps) {
  const portal = roles.find((role) => selectedIds.includes(role.id))?.portal;
  return (
    <div className="grid gap-4 xl:grid-cols-[3fr_1fr]">
      {PORTALS.map(({ key, label }) => (
        <fieldset key={key}>
          <legend className="text-ink-muted mb-1 text-sm font-semibold">
            {label}
          </legend>
          <div
            className={
              key === "operations"
                ? "grid gap-x-4 sm:grid-cols-2 xl:grid-cols-3"
                : undefined
            }
          >
            {roles
              .filter((role) => role.portal === key)
              .map((role) => (
                <Checkbox
                  key={role.id}
                  label={role.name}
                  description={role.description}
                  isChecked={selectedIds.includes(role.id)}
                  isDisabled={
                    isDisabled || (portal !== undefined && portal !== key)
                  }
                  onChange={(isOn) =>
                    onChange(
                      isOn
                        ? [...selectedIds, role.id]
                        : selectedIds.filter((id) => id !== role.id),
                    )
                  }
                />
              ))}
          </div>
        </fieldset>
      ))}
    </div>
  );
}
