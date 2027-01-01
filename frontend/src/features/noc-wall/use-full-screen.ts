"use client";

import {
  useEffect,
  useState,
  useSyncExternalStore,
  type RefObject,
} from "react";

/** What the browser allows does not change while the page is open. */
const neverChanges = () => () => {};

/**
 * Shows an element alone on the whole screen, as a wall display wants it, and
 * follows the browser when someone leaves with Escape.
 */
export function useFullScreen(ref: RefObject<HTMLElement | null>) {
  const [isFull, setIsFull] = useState(false);
  useEffect(() => {
    const follow = () =>
      setIsFull(
        document.fullscreenElement !== null &&
          document.fullscreenElement === ref.current,
      );
    document.addEventListener("fullscreenchange", follow);
    return () => document.removeEventListener("fullscreenchange", follow);
  }, [ref]);
  const isPossible = useSyncExternalStore(
    neverChanges,
    () => document.fullscreenEnabled,
    // The server cannot know, so the button comes a moment later.
    () => false,
  );
  return {
    isFull,
    /** Whether the browser allows it at all, which some phones do not. */
    isPossible,
    toggle: () => {
      if (document.fullscreenElement) void document.exitFullscreen();
      else void ref.current?.requestFullscreen();
    },
  };
}
