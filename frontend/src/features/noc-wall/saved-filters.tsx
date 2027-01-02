"use client";

import { BookmarkPlus, Save } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Select } from "@/components/ui/select";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { WallFilter } from "@/lib/api/generated";

import { SaveFilterDialog } from "./save-filter-dialog";
import { useDeleteWallFilter } from "./use-delete-wall-filter";
import { useWallFilters } from "./use-wall-filters";
import {
  fromSettings,
  isChanged,
  NO_WALL_FILTERS,
  toSettings,
  type WallFilters,
} from "./wall-filters";

interface SavedFiltersProps {
  filters: WallFilters;
  onChange: (filters: WallFilters) => void;
}

/** Chooses, saves, changes and removes saved filters of the wall. */
export function SavedFilters({ filters, onChange }: SavedFiltersProps) {
  const saved = useWallFilters();
  const user = useCurrentUser();
  const canShare = useCan("noc_wall.share_filters");
  const [dialog, setDialog] = useState<"new" | "change" | null>(null);
  const list = saved.data ?? [];
  const chosen = list.find(({ id }) => id === filters.saved);
  const canChange =
    chosen !== undefined &&
    (chosen.is_shared ? canShare : chosen.owner_id === user.id);
  const shared = list.filter(({ is_shared }) => is_shared);
  const own = list.filter(({ is_shared }) => !is_shared);
  const choose = (filter: WallFilter) =>
    onChange(fromSettings(filter.settings, filter.id));
  return (
    <div className="flex flex-wrap items-center gap-2">
      <ErrorAlert error={saved.error} />
      <Select
        aria-label="Saved filter"
        className="sm:max-w-64"
        value={chosen?.id ?? ""}
        onChange={(id) => {
          const next = list.find((item) => item.id === id);
          if (next) choose(next);
          else onChange(NO_WALL_FILTERS);
        }}
        emptyLabel="All projects"
        options={[
          ...shared.map(({ id, name }) => ({
            value: id,
            label: name,
            group: "Shared",
          })),
          ...own.map(({ id, name }) => ({
            value: id,
            label: name,
            group: "Mine",
          })),
        ]}
      />
      {chosen && canChange && isChanged(filters, chosen.settings) && (
        <Button icon={Save} onClick={() => setDialog("change")}>
          Update saved filter
        </Button>
      )}
      <Button icon={BookmarkPlus} onClick={() => setDialog("new")}>
        Save filters
      </Button>
      {chosen && canChange && (
        <RemoveFilter
          filter={chosen}
          onDeleted={() => onChange({ ...filters, saved: "" })}
        />
      )}
      {dialog && (
        <SaveFilterDialog
          filter={dialog === "change" ? chosen : undefined}
          settings={toSettings(filters)}
          onClose={() => setDialog(null)}
          onSaved={(filter) => {
            setDialog(null);
            choose(filter);
          }}
        />
      )}
    </div>
  );
}

/** Removes a saved filter after asking. */
function RemoveFilter({
  filter,
  onDeleted,
}: {
  filter: WallFilter;
  onDeleted: () => void;
}) {
  const removal = useDeleteWallFilter(filter.id);
  return (
    <DeleteButton
      noun="saved filter"
      name={filter.name}
      removal={removal}
      onDeleted={onDeleted}
    >
      {filter.is_shared
        ? "Nobody can choose it any more. The wall itself stays as it is."
        : "The wall itself stays as it is."}
    </DeleteButton>
  );
}
