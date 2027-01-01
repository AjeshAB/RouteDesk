"use client";

import { useRouter } from "next/navigation";

import { Checkbox } from "@/components/ui/checkbox";
import { ErrorAlert } from "@/components/ui/error-alert";
import { PageHeader } from "@/components/ui/page-header";
import { Panel } from "@/components/ui/panel";
import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import { LocationSearch } from "@/features/locations/location-search";
import { useLocation } from "@/features/locations/use-location";
import { ApiError } from "@/lib/api/api-error";
import { useFormState } from "@/lib/use-form-state";

import { LinkForm } from "./link-form";
import { useCreateLink } from "./use-create-link";

const STARTS = [
  { value: "new", label: "It still has to be installed" },
  { value: "installed", label: "It works already" },
];

/** Page body for adding a link. Asks for the location first if none is given. */
export function LinkCreator({ locationId }: { locationId?: string }) {
  const router = useRouter();
  if (locationId) return <NewLinkForm locationId={locationId} />;
  return (
    <>
      <PageHeader title="New link" />
      <Panel title="Which location is it for?">
        <LocationSearch
          onPick={(id) => router.push(`/operations/links/new?location=${id}`)}
        />
      </Panel>
    </>
  );
}

function NewLinkForm({ locationId }: { locationId: string }) {
  const router = useRouter();
  const location = useLocation(locationId);
  const create = useCreateLink();
  const [start, setStart] = useFormState({
    kind: "new",
    live_on: "",
    hasTicket: true,
  });
  const isInstalled = start.kind === "installed";
  const error = create.error ? ApiError.from(create.error) : null;
  return (
    <>
      <PageHeader
        title="New link"
        description={
          location.data &&
          `At ${location.data.name}, ${location.data.project_name}.`
        }
      />
      <ErrorAlert error={location.error} />
      <LinkForm
        initial={{ isp_id: "" }}
        submitLabel="Add link"
        cancelHref={`/operations/locations/${locationId}`}
        isBusy={create.isPending}
        error={create.error}
        onSubmit={(link) =>
          create.mutate(
            {
              location_id: locationId,
              is_installed: isInstalled,
              live_on: (isInstalled && start.live_on) || null,
              raise_ticket: !isInstalled && start.hasTicket,
              link,
            },
            {
              onSuccess: ({ id }) => router.push(`/operations/links/${id}`),
            },
          )
        }
      >
        <Panel title="Where does this link stand?">
          <div className="grid gap-4 md:grid-cols-2">
            <SelectField
              label="Status"
              options={STARTS}
              value={start.kind}
              onChange={(kind) => setStart("kind", kind)}
            />
            {isInstalled && (
              <TextField
                label="Live since"
                hint="Leave empty for today."
                type="date"
                error={error?.fields.live_on}
                value={start.live_on}
                onChange={(day) => setStart("live_on", day)}
              />
            )}
          </div>
          {!isInstalled && (
            <Checkbox
              label="Raise a ticket for this connection"
              description="It follows the link from team to team, and is closed when the link is live."
              isChecked={start.hasTicket}
              onChange={(hasTicket) => setStart("hasTicket", hasTicket)}
            />
          )}
        </Panel>
      </LinkForm>
    </>
  );
}
