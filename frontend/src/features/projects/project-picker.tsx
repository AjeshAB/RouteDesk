"use client";

import { X } from "lucide-react";

import type { UserProject } from "@/lib/api/generated";

import { ProjectSearch } from "./project-search";

interface ProjectPickerProps {
  selected: UserProject[];
  isDisabled?: boolean;
  /** What it means that none is chosen. */
  emptyMessage?: string;
  onChange: (projects: UserProject[]) => void;
}

/** Chooses several projects. */
export function ProjectPicker({
  selected,
  isDisabled = false,
  emptyMessage = "No projects chosen yet.",
  onChange,
}: ProjectPickerProps) {
  return (
    <div className="flex flex-col gap-3">
      {selected.length === 0 ? (
        <p className="text-ink-muted">{emptyMessage}</p>
      ) : (
        <ul className="flex flex-wrap gap-2">
          {selected.map((project) => (
            <li
              key={project.id}
              className="rounded-control bg-brand-soft text-brand-dark flex min-h-9 items-center gap-1 pr-1 pl-3 font-semibold"
            >
              {project.name}
              {!isDisabled && (
                <button
                  type="button"
                  aria-label={`Remove ${project.name}`}
                  onClick={() =>
                    onChange(selected.filter((item) => item.id !== project.id))
                  }
                  className="grid size-8 place-items-center"
                >
                  <X size={16} aria-hidden />
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {!isDisabled && (
        <ProjectSearch
          excludedIds={selected.map((project) => project.id)}
          onPick={(project) => onChange([...selected, project])}
        />
      )}
    </div>
  );
}
