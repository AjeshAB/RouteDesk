import { describe, expect, it } from "vitest";

import { readSiteDetails } from "../site-details";
import { privacyFor } from "./privacy";
import { refundFor } from "./refund";
import { termsFor } from "./terms";

const details = readSiteDetails({
  SITE_COMPANY_NAME: "Example Networks",
  SITE_EMAIL: "hello@example.com",
  SITE_COURT_CITY: "Kochi",
});

describe("policies", () => {
  it("name the company that runs the site", () => {
    expect(termsFor(details).intro).toContain("Example Networks");
    expect(termsFor(details).sections.at(-1)?.text).toContain("Kochi");
    expect(privacyFor(details).sections.at(-1)?.text).toContain(
      "hello@example.com",
    );
  });

  it("give every section its own address", () => {
    for (const policy of [termsFor, privacyFor, refundFor]) {
      const ids = policy(details).sections.map((section) => section.id);
      expect(new Set(ids).size).toBe(ids.length);
    }
  });
});
