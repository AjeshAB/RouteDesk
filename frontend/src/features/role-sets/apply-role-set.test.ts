import { describe, expect, it } from "vitest";

import type { Portal } from "@/lib/api/generated";

import { applyRoleSet } from "./apply-role-set";

const role = (id: string, portal: Portal = "operations") => ({
  id,
  portal,
  name: id,
  is_protected: false,
});

describe("applyRoleSet", () => {
  it("adds the set's roles without repeating any", () => {
    const set = { roles: [role("staff"), role("noc")] };
    expect(applyRoleSet([role("staff"), role("accounts")], set)).toEqual([
      "staff",
      "accounts",
      "noc",
    ]);
  });

  it("replaces roles of the other portal", () => {
    const set = { roles: [role("staff")] };
    expect(applyRoleSet([role("customer", "customer")], set)).toEqual([
      "staff",
    ]);
  });
});
