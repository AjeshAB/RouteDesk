import { Upload } from "lucide-react";

import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Panel } from "@/components/ui/panel";
import type { ImportPreview } from "@/lib/api/generated";

import { describeCounts } from "./describe-counts";
import { ProblemList } from "./problem-list";
import { RowList } from "./row-list";

interface ImportCheckProps {
  preview: ImportPreview;
  isBusy: boolean;
  /** Why the import itself failed. */
  error: unknown;
  onImport: () => void;
}

/** The result of checking a file: its mistakes, or what it will add. */
export function ImportCheck({
  preview,
  isBusy,
  error,
  onImport,
}: ImportCheckProps) {
  const counts = describeCounts(preview.counts);
  return (
    <>
      {preview.ignored_columns.length > 0 && (
        <Alert tone="warn">
          {`RouteDesk does not know these columns and leaves them out: ${preview.ignored_columns.join(", ")}.`}
        </Alert>
      )}
      {preview.problem_count > 0 ? (
        <ProblemList
          problems={preview.problems}
          total={preview.problem_count}
        />
      ) : (
        <Panel
          title={`This file adds ${counts}`}
          description="Nothing has been saved yet."
          actions={
            <Button
              look="primary"
              icon={Upload}
              isBusy={isBusy}
              onClick={onImport}
            >
              {`Import ${counts}`}
            </Button>
          }
        >
          <ErrorAlert error={error} />
          <RowList rows={preview.rows} />
        </Panel>
      )}
    </>
  );
}
