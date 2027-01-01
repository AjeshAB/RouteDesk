"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Fold } from "@/components/ui/fold";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { useCan } from "@/features/auth/current-user-provider";
import type { RecordField, RecordKind } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { BuiltInFieldDialog } from "./built-in-field-dialog";
import { CustomFieldDialog } from "./custom-field-dialog";
import { FieldRow } from "./field-row";
import { RECORD_NAMES } from "./record-names";
import { useAllFields } from "./use-record-fields";

/** Every field of one kind of record at a time, to hide, require or add to. */
export function FieldSettings() {
  const fields = useAllFields();
  const canEdit = useCan("settings.edit_fields");
  const [record, setRecord] = useState<RecordKind>("link");
  const [editing, setEditing] = useState<RecordField | "new" | null>(null);
  const groups =
    fields.data?.find((item) => item.record === record)?.groups ?? [];
  const close = () => setEditing(null);

  return (
    <>
      <ErrorAlert error={fields.error} />
      {fields.isPending && <Loading />}
      <div className="flex flex-wrap items-end justify-between gap-3">
        <SelectField
          label="Fields of"
          options={Object.entries(RECORD_NAMES).map(([value, label]) => ({
            value,
            label,
          }))}
          value={record}
          onChange={(value) => setRecord(value as RecordKind)}
        />
        {canEdit && (
          <Button look="primary" onClick={() => setEditing("new")}>
            Add field
          </Button>
        )}
      </div>
      <Panel>
        <div>
          {groups.map((group, index) => (
            <Fold
              // Another record starts folded up again.
              key={`${record}-${group.key}`}
              className="border-line border-t first:border-t-0"
              isOpen={index === 0}
              title={group.label}
              note={plural(group.fields.length, "field")}
            >
              <ul>
                {group.fields.map((field) => (
                  <FieldRow
                    key={field.key}
                    field={field}
                    onEdit={canEdit ? () => setEditing(field) : undefined}
                  />
                ))}
              </ul>
            </Fold>
          ))}
        </div>
      </Panel>
      {editing &&
        (editing === "new" || editing.custom_id ? (
          <CustomFieldDialog
            record={record}
            groups={groups}
            field={editing === "new" ? undefined : editing}
            onClose={close}
          />
        ) : (
          <BuiltInFieldDialog record={record} field={editing} onClose={close} />
        ))}
    </>
  );
}
