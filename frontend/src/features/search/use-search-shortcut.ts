import { useEffect } from "react";

/** Calls `onOpen` on Ctrl+K, or Cmd+K on a Mac. Pass a stable function. */
export function useSearchShortcut(onOpen: () => void) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const isShortcut =
        (event.ctrlKey || event.metaKey) &&
        !event.altKey &&
        !event.shiftKey &&
        event.key.toLowerCase() === "k";
      if (!isShortcut) return;
      // Otherwise the browser jumps to its own address bar.
      event.preventDefault();
      // Leaving a half-filled form in another window would lose it.
      if (!document.querySelector("dialog[open]")) onOpen();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onOpen]);
}
