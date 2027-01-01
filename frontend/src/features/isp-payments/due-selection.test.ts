import { describe, expect, it } from "vitest";

import { duePlace, whyNotTogether } from "./due-selection";

describe("whyNotTogether", () => {
  const due = (isp_id: string | null, currency = "INR") => ({
    isp_id,
    currency,
  });

  it("lets one payment cover several links of an ISP", () => {
    expect(whyNotTogether([due("jio"), due("jio"), due(null)])).toBeNull();
  });

  it("keeps ISPs and currencies apart", () => {
    expect(whyNotTogether([due("jio"), due("airtel")])).toContain("ISPs");
    expect(whyNotTogether([due("jio"), due("jio", "USD")])).toContain(
      "currencies",
    );
  });
});

describe("duePlace", () => {
  it("falls back to the project for costs of all its locations", () => {
    const place = { location_name: "Kochi", link_code: "K-0001" };
    expect(duePlace({ ...place, project_name: "Acme" })).toBe("Kochi, K-0001");
    expect(duePlace({ project_name: "Acme" })).toBe("Acme");
  });
});
