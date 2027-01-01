import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { exportTickets, type ExportTicketsRequest } from "@/lib/api/generated";
import { utcOffsetMinutes } from "@/lib/format/utc-offset";
import { saveFile } from "@/lib/save-file";

/** Downloads the tickets that match as an Excel file. */
export function useExportTickets() {
  return useMutation({
    mutationFn: async (
      request: Omit<ExportTicketsRequest, "utc_offset_minutes">,
    ) => {
      const body = { ...request, utc_offset_minutes: utcOffsetMinutes() };
      const file = await unwrap<unknown>(
        exportTickets({ body, parseAs: "blob" }),
      );
      saveFile(file as Blob, "RouteDesk tickets.xlsx");
    },
  });
}
