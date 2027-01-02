"use client";

import { ArrowLeft, Download, MapPin } from "lucide-react";
import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { ButtonLink } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { FileField } from "@/components/ui/file-field";
import { Loading } from "@/components/ui/loading";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { useProject } from "@/features/projects/use-project";
import { ApiError } from "@/lib/api/api-error";

import { describeCounts } from "./describe-counts";
import { ImportCheck } from "./import-check";
import { useImportSites } from "./use-import-sites";
import { usePreviewImport } from "./use-preview-import";

/** Page body for adding many locations and links from a spreadsheet. */
export function SiteImportPage({ projectId }: { projectId: string }) {
  const project = useProject(projectId);
  const [file, setFile] = useState<File | null>(null);
  const preview = usePreviewImport(projectId);
  const sites = useImportSites(projectId);
  const projectPath = `/operations/projects/${projectId}`;
  const fileError = preview.error && ApiError.from(preview.error).fields.file;

  async function check(picked: File) {
    // A copy, so that what is imported is what was checked, even if someone
    // saves the file again in between.
    const copy = new File([await picked.arrayBuffer()], picked.name);
    setFile(copy);
    sites.reset();
    preview.mutate(copy);
  }

  if (!project.data) {
    return project.error ? <ErrorAlert error={project.error} /> : <Loading />;
  }
  return (
    <>
      <PageHeader
        title="Import locations"
        description={`Add many locations and ISP links to ${project.data.name} at once.`}
        actions={
          <ButtonLink icon={ArrowLeft} href={projectPath}>
            Back to project
          </ButtonLink>
        }
      />
      {sites.data ? (
        <Panel title="Import finished">
          <Alert tone="good">{`Added ${describeCounts(sites.data)}.`}</Alert>
          <div>
            <ButtonLink icon={MapPin} look="primary" href={projectPath}>
              See the locations
            </ButtonLink>
          </div>
        </Panel>
      ) : (
        <>
          <Panel
            title="1. Fill in the template"
            description="It has a column for every detail, with lists to pick from. Only the location name is required. Each ISP link gets a row of its own."
          >
            <div>
              <ButtonLink
                icon={Download}
                href={`/api/projects/${projectId}/site-import/template`}
                prefetch={false}
                download
              >
                Download template
              </ButtonLink>
            </div>
          </Panel>
          <Panel
            title="2. Choose the filled-in file"
            description="RouteDesk checks it first and shows what it will add."
          >
            <FileField
              label="Excel file"
              hint="An .xlsx file with up to 500 rows."
              accept=".xlsx"
              error={fileError ?? undefined}
              disabled={preview.isPending || sites.isPending}
              onPick={([picked]) => picked && void check(picked)}
            />
            {preview.isPending && <Loading />}
            {!fileError && <ErrorAlert error={preview.error} />}
          </Panel>
          {file && preview.data && (
            <ImportCheck
              preview={preview.data}
              isBusy={sites.isPending}
              error={sites.error}
              onImport={() => sites.mutate(file)}
            />
          )}
        </>
      )}
    </>
  );
}
