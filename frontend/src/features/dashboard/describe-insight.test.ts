import { expect, test } from "vitest";

import type { Insight } from "@/lib/api/generated";

import { describeInsight } from "./describe-insight";

const insight = (values: Partial<Insight>): Insight => ({
  link_id: "1",
  outlook: "at_risk",
  outages: 0,
  ...values,
});

test("says what to expect and why", () => {
  expect(
    describeInsight(
      insight({
        reason: "downtime",
        before: 0.1,
        now: 2,
        expected_down_seconds: 12_000,
      }),
    ),
  ).toEqual({
    title: "Likely to go down again",
    text: "In the last 7 days, uptime fell from 99.90% to 98.00%. If this goes on, expect about 3 h 20 min without it next week.",
  });
  expect(
    describeInsight(insight({ reason: "loss", before: 0, now: 2.5 })).text,
  ).toContain("2.5% of packets were lost in the last 7 days, up from 0%.");
  expect(
    describeInsight(
      insight({ outlook: "improving", reason: "latency", before: 90, now: 20 }),
    ).text,
  ).toBe("Answers took 20 ms in the last 7 days, down from 90 ms.");
  expect(describeInsight(insight({ outlook: "steady" })).title).toBe(
    "Likely to stay healthy",
  );
});
