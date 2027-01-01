import { unwrap } from "@/lib/api/client";
import {
  type TicketSettingsInput,
  updateTicketSettings,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes the settings that apply to every ticket. */
export function useSaveTicketSettings() {
  return useChange((body: TicketSettingsInput) =>
    unwrap(updateTicketSettings({ body })),
  );
}
