import { Sparkles } from "lucide-react";

/** Shown while the answer is on its way, instead of a spinner. */
export function SearchThinking({ what }: { what: string }) {
  return (
    <p
      role="status"
      className="late-fade-in flex items-center gap-2 px-3 py-2 font-medium"
    >
      <Sparkles size={18} aria-hidden className="text-brand pulse-dot" />
      <span className="shimmer-text">Looking through {what}…</span>
    </p>
  );
}
