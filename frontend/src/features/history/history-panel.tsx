"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useAllFields } from "@/features/fields/use-record-fields";
import type { EntityType } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { describeAction, describeChanges } from "./describe-change";
import { useHistory } from "./use-history";

interface HistoryPanelProps {
  entityType: EntityType;
  id: string;
}

/** Who changed a record, and what. Customers do not get this. */
export function HistoryPanel(props: HistoryPanelProps) {
  const isStaff = useCurrentUser().portal === "operations";
  return isStaff ? <History {...props} /> : null;
}

function History({ entityType, id }: HistoryPanelProps) {
  const [page, setPage] = useState(1);
  const history = useHistory(entityType, id, page);
  const labels = Object.fromEntries(
    (useAllFields().data ?? [])
      .flatMap((record) => record.groups)
      .flatMap((group) => group.fields)
      .map((field) => [field.key, field.label]),
  );
  return (
    <Panel title="History">
      <ErrorAlert error={history.error} />
      {history.isPending && <Loading />}
      {history.data && (
        <>
          <ol className="flex flex-col gap-3">
            {history.data.items.map((entry) => (
              <li key={entry.id} className="border-line border-t pt-3">
                <p>
                  <strong className="font-semibold">
                    {describeAction(entry.action)}
                  </strong>{" "}
                  by {entry.actor_name ?? "a removed account"}
                  <span className="text-ink-muted ml-2 text-sm">
                    {formatDateTime(entry.created_at)}
                  </span>
                </p>
                <ul className="text-ink-soft text-sm">
                  {describeChanges(entry.changes, labels).map((change) => (
                    <li key={change.label} className="break-words">
                      {change.label}: {change.from && `${change.from} → `}
                      {change.to}
                    </li>
                  ))}
                </ul>
              </li>
            ))}
          </ol>
          <Pagination
            page={history.data.page}
            pageSize={history.data.page_size}
            total={history.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
