import { ChevronLeft } from "lucide-react";
import Link from "next/link";
import type { ReactNode } from "react";

import { Logo } from "@/components/layout/logo";
import { ThemeSwitch } from "@/features/theme/theme-switch";

/** The centred box that holds login and password forms. */
export function AuthCard({
  title,
  description,
  footer,
  children,
}: {
  title: string;
  description?: string;
  /** A line below the box. */
  footer?: ReactNode;
  children: ReactNode;
}) {
  return (
    <main className="grid min-h-screen place-items-center p-4">
      <div className="flex w-full max-w-md flex-col gap-3.5">
        <Link
          href="/"
          className="text-ink-soft hover:text-ink flex items-center gap-1.5 self-start py-2.5 font-medium"
        >
          <ChevronLeft size={16} aria-hidden />
          Back to the website
        </Link>
        <div className="rounded-panel border-line bg-panel flex flex-col gap-6 border p-8">
          <div className="flex items-center justify-between gap-4">
            <Logo />
            <ThemeSwitch />
          </div>
          <div>
            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
            {description && (
              <p className="text-ink-muted mt-1">{description}</p>
            )}
          </div>
          {children}
        </div>
        {footer && (
          <p className="text-ink-muted text-center text-sm">{footer}</p>
        )}
      </div>
    </main>
  );
}
