import { Badge } from "@/components/ui/badge";
import { DataTable } from "@/components/ui/data-table";
import type { ImportRow, RowLocation } from "@/lib/api/generated";

const ORIGINS: Record<
  RowLocation,
  { label: string; tone: "good" | "neutral" }
> = {
  new: { label: "New location", tone: "good" },
  same_file: { label: "Same location as above", tone: "neutral" },
  existing: { label: "Already in the project", tone: "neutral" },
};

/** What each row of a file will add. */
export function RowList({ rows }: { rows: ImportRow[] }) {
  return (
    <div className="max-h-[32rem] overflow-y-auto">
      <DataTable
        caption="What each row adds"
        columns={[
          { header: "Location", render: (row) => row.location_name },
          {
            header: "Where it comes from",
            render: (row) => (
              <Badge tone={ORIGINS[row.location].tone}>
                {ORIGINS[row.location].label}
              </Badge>
            ),
          },
          { header: "Adds link", render: (row) => row.link ?? "No link" },
          { header: "Row", render: (row) => row.row },
        ]}
        rows={rows}
        rowKey={(row) => String(row.row)}
        emptyMessage="No rows."
      />
    </div>
  );
}
