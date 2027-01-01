import { unwrap } from "@/lib/api/client";
import {
  type TicketEmailSettingsInput,
  updateTicketEmailSettings,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes what customers are emailed about. */
export function useSaveTicketEmailSettings() {
  return useChange((body: TicketEmailSettingsInput) =>
    unwrap(updateTicketEmailSettings({ body })),
  );
}
