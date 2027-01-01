"use client";

import { Check, Copy } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";

interface TemporaryPasswordDialogProps {
  email: string;
  password: string;
  onClose: () => void;
}

/** Shows a temporary password the one time it is available. */
export function TemporaryPasswordDialog({
  email,
  password,
  onClose,
}: TemporaryPasswordDialogProps) {
  const [isCopied, setIsCopied] = useState(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(password);
      setIsCopied(true);
    } catch {
      // Browsers may refuse. The password can still be selected by hand.
    }
  }

  return (
    <Dialog title="Temporary password" onClose={onClose}>
      <div className="flex flex-col gap-4">
        <p>
          Pass this on to <strong>{email}</strong>. It is shown only once, and
          has to be replaced at the first login.
        </p>
        <div className="rounded-control bg-well flex flex-wrap items-center gap-3 p-3">
          <code className="flex-1 text-lg font-semibold break-all select-all">
            {password}
          </code>
          <Button onClick={copy}>
            {isCopied ? (
              <Check size={18} aria-hidden />
            ) : (
              <Copy size={18} aria-hidden />
            )}
            {isCopied ? "Copied" : "Copy"}
          </Button>
        </div>
        <Button look="primary" className="self-end" onClick={onClose}>
          Done
        </Button>
      </div>
    </Dialog>
  );
}
