"use client";

import type { UseQueryResult } from "@tanstack/react-query";
import { ListFilter, X } from "lucide-react";
import { useState, type ReactNode } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { SearchInput } from "@/components/ui/search-input";
import type { MonitorFilterChoices } from "@/lib/api/generated";

import { NO_FILTERS, type MonitoringFilters } from "./monitoring-filters";
import { useMonitorFilters } from "./use-monitor-filters";

interface FilterBarProps {
  filters: MonitoringFilters;
  onChange: (changes: Partial<MonitoringFilters>) => void;
  /** Another list beside the filters, such as the order. */
  children?: ReactNode;
  /** The entries of the lists, where they do not come from live monitoring. */
  choices?: UseQueryResult<MonitorFilterChoices>;
}

/**
 * The search and the filters that the live view and the report share. The lists
 * stay folded up until someone wants them, so that the links come first.
 */
export function FilterBar({
  filters,
  onChange,
  children,
  choices: ownChoices,
}: FilterBarProps) {
  const monitoringChoices = useMonitorFilters(!ownChoices);
  const choices = ownChoices ?? monitoringChoices;
  const data = choices.data;
  const locations = (data?.locations ?? []).filter(
    ({ project_id }) => !filters.project || project_id === filters.project,
  );
  const lists = [
    {
      name: "project",
      label: "Project",
      anyLabel: "All projects",
      options: data?.projects,
    },
    {
      name: "location",
      label: "Location",
      anyLabel: "All locations",
      options: locations.map(({ id, name }) => ({ value: id, label: name })),
    },
    {
      name: "region",
      label: "State",
      anyLabel: "All states",
      options: data?.regions,
    },
    { name: "isp", label: "ISP", anyLabel: "All ISPs", options: data?.isps },
    { name: "role", label: "Role", anyLabel: "Any role", options: data?.roles },
    {
      name: "connection",
      label: "Connection",
      anyLabel: "Any connection",
      options: data?.connection_types,
    },
  ] as const;
  // The search is always in view, so it does not count here.
  const chosen = lists.filter(({ name }) => filters[name] !== "").length;
  const [isOpen, setIsOpen] = useState(chosen > 0);
  return (
    <>
      <ErrorAlert error={choices.error} />
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by ISP, location, city, circuit or IP"
          value={filters.search}
          onChange={(search) => onChange({ search })}
        />
        {children}
        <Button
          icon={ListFilter}
          aria-expanded={isOpen}
          onClick={() => setIsOpen(!isOpen)}
        >
          Filters{chosen > 0 && ` (${chosen})`}
        </Button>
        {(chosen > 0 || filters.search !== "") && (
          <Button icon={X} look="quiet" onClick={() => onChange(NO_FILTERS)}>
            Clear
          </Button>
        )}
      </div>
      {isOpen && (
        <div className="grid grid-cols-2 gap-3 md:grid-cols-3 2xl:grid-cols-6">
          {lists.map(
            ({ name, label, anyLabel, options = [] }) =>
              // A list with one entry would change nothing.
              (options.length > 1 || filters[name]) && (
                <FilterSelect
                  key={name}
                  className="w-full"
                  label={label}
                  anyLabel={anyLabel}
                  options={options}
                  value={filters[name]}
                  onChange={(value) =>
                    onChange({
                      [name]: value,
                      // A location belongs to one project.
                      ...(name === "project" && { location: "" }),
                    })
                  }
                />
              ),
          )}
        </div>
      )}
    </>
  );
}
