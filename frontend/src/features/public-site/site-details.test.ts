import { describe, expect, it } from "vitest";

import { readSiteDetails } from "./site-details";

describe("readSiteDetails", () => {
  it("uses the settings that are filled in", () => {
    const details = readSiteDetails({
      SITE_COMPANY_NAME: " Example Networks ",
      SITE_EMAIL: "hello@example.com",
    });
    expect(details.companyName).toBe("Example Networks");
    expect(details.email).toBe("hello@example.com");
  });

  it("shows placeholders for the rest", () => {
    const details = readSiteDetails({ SITE_PHONE: "  " });
    expect(details.phone).toBe("[Phone number]");
    expect(details.address).toBe("[Registered address]");
    expect(details.courtCity).toBe("[City]");
  });
});
