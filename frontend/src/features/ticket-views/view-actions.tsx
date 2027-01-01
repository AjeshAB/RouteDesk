"use client";

import { Pin, PinOff } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { DeleteButton } from "@/components/ui/delete-button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { useCan, useCurrentUser } from "@/features/auth/current-user-provider";
import type { TicketView } from "@/lib/api/generated";

import { useDeleteTicketView } from "./use-delete-ticket-view";
import { usePinTicketView } from "./use-pin-ticket-view";
import { useSaveTicketView } from "./use-save-ticket-view";
import { ViewDialog } from "./view-dialog";
import type { ViewSettings } from "./view-settings";

interface ViewActionsProps {
  view: TicketView;
  /** What is on screen, which can differ from what was saved. */
  settings: ViewSettings;
  isChanged: boolean;
  onOpen: (id: string) => void;
  /** Opens the first view, after this one is gone. */
  onDeleted: () => void;
}

/** Saving, renaming, pinning and removing the open view. */
export function ViewActions({
  view,
  settings,
  isChanged,
  onOpen,
  onDeleted,
}: ViewActionsProps) {
  const me = useCurrentUser().id;
  const canShare = useCan("tickets.share_views");
  const save = useSaveTicketView(view.id);
  const pin = usePinTicketView(view.id);
  const removal = useDeleteTicketView(view.id);
  const [dialog, setDialog] = useState<"new" | "edit" | null>(null);
  const canChange = view.is_shared ? canShare : view.owner_id === me;
  const PinIcon = view.is_pinned ? PinOff : Pin;
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        {isChanged && (
          <>
            <span className="text-ink-muted px-1">This view was changed.</span>
            {canChange && (
              <Button
                look="primary"
                isBusy={save.isPending}
                onClick={() =>
                  save.mutate(
                    { name: view.name, is_shared: view.is_shared, settings },
                    { onSuccess: () => onOpen(view.id) },
                  )
                }
              >
                Save changes
              </Button>
            )}
            <Button onClick={() => onOpen(view.id)}>Undo changes</Button>
          </>
        )}
        <Button onClick={() => setDialog("new")}>Save as new view</Button>
        <Button
          isBusy={pin.isPending}
          onClick={() => pin.mutate(!view.is_pinned)}
        >
          <PinIcon size={16} aria-hidden />
          {view.is_pinned ? "Take out of menu" : "Pin to menu"}
        </Button>
        {canChange && (
          <>
            <Button onClick={() => setDialog("edit")}>Rename or share</Button>
            <DeleteButton
              noun="view"
              name={view.name}
              removal={removal}
              onDeleted={onDeleted}
            >
              {view.is_shared
                ? "It is gone for all staff. The tickets in it stay."
                : "The tickets in it stay."}
            </DeleteButton>
          </>
        )}
      </div>
      <ErrorAlert error={save.error ?? pin.error} />
      {dialog && (
        <ViewDialog
          view={dialog === "edit" ? view : undefined}
          settings={settings}
          onClose={() => setDialog(null)}
          onSaved={(saved) => {
            setDialog(null);
            onOpen(saved.id);
          }}
        />
      )}
    </div>
  );
}
