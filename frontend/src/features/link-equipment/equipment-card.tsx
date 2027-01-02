"use client";

import { Pencil } from "lucide-react";

import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { FactList } from "@/components/ui/fact-list";
import { formatValue } from "@/features/fields/format-value";
import { useRecordFields } from "@/features/fields/use-record-fields";
import type { Equipment } from "@/lib/api/generated";

import { useDeleteEquipment } from "./use-delete-equipment";

/** One device, with what is known about it. */
export function EquipmentCard({
  equipment,
  canEdit,
  onEdit,
}: {
  equipment: Equipment;
  canEdit: boolean;
  onEdit: () => void;
}) {
  const removal = useDeleteEquipment(equipment.id);
  const fields = useRecordFields("equipment").flatMap((group) => group.fields);
  return (
    <li className="border-line flex flex-col gap-3 border-t pt-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="font-semibold">{equipment.type_name}</h3>
        {canEdit && (
          <div className="flex gap-2">
            <Button
              icon={Pencil}
              onClick={onEdit}
              aria-label={`Edit equipment ${equipment.type_name}`}
            >
              Edit
            </Button>
            <DeleteButton
              noun="equipment"
              name={equipment.type_name}
              removal={removal}
            >
              What you know about this device is removed from the link.
            </DeleteButton>
          </div>
        )}
      </div>
      <FactList
        facts={fields.map((field) => ({
          label: field.label,
          value: formatValue(field, equipment.details[field.key]),
        }))}
      />
    </li>
  );
}
