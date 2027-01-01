/** Who runs this RouteDesk, as the public website and its policies name them. */
export interface SiteDetails {
  companyName: string;
  address: string;
  email: string;
  phone: string;
  /** Where courts decide disputes, as the terms say. */
  courtCity: string;
}

/** The settings that hold each detail. */
const SETTINGS: Record<keyof SiteDetails, string> = {
  companyName: "SITE_COMPANY_NAME",
  address: "SITE_ADDRESS",
  email: "SITE_EMAIL",
  phone: "SITE_PHONE",
  courtCity: "SITE_COURT_CITY",
};

/** What shows until a detail is set, so that a missing one is easy to spot. */
const PLACEHOLDERS: SiteDetails = {
  companyName: "[Company name]",
  address: "[Registered address]",
  email: "[Contact email]",
  phone: "[Phone number]",
  courtCity: "[City]",
};

/**
 * Reads the details from settings. Each install shows its own company, and a
 * detail that is not set shows as a placeholder in square brackets.
 */
export function readSiteDetails(
  env: Record<string, string | undefined>,
): SiteDetails {
  const entries = Object.entries(SETTINGS) as [keyof SiteDetails, string][];
  return Object.fromEntries(
    entries.map(([key, setting]) => [
      key,
      env[setting]?.trim() || PLACEHOLDERS[key],
    ]),
  ) as unknown as SiteDetails;
}
