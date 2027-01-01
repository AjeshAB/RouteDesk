import { expect, test } from "vitest";

import { sampleDashboard } from "./sample-dashboard";

const { dashboard, performance } = sampleDashboard(new Date());

test("the sample is complete and agrees with itself", () => {
  const links = dashboard.sites.flatMap((site) => site.links);
  const ids = links.map((link) => link.id);
  expect(new Set(ids).size).toBe(ids.length);
  const { up, weak, down } = dashboard.summary;
  expect(up + weak + down).toBe(links.length);
  const named = [
    ...performance.link_ranking.best,
    ...performance.link_ranking.worst,
    ...performance.insights.map((insight) => insight.link_id),
  ];
  expect(named.filter((id) => !ids.includes(id))).toEqual([]);
});

test("the sample only uses addresses that are reserved for examples", () => {
  const addresses = dashboard.sites.flatMap((site) =>
    site.links.map((link) => link.address ?? ""),
  );
  expect(
    addresses.every((address) => /^203\.0\.113\.\d{1,3}$/.test(address)),
  ).toBe(true);
});
