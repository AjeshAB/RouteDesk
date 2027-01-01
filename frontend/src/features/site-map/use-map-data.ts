import { useQuery } from "@tanstack/react-query";
import type { Topology } from "topojson-specification";

import { toCity, type CityRow } from "./cities";

/** Loads a file of the map from our own server. */
async function load<Data>(name: string): Promise<Data> {
  const answer = await fetch(`/map/${name}.json`);
  if (!answer.ok) throw new Error(`The map file ${name} could not be loaded.`);
  return answer.json() as Promise<Data>;
}

/** Borders of countries and states. */
export function useBorders() {
  return useQuery({
    queryKey: ["map", "borders"],
    queryFn: () => load<Topology>("borders"),
    staleTime: Infinity,
  });
}

/** Cities of the world, the largest first. */
export function useCities() {
  return useQuery({
    queryKey: ["map", "cities"],
    queryFn: async () => (await load<CityRow[]>("cities")).map(toCity),
    staleTime: Infinity,
  });
}
