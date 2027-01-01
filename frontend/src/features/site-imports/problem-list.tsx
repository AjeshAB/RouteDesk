import { Alert } from "@/components/ui/alert";
import { DataTable } from "@/components/ui/data-table";
import { Panel } from "@/components/ui/panel";
import type { ImportPreview } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

/** The mistakes in a file, each with its place in the spreadsheet. */
export function ProblemList({
  problems,
  total,
}: {
  problems: ImportPreview["problems"];
  total: number;
}) {
  return (
    <Panel title="Please correct the file">
      <Alert tone="bad">
        {`${plural(total, "mistake")} found. Nothing has been saved. Correct the file, save it and choose it again.`}
      </Alert>
      <DataTable
        caption="Mistakes in the file"
        columns={[
          { header: "Row", render: (problem) => problem.row },
          { header: "Column", render: (problem) => problem.column },
          { header: "What is wrong", render: (problem) => problem.message },
        ]}
        rows={problems}
        rowKey={(problem) => `${problem.row} ${problem.column}`}
        emptyMessage="No mistakes."
      />
      {total > problems.length && (
        <p className="text-ink-muted">
          {`These are the first ${problems.length}. The others appear once these are corrected.`}
        </p>
      )}
    </Panel>
  );
}
