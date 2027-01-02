"use client";

import { Plus } from "lucide-react";
import { useId, useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Fold } from "@/components/ui/fold";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { Tabs } from "@/components/ui/tabs";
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
  const panelId = useId();
  const groups =
    fields.data?.find((item) => item.record === record)?.groups ?? [];
  const close = () => setEditing(null);

  return (
    <>
      <ErrorAlert error={fields.error} />
      {fields.isPending && <Loading />}
      <div className="flex flex-wrap items-end justify-between gap-3">
        <Tabs
          label="Fields of"
          className="min-w-0 flex-1"
          tabs={Object.entries(RECORD_NAMES).map(([key, label]) => ({
            key,
            label,
          }))}
          value={record}
          onChange={(key) => setRecord(key as RecordKind)}
          panelId={panelId}
        />
        {canEdit && (
          <Button icon={Plus} look="primary" onClick={() => setEditing("new")}>
            Add field
          </Button>
        )}
      </div>
      {/* A new key fades the fields in when another record opens. */}
      <div
        key={record}
        id={panelId}
        role="tabpanel"
        aria-label={`Fields of ${RECORD_NAMES[record]}`}
        className="fade-in flex min-w-0 flex-col"
      >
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
      </div>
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
