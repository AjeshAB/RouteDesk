"use client";

import {
  ArrowDownWideNarrow,
  ArrowUpNarrowWide,
  Columns3,
  Download,
  LayoutList,
  ListFilter,
  SquareKanban,
} from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { FilterSelect } from "@/components/ui/filter-select";
import { SearchInput } from "@/components/ui/search-input";
import type { TicketField, TicketLayout } from "@/lib/api/generated";

import { DisplayDialog } from "./display-dialog";
import { FilterPanel } from "./filter-panel";
import type { ViewSettings } from "./view-settings";

interface ViewToolbarProps {
  settings: ViewSettings;
  fields: TicketField[];
  /** The field that gives the board its columns. */
  boardBy: TicketField;
  isExporting: boolean;
  onChange: (part: Partial<ViewSettings>) => void;
  onExport: () => void;
}

const LAYOUTS: {
  layout: TicketLayout;
  label: string;
  icon: typeof Columns3;
}[] = [
  { layout: "list", label: "List", icon: LayoutList },
  { layout: "board", label: "Board", icon: SquareKanban },
];

/** Turns fields into entries of a drop-down list. */
function choices(fields: TicketField[]) {
  return fields.map(({ key, label }) => ({ value: key, label }));
}

/** Search, filters, order, groups and everything else that shapes a view. */
export function ViewToolbar({
  settings,
  fields,
  boardBy,
  isExporting,
  onChange,
  onExport,
}: ViewToolbarProps) {
  const [isFiltering, setIsFiltering] = useState(false);
  const [isChoosing, setIsChoosing] = useState(false);
  const { query, layout } = settings;
  const isBoard = layout === "board";
  const groups = fields.filter((field) => field.can_group);
  const DirectionIcon = query.sort?.is_descending
    ? ArrowDownWideNarrow
    : ArrowUpNarrowWide;
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap gap-2">
        <div
          role="group"
          aria-label="Layout"
          className="rounded-control border-line flex border p-0.5"
        >
          {LAYOUTS.map(({ layout: name, label, icon: Icon }) => (
            <button
              key={name}
              type="button"
              aria-pressed={layout === name}
              onClick={() => onChange({ layout: name })}
              className="aria-pressed:bg-brand-soft aria-pressed:text-brand-dark inline-flex min-h-10 items-center gap-2 rounded-xl px-3 font-semibold lg:min-h-8.5"
            >
              <Icon size={16} aria-hidden />
              {label}
            </button>
          ))}
        </div>
        <SearchInput
          label="Search by number, subject, place or circuit"
          value={query.search ?? ""}
          onChange={(search) => onChange({ query: { ...query, search } })}
        />
        <Button
          aria-expanded={isFiltering}
          onClick={() => setIsFiltering(!isFiltering)}
        >
          <ListFilter size={16} aria-hidden />
          Filters
          {query.conditions.length > 0 && ` (${query.conditions.length})`}
        </Button>
      </div>
      {isFiltering && (
        <FilterPanel
          fields={fields}
          value={query.conditions}
          onChange={(conditions) =>
            onChange({ query: { ...query, conditions } })
          }
        />
      )}
      <div className="flex flex-wrap gap-2">
        {isBoard ? (
          <FilterSelect
            label="Columns of the board"
            anyLabel="Columns: Status"
            options={choices(groups.filter(({ key }) => key !== "status")).map(
              ({ value, label }) => ({ value, label: `Columns: ${label}` }),
            )}
            value={boardBy.key === "status" ? "" : boardBy.key}
            onChange={(key) =>
              // Order and hidden columns belong to the old field.
              onChange({
                board_by: key || null,
                column_order: [],
                hidden_columns: [],
              })
            }
          />
        ) : (
          <FilterSelect
            label="Group by"
            anyLabel="No groups"
            options={choices(groups).map(({ value, label }) => ({
              value,
              label: `Group by ${label}`,
            }))}
            value={settings.group_by ?? ""}
            onChange={(key) => onChange({ group_by: key || null })}
          />
        )}
        <FilterSelect
          label="Sort by"
          anyLabel="Newest first"
          options={choices(fields.filter((field) => field.can_sort)).map(
            ({ value, label }) => ({ value, label: `Sort by ${label}` }),
          )}
          value={query.sort?.field ?? ""}
          onChange={(field) =>
            onChange({
              query: {
                ...query,
                sort: field ? { field, is_descending: false } : null,
              },
            })
          }
        />
        {query.sort && (
          <Button
            aria-label={
              query.sort.is_descending
                ? "Sorted from last to first. Turn around."
                : "Sorted from first to last. Turn around."
            }
            onClick={() =>
              query.sort &&
              onChange({
                query: {
                  ...query,
                  sort: {
                    ...query.sort,
                    is_descending: !query.sort.is_descending,
                  },
                },
              })
            }
          >
            <DirectionIcon size={18} aria-hidden />
          </Button>
        )}
        <Button onClick={() => setIsChoosing(true)}>
          <Columns3 size={16} aria-hidden />
          {isBoard ? "Cards and columns" : "Columns"}
        </Button>
        <Button isBusy={isExporting} onClick={onExport}>
          <Download size={16} aria-hidden />
          Excel
        </Button>
      </div>
      {isChoosing && (
        <DisplayDialog
          settings={settings}
          fields={fields}
          boardBy={boardBy}
          onChange={onChange}
          onClose={() => setIsChoosing(false)}
        />
      )}
    </div>
  );
}
