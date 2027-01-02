/** A link in the menu or footer of the public website. */
export interface SiteLink {
  label: string;
  href: string;
}

/** The parts of the landing page, and the contact page, in the top menu. */
export const MENU_LINKS: SiteLink[] = [
  { label: "Features", href: "/#features" },
  { label: "Insights", href: "/#insights" },
  { label: "Portals", href: "/#portals" },
  { label: "Open source", href: "/#open-source" },
  { label: "Questions", href: "/#questions" },
  { label: "Contact", href: "/contact" },
];

/** The policies that every page links to at the bottom. */
export const POLICY_LINKS: SiteLink[] = [
  { label: "Terms and conditions", href: "/terms" },
  { label: "Privacy policy", href: "/privacy" },
  { label: "Refund and cancellation", href: "/refund-policy" },
];

/** Where the code of RouteDesk is published. */
export const SOURCE_CODE_URL = "https://github.com/AjeshAB/RouteDesk";
