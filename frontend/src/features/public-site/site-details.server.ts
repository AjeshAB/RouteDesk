import "server-only";

import { readSiteDetails, type SiteDetails } from "./site-details";

/** The details of the company that runs this RouteDesk, read on the server. */
export function getSiteDetails(): SiteDetails {
  return readSiteDetails(process.env);
}
