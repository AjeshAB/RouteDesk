"use client";

import { useEffect, useId, useRef, useState } from "react";

import { placePopup } from "./place-popup";

interface PopupOptions {
  /** Which edge of the button the popup lines up with. */
  align?: "start" | "end";
  /** Runs once the popup is on screen, for example to move the focus. */
  onOpened?: (popup: HTMLElement) => void;
}

/**
 * Opens something below a button: a list, a menu or a few tick boxes.
 *
 * Built on the browser's own popover. It lies above everything, so neither a
 * table nor a dialog can cut it off, and a click elsewhere or Escape closes it.
 */
export function usePopup({ align = "start", onOpened }: PopupOptions = {}) {
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  const [isOpen, setIsOpen] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    const follow = () => {
      if (trigger.current && popup.current) {
        placePopup(popup.current, trigger.current, align);
      }
    };
    // Scrolling does not bubble, so it is caught on the way down.
    window.addEventListener("scroll", follow, true);
    window.addEventListener("resize", follow);
    return () => {
      window.removeEventListener("scroll", follow, true);
      window.removeEventListener("resize", follow);
    };
  }, [isOpen, align]);

  return {
    isOpen,
    open: () => {
      if (!popup.current?.matches(":popover-open"))
        popup.current?.showPopover();
    },
    close: () => popup.current?.hidePopover(),
    /** For the button. Its click opens and closes the popup. */
    triggerProps: {
      ref: trigger,
      popoverTarget: id,
      "aria-expanded": isOpen,
      "aria-controls": id,
    },
    /** For the box with the content. Draw the content only while it is open. */
    popupProps: {
      ref: popup,
      id,
      popover: "auto" as const,
      onBeforeToggle: (event: React.ToggleEvent<HTMLDivElement>) => {
        // A popup inside this one reports here too.
        if (event.target !== event.currentTarget) return;
        const isOpening = event.newState === "open";
        if (isOpening && trigger.current) {
          placePopup(event.currentTarget, trigger.current, align);
        }
        setIsOpen(isOpening);
      },
      onToggle: (event: React.ToggleEvent<HTMLDivElement>) => {
        if (event.target !== event.currentTarget) return;
        if (event.newState === "open") onOpened?.(event.currentTarget);
      },
    },
  };
}
