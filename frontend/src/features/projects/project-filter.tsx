"use client";

import { FolderOpen, X } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { useCan } from "@/features/auth/current-user-provider";

import { ProjectSearch } from "./project-search";
import { useProject } from "./use-project";

/**
 * Narrows a list down to one project. There can be too many for a drop-down
 * list. Hidden from people who cannot list projects.
 */
export function ProjectFilter({
  value,
  onChange,
}: {
  /** Id of the project, or empty for all. */
  value: string;
  onChange: (id: string) => void;
}) {
  const [isOpen, setIsOpen] = useState(false);
  if (!useCan("projects.view")) return null;
  return (
    <div className="flex gap-1">
      <Button icon={FolderOpen} onClick={() => setIsOpen(true)}>
        {value ? <ProjectName id={value} /> : "All projects"}
      </Button>
      {value && (
        <Button
          look="quiet"
          aria-label="Show all projects"
          onClick={() => onChange("")}
        >
          <X size={18} aria-hidden />
        </Button>
      )}
      {isOpen && (
        <Dialog
          title="Choose a project"
          placement="top"
          onClose={() => setIsOpen(false)}
        >
          <ProjectSearch
            onPick={({ id }) => {
              onChange(id);
              setIsOpen(false);
            }}
          />
        </Dialog>
      )}
    </div>
  );
}

function ProjectName({ id }: { id: string }) {
  const project = useProject(id);
  return <>Project: {project.data?.name ?? "…"}</>;
}
