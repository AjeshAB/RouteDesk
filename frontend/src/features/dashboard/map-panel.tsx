"use client";

import { Expand } from "lucide-react";
import { useCallback, useMemo, useState } from "react";

import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { Button } from "@/components/ui/button";
import { placeSites } from "@/features/site-map/place-sites";
import { SiteMap } from "@/features/site-map/site-map";
import { useCities } from "@/features/site-map/use-map-data";
import type { DashboardSite } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { findSites } from "./find-sites";
import { SiteCard } from "./site-card";
import { SiteList } from "./site-list";

/** The map of all sites, next to a list to search them. */
export function MapPanel({ sites }: { sites: DashboardSite[] }) {
  const cities = useCities();
  const [search, setSearch] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  // Sites that share a marker which cannot be split any further.
  const [together, setTogether] = useState<string[] | null>(null);

  const placed = useMemo(
    // Waits for the cities, because the map chooses its view only once.
    () => (cities.isPending ? [] : placeSites(sites, cities.data ?? [])),
    [sites, cities.data, cities.isPending],
  );
  const select = useCallback((ids: string[]) => {
    setSelectedId(ids.length === 1 ? (ids[0] ?? null) : null);
    setTogether(ids.length === 1 ? null : ids);
  }, []);

  const selected = sites.find((site) => site.id === selectedId);
  const listed = together
    ? sites.filter((site) => together.includes(site.id))
    : sites;
  const unplaced = cities.isPending ? 0 : sites.length - placed.length;
  return (
    <Panel title="Your locations">
      <div className="grid gap-5 xl:grid-cols-[minmax(0,1fr)_21rem]">
        <SiteMap
          sites={placed}
          cities={cities.data ?? []}
          selectedId={selectedId}
          onSelect={select}
        />
        <div className="flex min-w-0 flex-col gap-3">
          {/* As a row, because the box would grow in a column. */}
          <div className="flex">
            <SearchInput
              label="Search by name, city or address"
              value={search}
              onChange={(text) => {
                setSearch(text);
                setTogether(null);
              }}
            />
          </div>
          {selected && (
            <SiteCard
              site={selected}
              isApproximate={placed.some(
                ({ site, isApproximate }) =>
                  site.id === selectedId && isApproximate,
              )}
              onClose={() => setSelectedId(null)}
            />
          )}
          {together && (
            <div className="flex items-center justify-between gap-2">
              <strong>{plural(together.length, "location")} here</strong>
              <Button
                icon={Expand}
                look="quiet"
                onClick={() => setTogether(null)}
              >
                Show all
              </Button>
            </div>
          )}
          <SiteList
            sites={findSites(listed, search)}
            onSelect={setSelectedId}
          />
          {unplaced > 0 && (
            <p className="text-ink-muted text-sm">
              {plural(unplaced, "location")} cannot be shown on the map, because{" "}
              {unplaced === 1 ? "its" : "their"} position and city are not
              known.
            </p>
          )}
        </div>
      </div>
    </Panel>
  );
}
