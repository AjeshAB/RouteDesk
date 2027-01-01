"use client";

import { Search } from "lucide-react";
import { useCallback, useState, useSyncExternalStore } from "react";

import { SearchDialog } from "./search-dialog";
import { useSearchShortcut } from "./use-search-shortcut";

/** The keyboard does not change while the page is open. */
const neverChanges = () => () => {};

/** Opens the search over everything, also with Ctrl+K or Cmd+K. */
export function SearchButton() {
  const [isOpen, setIsOpen] = useState(false);
  useSearchShortcut(useCallback(() => setIsOpen(true), []));
  const shortcut = useSyncExternalStore(
    neverChanges,
    () => (/Mac|iPhone|iPad/.test(navigator.userAgent) ? "⌘K" : "Ctrl K"),
    // The server does not know which keyboard it is.
    () => "",
  );
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        aria-keyshortcuts="Control+K Meta+K"
        onClick={() => setIsOpen(true)}
        className="rounded-control border-line-strong text-ink-muted hover:bg-well flex min-h-11 min-w-0 flex-1 basis-56 items-center gap-2 border px-3.5 text-left md:max-w-xs lg:min-h-9"
      >
        <Search size={18} aria-hidden className="shrink-0" />
        <span className="flex-1 truncate">Search everything</span>
        <kbd
          aria-hidden
          className="border-line hidden rounded-md border px-1.5 font-sans text-sm sm:inline"
        >
          {shortcut}
        </kbd>
      </button>
      {isOpen && <SearchDialog onClose={() => setIsOpen(false)} />}
    </>
  );
}
