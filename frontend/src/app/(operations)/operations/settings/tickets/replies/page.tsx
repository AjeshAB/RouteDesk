import type { Metadata } from "next";

import { PageHeader } from "@/components/ui/page-header";
import { SavedRepliesPanel } from "@/features/saved-replies/saved-replies-panel";

export const metadata: Metadata = { title: "Saved replies" };

/** Ready-made answers for customers. */
export default function SavedRepliesPage() {
  return (
    <>
      <PageHeader
        title="Saved replies"
        description="Answers that can be used again."
      />
      <SavedRepliesPanel />
    </>
  );
}
