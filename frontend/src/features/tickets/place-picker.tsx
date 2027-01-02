"use client";

import { Pencil } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { useCan } from "@/features/auth/current-user-provider";
import { LinkSearch } from "@/features/links/link-search";
import { LocationSearch } from "@/features/locations/location-search";
import { ProjectSearch } from "@/features/projects/project-search";

import type { Place } from "./place";

/** Chooses the link, location or project that a ticket is about. */
export function PlacePicker({
  value,
  isRequired = false,
  error,
  onChange,
}: {
  value: Place | null;
  isRequired?: boolean;
  error?: string;
  onChange: (place: Place | null) => void;
}) {
  const kinds = [
    { value: "link", label: "An ISP link", isOpen: useCan("links.view") },
    {
      value: "location",
      label: "A location",
      isOpen: useCan("locations.view"),
    },
    { value: "project", label: "A project", isOpen: useCan("projects.view") },
  ].filter((kind) => kind.isOpen);
  const [kind, setKind] = useState("");
  const pick = (id: string, name: string) =>
    onChange({ kind: kind as Place["kind"], id, name });

  return (
    <Panel
      title="What is it about?"
      description="A link brings its location and project along."
    >
      {value ? (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <span className="font-medium">{value.name}</span>
          <Button icon={Pencil} onClick={() => onChange(null)}>
            Change
          </Button>
        </div>
      ) : (
        <>
          <SelectField
            label="It is about"
            required={isRequired}
            error={error}
            emptyLabel={isRequired ? "Choose" : "Nothing in particular"}
            options={kinds}
            value={kind}
            onChange={setKind}
          />
          {kind === "link" && <LinkSearch onPick={pick} />}
          {kind === "location" && <LocationSearch onPick={pick} />}
          {kind === "project" && (
            <ProjectSearch onPick={({ id, name }) => pick(id, name)} />
          )}
        </>
      )}
    </Panel>
  );
}
