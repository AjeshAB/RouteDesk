import { ChevronDown } from "lucide-react";
import type { ReactNode } from "react";

import { classNames } from "@/lib/class-names";

interface FoldProps {
  title: ReactNode;
  /** A short remark on the right, such as how much is filled in. */
  note?: ReactNode;
  /** Opens it by itself. People can still fold it up. */
  isOpen?: boolean;
  /** Folds with the same name close each other, so that one is open at a time. */
  name?: string;
  className?: string;
  children: ReactNode;
}

/** A heading that shows what belongs to it when it is pressed. */
export function Fold({
  title,
  note,
  isOpen,
  name,
  className,
  children,
}: FoldProps) {
  return (
    <details
      name={name}
      open={isOpen || undefined}
      className={classNames("group/fold", className)}
    >
      <summary className="flex min-h-11 list-none items-center gap-3 font-medium [&::-webkit-details-marker]:hidden">
        <ChevronDown
          size={18}
          aria-hidden
          className="text-ink-muted shrink-0 -rotate-90 transition-transform group-open/fold:rotate-0"
        />
        <span className="flex-1">{title}</span>
        {note && (
          <span className="text-ink-muted text-sm font-normal">{note}</span>
        )}
      </summary>
      {children}
    </details>
  );
}
