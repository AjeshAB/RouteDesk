import { Pencil } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { RecordField } from "@/lib/api/generated";

import { FIELD_TYPES } from "./field-types";
import { describeRequirement } from "./requirement";

interface FieldRowProps {
  field: RecordField;
  /** Opens the field. Leave out for people who cannot change it. */
  onEdit?: () => void;
}

/** One field on the settings page, with what differs from the default. */
export function FieldRow({ field, onEdit }: FieldRowProps) {
  const { is_shown, required_from } = field.rule;
  return (
    <li className="border-line flex min-h-12 flex-wrap items-center gap-2 border-t py-1">
      <span className="flex-1">
        {field.label}
        <span className="text-ink-muted ml-2 text-sm">
          {FIELD_TYPES[field.type]}
          {field.unit && `, ${field.unit}`}
        </span>
      </span>
      {field.custom_id && <Badge tone="info">Your own</Badge>}
      {field.is_internal && <Badge>Only for staff</Badge>}
      {required_from && (
        <Badge tone="warn">{describeRequirement(required_from)}</Badge>
      )}
      {!is_shown && <Badge>Hidden</Badge>}
      {onEdit && (
        <Button
          icon={Pencil}
          look="quiet"
          aria-label={`Edit ${field.label}`}
          onClick={onEdit}
        >
          Edit
        </Button>
      )}
    </li>
  );
}
