import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getLink, getLocation, getProject } from "@/lib/api/generated";

import type { Place, PlaceKey } from "./place";

/** Looks up what a place is called. */
async function loadPlace({ kind, id }: PlaceKey): Promise<Place> {
  const path = { id };
  switch (kind) {
    case "link": {
      const link = await unwrap(getLink({ path }));
      return { kind, id, name: `${link.isp_name} at ${link.location_name}` };
    }
    case "location":
      return { kind, id, name: (await unwrap(getLocation({ path }))).name };
    case "project":
      return { kind, id, name: (await unwrap(getProject({ path }))).name };
  }
}

/** The place that a page was opened for, with its name. */
export function usePlace(place: PlaceKey | null) {
  return useQuery({
    queryKey: ["places", place],
    queryFn: () => (place ? loadPlace(place) : null),
  });
}
