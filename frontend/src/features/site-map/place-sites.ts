import type { DashboardSite } from "@/lib/api/generated";

import type { City, Position } from "./cities";

/** A site with its place on the map. */
export interface PlacedSite {
  site: DashboardSite;
  at: Position;
  /** Whether this is only the middle of its city. */
  isApproximate: boolean;
}

/** Writes a name the same way whatever its case, accents and spaces. */
function plain(name: string): string {
  return name
    .normalize("NFD")
    .replace(/\p{Mark}/gu, "")
    .toLowerCase()
    .replace(/[^\p{Letter}\p{Number}]+/gu, " ")
    .trim();
}

/**
 * Puts sites on the map: where somebody said they are, or else in the middle of
 * their city. Leaves out those without either.
 */
export function placeSites(
  sites: DashboardSite[],
  cities: City[],
): PlacedSite[] {
  const byName = new Map<string, City[]>();
  for (const city of cities) {
    for (const name of new Set(city.names.map(plain))) {
      const key = `${city.country} ${name}`;
      byName.set(key, [...(byName.get(key) ?? []), city]);
    }
  }

  /** The largest city of this name. Cities are sorted by size. */
  function findCity(site: DashboardSite): City | undefined {
    if (!site.city) return undefined;
    const namesakes = byName.get(`${site.country_code} ${plain(site.city)}`);
    const state = plain(site.region_name ?? "");
    // A namesake in another state would put the site in the wrong place.
    return namesakes?.find(
      (city) => !state || !city.state || plain(city.state) === state,
    );
  }

  return sites.flatMap((site): PlacedSite[] => {
    const { latitude, longitude } = site;
    if (typeof latitude === "number" && typeof longitude === "number") {
      return [{ site, at: [latitude, longitude], isApproximate: false }];
    }
    const city = findCity(site);
    return city ? [{ site, at: city.at, isApproximate: true }] : [];
  });
}
