"use client";

import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { SettingsList } from "@/components/ui/settings-list";

import { DeleteSavedReply } from "./delete-saved-reply";
import { useSavedReplies } from "./use-saved-replies";
import { SavedReplyDialog } from "./saved-reply-dialog";

/** Every ready-made answer. */
export function SavedRepliesPanel() {
  const { data, error } = useSavedReplies();
  if (!data) return error ? <ErrorAlert error={error} /> : <Loading />;
  return (
    <SettingsList
      title="Saved replies"
      description="Ready-made answers to pick when you reply. Customers never see their names."
      emptyMessage="There are no saved replies yet."
      items={data}
      render={(item) => (
        <>
          <span className="font-medium">{item.name}</span>
          <span className="text-ink-muted line-clamp-1 text-sm">
            {item.body}
          </span>
        </>
      )}
      renderActions={(item) => (
        <DeleteSavedReply id={item.id} name={item.name} />
      )}
      renderDialog={(props) => <SavedReplyDialog {...props} />}
    />
  );
}
