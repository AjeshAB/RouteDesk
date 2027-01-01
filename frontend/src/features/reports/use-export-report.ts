import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { exportReport } from "@/lib/api/generated";
import { saveFile } from "@/lib/save-file";

import type { ReportQuery } from "./use-report";

/** Downloads a report as an Excel file. */
export function useExportReport() {
  return useMutation({
    mutationFn: async (query: ReportQuery) => {
      const file = await unwrap<unknown>(
        exportReport({ query, parseAs: "blob" }),
      );
      saveFile(file as Blob, "RouteDesk finance report.xlsx");
    },
  });
}
