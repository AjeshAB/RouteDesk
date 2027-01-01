import L from "leaflet";
import { feature } from "topojson-client";
import type { Topology } from "topojson-specification";

/** Draws countries and states below everything else. */
export function drawBorders(borders: Topology): L.LayerGroup {
  const draw = (name: string, className: string) => {
    const shape = borders.objects[name];
    if (!shape) throw new Error(`The map has no ${name}.`);
    return L.geoJSON(feature(borders, shape), {
      interactive: false,
      // The colours come from the classes, so that they follow the theme.
      style: { className, weight: 1, fillOpacity: 1, opacity: 1 },
    });
  };
  return L.layerGroup([
    draw("countries", "fill-panel stroke-line-strong"),
    draw("states", "stroke-line [fill:none]"),
  ]);
}
