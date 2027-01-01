import { DataTable, type Column } from "@/components/ui/data-table";
import type { ReportGroup } from "@/lib/api/generated";
import { formatMoney } from "@/lib/format/money";

/** The sums of a report, one row per project, location, ISP or month. */
export function GroupTable({
  name,
  groups,
}: {
  /** What a row stands for, such as "Project". */
  name: string;
  groups: ReportGroup[];
}) {
  const amount = (
    header: string,
    read: (group: ReportGroup) => number,
  ): Column<ReportGroup> => ({
    header,
    render: (group) => formatMoney(read(group), group.currency),
  });
  const columns: Column<ReportGroup>[] = [
    {
      header: name,
      render: (group) => (
        <>
          {group.label}
          {group.context && (
            <span className="text-ink-muted block text-sm">
              {group.context}
            </span>
          )}
        </>
      ),
    },
    amount("Income", (group) => group.income),
    amount("ISP costs", (group) => group.isp_costs),
    amount("Expenses", (group) => group.expenses),
    amount("Margin", (group) => group.margin),
  ];
  return (
    <DataTable
      caption={`Sums by ${name}`}
      columns={columns}
      rows={groups}
      rowKey={(group) => `${group.key} ${group.currency}`}
      emptyMessage="Nothing is in this report. Choose more days or another date."
    />
  );
}
