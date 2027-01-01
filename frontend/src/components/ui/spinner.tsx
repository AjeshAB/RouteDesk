import { classNames } from "@/lib/class-names";

/**
 * A small turning ring that shows work is under way. It takes the size and
 * colour of the text around it, and is hidden from screen readers, because the
 * text next to it says what is happening.
 */
export function Spinner({ className }: { className?: string }) {
  return <span aria-hidden className={classNames("spinner", className)} />;
}
