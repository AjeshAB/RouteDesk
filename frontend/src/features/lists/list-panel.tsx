"use client";

import { Pencil, Plus } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";
import type { ListKey, ListOption } from "@/lib/api/generated";

import { LIST_NAMES } from "./list-names";
import { ListOptionDialog } from "./list-option-dialog";

/** One editable list. */
export function ListPanel({
  list,
  options,
}: {
  list: ListKey;
  options: ListOption[];
}) {
  const canEdit = useCan("settings.edit");
  const [editing, setEditing] = useState<ListOption | "new" | null>(null);
  const { title, description } = LIST_NAMES[list];
  const lastPosition = Math.max(0, ...options.map((item) => item.position));
  return (
    <Panel
      title={title}
      description={description}
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add<span className="sr-only"> to {title}</span>
          </Button>
        )
      }
    >
      <ul>
        {options.map((option) => (
          <li
            key={option.id}
            className="border-line flex min-h-12 flex-wrap items-center gap-2 border-t"
          >
            <span className="flex-1">{option.label}</span>
            {option.is_single && <Badge tone="info">One per location</Badge>}
            {!option.is_active && <Badge>Hidden</Badge>}
            {canEdit && (
              <Button
                icon={Pencil}
                look="quiet"
                aria-label={`Edit ${option.label}`}
                onClick={() => setEditing(option)}
              >
                Edit
              </Button>
            )}
          </li>
        ))}
      </ul>
      {editing && (
        <ListOptionDialog
          list={list}
          option={editing === "new" ? undefined : editing}
          nextPosition={lastPosition + 1}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
