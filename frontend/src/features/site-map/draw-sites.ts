import L from "leaflet";

import { STATUS_ORDER } from "@/features/monitoring/statuses";
import type { MonitoringStatus } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { groupMarkers } from "./group-markers";
import { MARKER_LOOKS } from "./marker-looks";
import type { PlacedSite } from "./place-sites";

/** Markers closer than this, in pixels, are shown as one. */
const DISTANCE = 30;

interface DrawSitesOptions {
  selectedId: string | null;
  /** Called with one site, or with all that are at the same place. */
  onSelect: (ids: string[]) => void;
}

/** The worst status among some sites, which is what people need to see. */
function worst(sites: PlacedSite[]): MonitoringStatus {
  return (
    STATUS_ORDER.find((status) =>
      sites.some(({ site }) => site.status === status),
    ) ?? "unmonitored"
  );
}

function describe(sites: PlacedSite[], status: MonitoringStatus): string {
  const { label } = MARKER_LOOKS[status];
  const [first] = sites;
  if (first && sites.length === 1) return `${first.site.name}: ${label}`;
  const count = sites.filter(({ site }) => site.status === status).length;
  return `${plural(sites.length, "site")}, ${count} ${label.toLowerCase()}`;
}

/** Draws the sites. Those that would cover each other share a marker. */
export function drawSites(
  map: L.Map,
  sites: PlacedSite[],
  { selectedId, onSelect }: DrawSitesOptions,
): L.Marker[] {
  // The worst first, so that they decide where a shared marker stands.
  const sorted = [...sites].sort(
    (a, b) =>
      STATUS_ORDER.indexOf(a.site.status) - STATUS_ORDER.indexOf(b.site.status),
  );
  const groups = groupMarkers(
    sorted,
    ({ at }) => map.latLngToLayerPoint(at),
    DISTANCE,
  );
  return groups.flatMap((group) => {
    const [first] = group;
    if (!first) return [];
    const status = worst(group);
    const look = MARKER_LOOKS[status];
    const isSelected = group.some(({ site }) => site.id === selectedId);
    const size = group.length > 1 ? 32 : 24;

    const mark = document.createElement("span");
    mark.textContent = group.length > 1 ? String(group.length) : look.sign;
    mark.className = `border-panel grid size-full place-items-center rounded-full border-2 text-sm font-bold ${look.className} ${
      isSelected ? "outline-ink outline-3" : ""
    }`;
    const marker = L.marker(first.at, {
      icon: L.divIcon({ html: mark, className: "", iconSize: [size, size] }),
      zIndexOffset: (STATUS_ORDER.length - STATUS_ORDER.indexOf(status)) * 1000,
    });

    // An element instead of a string, because names are typed in by people.
    const text = describe(group, status);
    const tip = document.createElement("span");
    tip.textContent = text;
    marker.bindTooltip(tip, { direction: "top", offset: [0, -size / 2] });
    marker.on("add", () =>
      marker.getElement()?.setAttribute("aria-label", text),
    );

    const open = () => {
      const bounds = L.latLngBounds(group.map(({ at }) => at));
      const isOnePlace = bounds.getSouthWest().equals(bounds.getNorthEast());
      if (isOnePlace || map.getZoom() === map.getMaxZoom()) {
        onSelect(group.map(({ site }) => site.id));
      } else {
        map.fitBounds(bounds, { padding: [48, 48] });
      }
    };
    marker.on("click", open);
    // The library only passes mouse clicks on.
    marker.on("keypress", ({ originalEvent }) => {
      if (originalEvent.key === "Enter") open();
    });
    return marker;
  });
}
