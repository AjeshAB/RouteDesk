"use client";

import { Ellipsis, Trash2 } from "lucide-react";
import { useState } from "react";

import { buttonLook } from "./button";
import { DeleteDialog, type Deletion } from "./delete-dialog";
import { Menu, type MenuItem } from "./menu";

interface MoreMenuProps {
  /** Names the button for screen readers, such as "More for this link". */
  label: string;
  items?: MenuItem[];
  /** Adds "Delete", which asks first. Leave out for people who may not. */
  deletion?: Deletion | false;
}

/** What is rarely done to a record, out of the way behind one button. */
export function MoreMenu({ label, items = [], deletion }: MoreMenuProps) {
  const [isAsking, setIsAsking] = useState(false);
  const all: MenuItem[] = [...items];
  if (deletion) {
    all.push({
      label: `Delete ${deletion.noun}`,
      icon: Trash2,
      isDanger: true,
      startsGroup: items.length > 0,
      onSelect: () => {
        deletion.removal.reset();
        setIsAsking(true);
      },
    });
  }
  if (all.length === 0) return null;
  return (
    <>
      <Menu
        label={label}
        align="end"
        items={all}
        className={buttonLook("secondary", "px-3")}
      >
        <Ellipsis size={18} aria-hidden />
      </Menu>
      {deletion && isAsking && (
        <DeleteDialog {...deletion} onClose={() => setIsAsking(false)} />
      )}
    </>
  );
}
