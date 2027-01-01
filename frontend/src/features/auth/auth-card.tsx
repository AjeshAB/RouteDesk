import type { ReactNode } from "react";

import { Logo } from "@/components/layout/logo";
import { ThemeSwitch } from "@/features/theme/theme-switch";

/** The centred box that holds login and password forms. */
export function AuthCard({
  title,
  description,
  children,
}: {
  title: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <main className="grid min-h-screen place-items-center p-4">
      <div className="rounded-panel border-line bg-panel flex w-full max-w-md flex-col gap-6 border p-8">
        <div className="flex items-center justify-between gap-4">
          <Logo />
          <ThemeSwitch />
        </div>
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
          {description && <p className="text-ink-muted mt-1">{description}</p>}
        </div>
        {children}
      </div>
    </main>
  );
}
