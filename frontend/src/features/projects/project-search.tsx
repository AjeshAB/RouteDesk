"use client";

import { useState } from "react";

import { ErrorAlert } from "@/components/ui/error-alert";
import { SearchPicker } from "@/components/ui/search-picker";
import type { UserProject } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";

import { useProjects } from "./use-projects";

interface ProjectSearchProps {
  /** Ids that were picked already, and are left out. */
  excludedIds?: string[];
  onPick: (project: UserProject) => void;
}

/** Finds one project by name or code. */
export function ProjectSearch({
  excludedIds = [],
  onPick,
}: ProjectSearchProps) {
  const [search, setSearch] = useState("");
  const projects = useProjects({
    search: useDebouncedValue(search) || undefined,
    page_size: 10,
  });
  return (
    <>
      <ErrorAlert error={projects.error} />
      <SearchPicker
        label="Search for a project"
        search={search}
        onSearch={setSearch}
        results={projects.data?.items
          .filter((project) => !excludedIds.includes(project.id))
          .map((project) => ({
            id: project.id,
            label: project.name,
            description: project.code,
          }))}
        emptyMessage="No projects match."
        onPick={({ id, label }) => onPick({ id, name: label })}
      />
    </>
  );
}
