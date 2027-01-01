"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { useFieldLabels } from "@/features/fields/use-field-labels";
import type { EntityType } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { ChangeList } from "./change-list";
import { describeAction, describeChanges } from "./describe-change";
import { useHistory } from "./use-history";

/** Names the record whose history is shown. */
export interface HistoryPanelProps {
  entityType: EntityType;
  id: string;
}

/** The lines of a history, newest first. */
export function HistoryList({ entityType, id }: HistoryPanelProps) {
  const [page, setPage] = useState(1);
  const history = useHistory(entityType, id, page);
  const labels = useFieldLabels();
  return (
    <>
      <ErrorAlert error={history.error} />
      {history.isPending && <Loading />}
      {history.data?.total === 0 && (
        <p className="text-ink-muted">Nothing has changed yet.</p>
      )}
      {history.data && (
        <>
          <ol className="flex flex-col gap-3">
            {history.data.items.map((entry) => (
              <li key={entry.id} className="border-line border-t pt-3">
                <p>
                  <strong className="font-semibold">
                    {describeAction(entry.action)}
                  </strong>{" "}
                  by{" "}
                  {entry.actor_name ?? "RouteDesk itself or a removed account"}
                  <span className="text-ink-muted ml-2 text-sm">
                    {formatDateTime(entry.created_at)}
                  </span>
                </p>
                <ChangeList changes={describeChanges(entry.changes, labels)} />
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
    </>
  );
}
