"use client";

import { Pencil, Plus } from "lucide-react";
import { useState, type ReactNode } from "react";

import { Badge } from "./badge";
import { Button } from "./button";
import { Panel } from "./panel";

/** What every entry of these lists has. */
interface Item {
  id: string;
  name: string;
  /** Where it stands, for entries that people number themselves. */
  position?: number;
  /** Leave out for entries that are deleted, not switched off. */
  is_active?: boolean;
}

/** What the form for one entry is given. */
export interface ItemDialogProps<Entry> {
  /** The entry to change. Leave out to add one. */
  item?: Entry;
  /** Where a new entry goes. */
  nextPosition: number;
  onClose: () => void;
}

interface SettingsListProps<Entry extends Item> {
  title: string;
  description: string;
  /** Shown while there is no entry. */
  emptyMessage?: string;
  items: Entry[];
  /** For lists that some people may only read. Everyone may change it if left out. */
  canChange?: (item: Entry | "new") => boolean;
  /** The entry as tickets show it, with what is special about it. */
  render: (item: Entry) => ReactNode;
  /** More buttons behind "Edit". */
  renderActions?: (item: Entry) => ReactNode;
  renderDialog: (props: ItemDialogProps<Entry>) => ReactNode;
}

/** One editable list, in which each entry opens in a window. */
export function SettingsList<Entry extends Item>({
  title,
  description,
  emptyMessage,
  items,
  canChange = () => true,
  render,
  renderActions,
  renderDialog,
}: SettingsListProps<Entry>) {
  const [editing, setEditing] = useState<Entry | "new" | null>(null);
  const lastPosition = Math.max(0, ...items.map((item) => item.position ?? 0));
  return (
    <Panel
      title={title}
      description={description}
      actions={
        canChange("new") && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add<span className="sr-only"> to {title}</span>
          </Button>
        )
      }
    >
      {items.length === 0 && emptyMessage && (
        <p className="text-ink-muted">{emptyMessage}</p>
      )}
      <ul>
        {items.map((item) => (
          <li
            key={item.id}
            className="border-line flex min-h-12 flex-wrap items-center gap-2 border-t py-1"
          >
            <div className="min-w-48 flex-1">{render(item)}</div>
            {item.is_active === false && <Badge>Switched off</Badge>}
            {canChange(item) && (
              <Button
                icon={Pencil}
                look="quiet"
                aria-label={`Edit ${item.name}`}
                onClick={() => setEditing(item)}
              >
                Edit
              </Button>
            )}
            {renderActions?.(item)}
          </li>
        ))}
      </ul>
      {editing &&
        renderDialog({
          item: editing === "new" ? undefined : editing,
          nextPosition: lastPosition + 1,
          onClose: () => setEditing(null),
        })}
    </Panel>
  );
}
