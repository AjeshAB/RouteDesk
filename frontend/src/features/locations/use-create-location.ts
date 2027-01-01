import { unwrap } from "@/lib/api/client";
import { createLocation, type NewLocation } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a location. */
export function useCreateLocation() {
  return useChange((body: NewLocation) => unwrap(createLocation({ body })));
}
