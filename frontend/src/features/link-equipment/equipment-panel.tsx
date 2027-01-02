"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { Equipment } from "@/lib/api/generated";

import { EquipmentCard } from "./equipment-card";
import { EquipmentDialog } from "./equipment-dialog";
import { useEquipment } from "./use-equipment";

/** The devices that belong to a link. */
export function EquipmentPanel({
  linkId,
  canEdit,
}: {
  linkId: string;
  canEdit: boolean;
}) {
  const equipment = useEquipment(linkId);
  const [editing, setEditing] = useState<Equipment | "new" | null>(null);
  return (
    <Panel
      title="Equipment"
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setEditing("new")}>
            Add equipment
          </Button>
        )
      }
    >
      <ErrorAlert error={equipment.error} />
      {equipment.isPending && <Loading />}
      {equipment.data?.length === 0 && (
        <p className="text-ink-muted">No equipment yet.</p>
      )}
      {equipment.data && equipment.data.length > 0 && (
        <ul className="flex flex-col gap-4">
          {equipment.data.map((item) => (
            <EquipmentCard
              key={item.id}
              equipment={item}
              canEdit={canEdit}
              onEdit={() => setEditing(item)}
            />
          ))}
        </ul>
      )}
      {editing && (
        <EquipmentDialog
          linkId={linkId}
          equipment={editing === "new" ? undefined : editing}
          onClose={() => setEditing(null)}
        />
      )}
    </Panel>
  );
}
