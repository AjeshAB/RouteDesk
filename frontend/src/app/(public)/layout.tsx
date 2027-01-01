import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/500.css";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/500.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-sans/700.css";
import "@/features/public-site/motion.css";

import type { ReactNode } from "react";

import { getSiteDetails } from "@/features/public-site/site-details.server";
import { SiteFrame } from "@/features/public-site/site-frame";

/** The public website: the landing page, the contact page and the policies. */
export default function PublicLayout({ children }: { children: ReactNode }) {
  return <SiteFrame details={getSiteDetails()}>{children}</SiteFrame>;
}
