"use client";

import { Check, Link2 } from "lucide-react";
import { useEffect, useState } from "react";

import { ICON_BUTTON_LOOK } from "./icon-button-look";

/**
 * Copies the full address of a page of this site, to send to a colleague, and
 * shows a tick for a moment afterwards.
 */
export function CopyLinkButton({
  path,
  label,
}: {
  /** The page, such as "/operations/tickets/…". */
  path: string;
  /** Says what is copied, such as "Copy link to this ticket". */
  label: string;
}) {
  const [isCopied, setIsCopied] = useState(false);

  useEffect(() => {
    if (!isCopied) return;
    const timer = window.setTimeout(() => setIsCopied(false), 2000);
    return () => window.clearTimeout(timer);
  }, [isCopied]);

  async function copy() {
    try {
      await navigator.clipboard.writeText(`${window.location.origin}${path}`);
      setIsCopied(true);
    } catch {
      // Without the clipboard, the address bar still holds the address.
    }
  }

  const shown = isCopied ? "Link copied" : label;
  return (
    <button
      type="button"
      aria-label={shown}
      title={shown}
      onClick={copy}
      className={ICON_BUTTON_LOOK}
    >
      {isCopied ? (
        <Check size={17} aria-hidden className="text-brand" />
      ) : (
        <Link2 size={17} aria-hidden />
      )}
    </button>
  );
}
