"use client";

import { SelectField } from "@/components/ui/select-field";

import { useWrittenReplies } from "./use-written-replies";

interface SavedReplyPickerProps {
  ticketId: string;
  /** Gets the text, filled in for the ticket. */
  onPick: (text: string) => void;
}

/** Offers the ready-made answers. The chosen one can still be changed. */
export function SavedReplyPicker({ ticketId, onPick }: SavedReplyPickerProps) {
  const replies = useWrittenReplies(ticketId).data ?? [];
  if (replies.length === 0) return null;
  return (
    <SelectField
      label="Saved reply"
      emptyLabel="Choose one to start from"
      options={replies.map(({ id, name }) => ({ value: id, label: name }))}
      // Picking is an action, so the list goes back to its first entry.
      value=""
      onChange={(id) => {
        const reply = replies.find((item) => item.id === id);
        if (reply) onPick(reply.body);
      }}
    />
  );
}
