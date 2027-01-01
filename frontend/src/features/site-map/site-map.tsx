"use client";

import dynamic from "next/dynamic";

import { Loading } from "@/components/ui/loading";

import type { City } from "./cities";
import { MapLegend } from "./map-legend";
import type { PlacedSite } from "./place-sites";
import { useBorders } from "./use-map-data";

// The library needs a browser, and is only loaded where there is a map.
const LeafletMap = dynamic(() => import("./leaflet-map"), {
  ssr: false,
  loading: () => <Loading />,
});

interface SiteMapProps {
  sites: PlacedSite[];
  cities: City[];
  selectedId: string | null;
  /** Called with one site, or with all that are at the same place. */
  onSelect: (ids: string[]) => void;
}

/**
 * Sites on a map that comes from our own server, so no map service learns where
 * customers are, and none has to be paid.
 */
export function SiteMap(props: SiteMapProps) {
  const borders = useBorders();
  return (
    <div className="flex flex-col gap-3">
      <LeafletMap {...props} borders={borders.data} />
      {borders.isError && (
        <p className="text-ink-muted">
          The borders could not be loaded. Reload the page to try again.
        </p>
      )}
      <MapLegend sites={props.sites} />
    </div>
  );
}
