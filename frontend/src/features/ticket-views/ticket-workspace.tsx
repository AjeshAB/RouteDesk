"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import type { TicketField, TicketView } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { BoardView } from "./board-view";
import { GroupedView } from "./grouped-view";
import { ListView } from "./list-view";
import { completeConditions } from "./operators";
import { useExportTickets } from "./use-export-tickets";
import { useTicketFields } from "./use-ticket-fields";
import { useTicketViews } from "./use-ticket-views";
import { useViewState } from "./use-view-state";
import { ViewActions } from "./view-actions";
import { ViewTabs } from "./view-tabs";
import { ViewToolbar } from "./view-toolbar";

/** Page body for working with tickets: saved views as a list or a board. */
export function TicketWorkspace() {
  const views = useTicketViews();
  const fields = useTicketFields();
  const error = views.error ?? fields.error;
  const [first, ...others] = views.data ?? [];
  const status = fields.data?.find((field) => field.key === "status");
  if (!first || !fields.data || !status) {
    return error ? <ErrorAlert error={error} /> : <Loading />;
  }
  return (
    <OpenView views={[first, ...others]} fields={fields.data} status={status} />
  );
}

/** The open view, once everything it needs is there. */
function OpenView({
  views,
  fields,
  status,
}: {
  views: [TicketView, ...TicketView[]];
  fields: TicketField[];
  /** The field that a board uses unless the view names another. */
  status: TicketField;
}) {
  const { view, settings, isChanged, change, open } = useViewState(views);
  const download = useExportTickets();
  const find = (key: string | null) =>
    fields.find((field) => field.key === key);
  const boardBy = find(settings.board_by) ?? status;
  const groupBy = find(settings.group_by);

  // What is still being typed or put together does not count yet.
  const conditions = completeConditions(settings.query.conditions, fields);
  const query = { ...settings.query, conditions };
  const shown = JSON.parse(
    useDebouncedValue(JSON.stringify(query)),
  ) as typeof query;
  const queryKey = JSON.stringify([view.id, shown]);

  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <ViewTabs views={views} current={view.id} onOpen={open} />
        <ViewActions
          key={view.id}
          view={view}
          settings={{ ...settings, query }}
          isChanged={isChanged}
          onOpen={open}
          onDeleted={() => open("")}
        />
      </div>{" "}
      <Panel>
        <ViewToolbar
          key={view.id}
          settings={settings}
          fields={fields}
          boardBy={boardBy}
          isExporting={download.isPending}
          onChange={change}
          onExport={() => download.mutate({ query, columns: settings.columns })}
        />
        <ErrorAlert error={download.error} />
        {settings.layout === "board" ? (
          <BoardView
            key={boardBy.key}
            query={shown}
            fields={fields}
            cardFields={settings.card_fields}
            boardBy={boardBy}
            columnOrder={settings.column_order}
            hiddenColumns={settings.hidden_columns}
          />
        ) : groupBy ? (
          <GroupedView
            query={shown}
            fields={fields}
            columns={settings.columns}
            groupBy={groupBy}
            onOpen={(condition) =>
              change({
                group_by: null,
                query: {
                  ...settings.query,
                  conditions: [...settings.query.conditions, condition],
                },
              })
            }
          />
        ) : (
          <ListView
            key={queryKey}
            query={shown}
            fields={fields}
            columns={settings.columns}
          />
        )}
      </Panel>
    </>
  );
}
