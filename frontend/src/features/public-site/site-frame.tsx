import type { ReactNode } from "react";

import type { SiteDetails } from "./site-details";
import { SiteFooter } from "./site-footer";
import { SiteHeader } from "./site-header";

/**
 * The frame of every page of the public website, in its own type face so that
 * it reads apart from the portals.
 */
export function SiteFrame({
  details,
  children,
}: {
  details: SiteDetails;
  children: ReactNode;
}) {
  return (
    <div className="site-frame font-site flex min-h-screen flex-col overflow-x-clip">
      <SiteHeader />
      <main id="top" className="flex-1">
        {children}
      </main>
      <SiteFooter details={details} />
    </div>
  );
}
