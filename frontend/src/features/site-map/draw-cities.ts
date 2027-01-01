import L from "leaflet";

import type { City, Position } from "./cities";
import { pickLabels } from "./pick-labels";

/** More names than this would hide the sites. */
const MOST = 40;

/** Writes the names of the cities in view, around the markers of the sites. */
export function drawCities(
  map: L.Map,
  cities: City[],
  markers: Position[],
): L.LayerGroup {
  const view = map.getBounds();
  const zoom = map.getZoom();
  const pointOf = (at: Position) => map.latLngToLayerPoint(at);
  const inView = cities
    .filter((city) => city.zoom <= zoom && view.contains(city.at))
    .map((city) => ({ item: city, text: city.name, at: pointOf(city.at) }));
  return L.layerGroup(
    pickLabels(inView, markers.map(pointOf), MOST).map((city) => {
      const name = document.createElement("span");
      name.textContent = city.name;
      name.className =
        "text-ink-muted absolute -translate-x-1/2 -translate-y-1/2 text-xs whitespace-nowrap";
      return L.marker(city.at, {
        icon: L.divIcon({ html: name, className: "", iconSize: [0, 0] }),
        interactive: false,
        keyboard: false,
        // Below the sites, also where these are further north.
        zIndexOffset: -10_000,
      });
    }),
  );
}
