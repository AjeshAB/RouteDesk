import { expect, test } from "vitest";

import type { DashboardSite, MonitoringStatus } from "@/lib/api/generated";

import { siteState } from "./site-state";

const site = (status: MonitoringStatus, links: MonitoringStatus[]) =>
  ({ status, links: links.map((status) => ({ status })) }) as DashboardSite;

test("tells a site on its backup from one that is only slow", () => {
  expect(siteState(site("weak", ["down", "up"])).label).toBe("On backup");
  expect(siteState(site("weak", ["weak", "up"])).label).toBe("Weak");
  expect(siteState(site("down", ["down"])).label).toBe("Offline");
});
