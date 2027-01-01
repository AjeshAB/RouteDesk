import type { Metadata } from "next";

import { SavedRepliesPanel } from "@/features/saved-replies/saved-replies-panel";

export const metadata: Metadata = { title: "Saved replies" };

/** Ready-made answers for customers. */
export default function SavedRepliesPage() {
  return <SavedRepliesPanel />;
}
