"use client";

import "leaflet/dist/leaflet.css";

import L from "leaflet";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Topology } from "topojson-specification";

import type { City } from "./cities";
import { drawBorders } from "./draw-borders";
import { drawCities } from "./draw-cities";
import { drawSites } from "./draw-sites";
import type { PlacedSite } from "./place-sites";

/** Shown while no site has a place. */
const INDIA: L.LatLngBoundsLiteral = [
  [6.7, 68.1],
  [37.1, 97.4],
];
/** Closer than this, the borders are too rough to be useful. */
const CLOSEST = 8;
/** Zoom when a site was chosen: its part of the state. */
const SITE_ZOOM = 7;

export interface LeafletMapProps {
  sites: PlacedSite[];
  borders: Topology | undefined;
  cities: City[];
  selectedId: string | null;
  onSelect: (ids: string[]) => void;
}

/** The map itself. Only works in the browser, see `SiteMap`. */
export default function LeafletMap({
  sites,
  borders,
  cities,
  selectedId,
  onSelect,
}: LeafletMapProps) {
  const [map, setMap] = useState<L.Map | null>(null);
  const attach = useCallback((node: HTMLDivElement) => {
    const created = L.map(node, {
      minZoom: 2,
      maxZoom: CLOSEST,
      zoomSnap: 0.5,
      // Scrolling the page must not get stuck on the map.
      scrollWheelZoom: false,
      worldCopyJump: true,
    }).fitBounds(INDIA);
    created.attributionControl
      .setPrefix(false)
      .addAttribution("Map: Natural Earth");
    setMap(created);
    return () => {
      created.remove();
      setMap(null);
    };
  }, []);

  useEffect(() => {
    if (!map || !borders) return;
    const layer = drawBorders(borders).addTo(map);
    return () => void layer.remove();
  }, [map, borders]);

  // Shows all sites once, and then leaves the view to the person.
  const isFitted = useRef(false);
  useEffect(() => {
    if (!map || sites.length === 0 || isFitted.current) return;
    isFitted.current = true;
    map.fitBounds(L.latLngBounds(sites.map(({ at }) => at)), {
      padding: [32, 32],
      maxZoom: SITE_ZOOM,
      animate: false,
    });
  }, [map, sites]);

  useEffect(() => {
    if (!map) return;
    const layer = L.layerGroup().addTo(map);
    function draw(map: L.Map) {
      layer.clearLayers();
      const markers = drawSites(map, sites, { selectedId, onSelect });
      const taken = markers.map((marker): [number, number] => {
        const { lat, lng } = marker.getLatLng();
        return [lat, lng];
      });
      drawCities(map, cities, taken).addTo(layer);
      markers.forEach((marker) => marker.addTo(layer));
    }
    const redraw = () => draw(map);
    redraw();
    map.on("moveend", redraw);
    return () => {
      map.off("moveend", redraw);
      layer.remove();
    };
  }, [map, sites, cities, selectedId, onSelect]);

  const shownId = useRef<string | null>(null);
  useEffect(() => {
    if (!map || shownId.current === selectedId) return;
    shownId.current = selectedId;
    const place = sites.find(({ site }) => site.id === selectedId);
    if (place) {
      map.setView(place.at, Math.max(map.getZoom(), SITE_ZOOM));
    }
  }, [map, sites, selectedId]);

  return (
    <div
      ref={attach}
      role="region"
      aria-label="Map of your sites"
      // "isolate" keeps the map's own layers below menus and dialogs.
      className="site-map rounded-control isolate h-[20rem] w-full xl:h-[26rem]"
    />
  );
}
