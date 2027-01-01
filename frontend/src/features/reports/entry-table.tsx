import { DataTable, type Column } from "@/components/ui/data-table";
import { TextLink } from "@/components/ui/text-link";
import type { ReportEntry } from "@/lib/api/generated";
import { formatDate } from "@/lib/format/date";
import { formatMoney } from "@/lib/format/money";

import { entryPath } from "./entry-path";
import { ENTRY_KINDS } from "./report-choices";

const COLUMNS: Column<ReportEntry>[] = [
  {
    header: "Entry",
    render: (entry) => {
      const path = entryPath(entry);
      const name = [ENTRY_KINDS[entry.kind], entry.number]
        .filter(Boolean)
        .join(" ");
      return (
        <>
          {path ? <TextLink href={path}>{name}</TextLink> : name}
          <span className="text-ink-muted block text-sm">
            {entry.description}
          </span>
        </>
      );
    },
  },
  {
    header: "For",
    render: (entry) => (
      <>
        {entry.project_name ?? "Office"}
        <span className="text-ink-muted block text-sm">
          {[entry.location_name, entry.link_code, entry.isp_name]
            .filter(Boolean)
            .join(", ")}
        </span>
      </>
    ),
  },
  { header: "Due", render: (entry) => formatDate(entry.due_on) },
  {
    header: "Paid",
    render: (entry) =>
      entry.paid_on ? (
        formatDate(entry.paid_on)
      ) : (
        <span className="text-ink-muted">Not yet</span>
      ),
  },
  {
    header: "Before tax",
    render: (entry) => formatMoney(entry.net, entry.currency),
  },
  { header: "Tax", render: (entry) => formatMoney(entry.tax, entry.currency) },
];

/** What is behind the sums of a report. */
export function EntryTable({
  entries,
  page,
}: {
  entries: ReportEntry[];
  page: number;
}) {
  // One invoice has several lines, so the record alone does not name a row.
  const keys = new Map(
    entries.map((entry, index) => [entry, `${page} ${index}`]),
  );
  return (
    <DataTable
      caption="Entries of the report"
      columns={COLUMNS}
      rows={entries}
      rowKey={(entry) => keys.get(entry) ?? ""}
      emptyMessage="No entries."
    />
  );
}
