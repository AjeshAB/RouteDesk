const KEY = "border-line rounded-md border px-1.5 font-sans text-xs";

/** The keys that work in the search, for those who like the keyboard. */
export function SearchFooter() {
  return (
    <div
      aria-hidden
      className="border-line text-ink-muted mt-3 hidden flex-wrap items-center gap-x-4 gap-y-1 border-t pt-3 text-xs sm:flex"
    >
      <span>
        <kbd className={KEY}>↑</kbd> <kbd className={KEY}>↓</kbd> to move
      </span>
      <span>
        <kbd className={KEY}>↵</kbd> to open
      </span>
      <span>
        <kbd className={KEY}>⌫</kbd> on an empty box clears the chip
      </span>
      <span>
        <kbd className={KEY}>Esc</kbd> to close
      </span>
      <span className="ml-auto">Words in “quotes” are searched as typed.</span>
    </div>
  );
}
