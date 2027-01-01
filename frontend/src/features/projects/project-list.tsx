"use client";

import { DataTable, type Column } from "@/components/ui/data-table";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FilterSelect } from "@/components/ui/filter-select";
import { Loading } from "@/components/ui/loading";
import { Pagination } from "@/components/ui/pagination";
import { Panel } from "@/components/ui/panel";
import { SearchInput } from "@/components/ui/search-input";
import { TextLink } from "@/components/ui/text-link";
import type { Project, ProjectStatus } from "@/lib/api/generated";
import { useDebouncedValue } from "@/lib/use-debounced-value";
import { useListFilters } from "@/lib/use-list-filters";

import { PROJECT_STATUSES, ProjectStatusBadge } from "./project-status";
import { useProjects } from "./use-projects";

const COLUMNS: Column<Project>[] = [
  {
    header: "Project",
    render: (project) => (
      <>
        <TextLink href={`/operations/projects/${project.id}`}>
          {project.name}
        </TextLink>
        <span className="text-ink-muted block text-sm">{project.code}</span>
      </>
    ),
  },
  {
    header: "Status",
    render: (project) => <ProjectStatusBadge status={project.status} />,
  },
  { header: "Locations", render: (project) => project.location_count },
  { header: "Links", render: (project) => project.link_count },
];

/** All projects, with search and a filter. */
export function ProjectList() {
  const { filters, setFilter, page, setPage } = useListFilters({
    search: "",
    status: "",
  });
  const projects = useProjects({
    search: useDebouncedValue(filters.search) || undefined,
    status: (filters.status as ProjectStatus) || undefined,
    page,
  });
  return (
    <Panel>
      <div className="flex flex-wrap gap-3">
        <SearchInput
          label="Search by name or code"
          value={filters.search}
          onChange={(text) => setFilter("search", text)}
        />
        <FilterSelect
          label="Status"
          anyLabel="Any status"
          options={PROJECT_STATUSES}
          value={filters.status}
          onChange={(status) => setFilter("status", status)}
        />
      </div>
      {projects.isPending && <Loading />}
      <ErrorAlert error={projects.error} />
      {projects.data && (
        <>
          <DataTable
            caption="Projects"
            columns={COLUMNS}
            rows={projects.data.items}
            rowKey={(project) => project.id}
            emptyMessage="No projects match."
          />
          <Pagination
            page={projects.data.page}
            pageSize={projects.data.page_size}
            total={projects.data.total}
            onChange={setPage}
          />
        </>
      )}
    </Panel>
  );
}
