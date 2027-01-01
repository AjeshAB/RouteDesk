import { unwrap } from "@/lib/api/client";
import { updateLocation, type LocationInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes the details of a location. */
export function useUpdateLocation(id: string) {
  return useChange((body: LocationInput) =>
    unwrap(updateLocation({ path: { id }, body })),
  );
}
