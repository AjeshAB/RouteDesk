import { Spinner } from "./spinner";

/**
 * Stands in for content that is on its way. It fades in only after a moment,
 * so that quick answers do not make the page flicker.
 */
export function Loading() {
  return (
    <p
      role="status"
      className="late-fade-in text-ink-muted flex items-center justify-center gap-2 py-8"
    >
      <Spinner />
      Loading…
    </p>
  );
}
