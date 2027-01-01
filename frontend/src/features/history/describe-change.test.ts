import { expect, test } from "vitest";

import { describeChanges } from "./describe-change";

test("fields are named the way the forms name them", () => {
  const changes = {
    plan_name: { from: null, to: "Gold" },
    isp_name: { from: "Jio", to: "BSNL" },
    "Contact Asha: job_title": { from: "Manager", to: null },
    is_active: { from: true, to: false },
  };
  expect(describeChanges(changes, { plan_name: "Plan name" })).toEqual([
    { label: "Plan name", from: "", to: "Gold" },
    { label: "ISP", from: "Jio", to: "BSNL" },
    { label: "Contact Asha: Job title", from: "Manager", to: "removed" },
    { label: "Is active", from: "yes", to: "no" },
  ]);
});

test("amounts and percentages are written for people", () => {
  const changes = {
    "Internet plan: amount": { from: 200000, to: 250050 },
    "Internet plan: discount_bp": { from: 0, to: 1050 },
    "Payment: method": { from: null, to: "bank_transfer" },
  };
  expect(describeChanges(changes, {})).toEqual([
    { label: "Internet plan: Amount", from: "2000.00", to: "2500.50" },
    { label: "Internet plan: Discount", from: "0%", to: "10.5%" },
    { label: "Payment: Method", from: "", to: "bank transfer" },
  ]);
});

test("a line without fields is fine", () => {
  expect(describeChanges(null, {})).toEqual([]);
});
