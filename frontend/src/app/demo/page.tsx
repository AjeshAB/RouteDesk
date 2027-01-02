import { LogIn } from "lucide-react";
import type { Metadata } from "next";

import { Logo } from "@/components/layout/logo";
import { ButtonLink } from "@/components/ui/button";
import { PageHeader } from "@/components/ui/page-header";
import { DemoLoader } from "@/features/demo/demo-loader";
import { ThemeSwitch } from "@/features/theme/theme-switch";

export const metadata: Metadata = { title: "Demo" };

/** Shows the customer dashboard with made-up data to anyone, without a login. */
export default function DemoPage() {
  return (
    <div className="mx-auto flex max-w-[90rem] flex-col gap-4 p-3">
      <header className="rounded-panel border-line bg-panel flex flex-wrap items-center justify-between gap-3 border px-4 py-2">
        <Logo />
        <span className="flex items-center gap-3">
          <ThemeSwitch />
          <ButtonLink icon={LogIn} look="primary" href="/login">
            Log in
          </ButtonLink>
        </span>
      </header>
      <main className="flex flex-col gap-4 pb-6">
        <PageHeader
          title="Demo"
          description="What customers see after they log in. All of it is sample data."
        />
        <DemoLoader />
      </main>
    </div>
  );
}
