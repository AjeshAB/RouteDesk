"use client";

import { Check, Copy, Download } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";

/**
 * Backup codes, the one time they are shown, with ways to keep them somewhere
 * safe.
 */
export function BackupCodes({ codes }: { codes: string[] }) {
  const [isCopied, setIsCopied] = useState(false);
  const text = codes.join("\n");

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setIsCopied(true);
    } catch {
      // Browsers may refuse. The codes can still be selected by hand.
    }
  }

  function download() {
    const file = new Blob(
      [`RouteDesk backup codes. Each one works once.\n\n${text}\n`],
      { type: "text/plain" },
    );
    const link = document.createElement("a");
    link.href = URL.createObjectURL(file);
    link.download = "routedesk-backup-codes.txt";
    link.click();
    URL.revokeObjectURL(link.href);
  }

  return (
    <div className="flex flex-col gap-3">
      <p>
        Keep these codes somewhere safe, such as a password manager. Each one
        lets you log in once without your phone. They are shown only now.
      </p>
      <ul className="rounded-control bg-well grid grid-cols-2 gap-x-4 gap-y-1.5 p-3 font-mono text-lg font-semibold select-all">
        {codes.map((code) => (
          <li key={code}>{code}</li>
        ))}
      </ul>
      <div className="flex flex-wrap gap-2">
        <Button icon={isCopied ? Check : Copy} onClick={copy}>
          {isCopied ? "Copied" : "Copy"}
        </Button>
        <Button icon={Download} onClick={download}>
          Download
        </Button>
      </div>
    </div>
  );
}
