import { describe, expect, it } from "vitest";

import type { Audience, ModuleResponse } from "@/lib/api/generated";

import {
  modulesForPortal,
  moduleState,
  toggleAction,
  toggleModules,
} from "./permission-selection";

function action(permission: string, audience: Audience = "both") {
  return { permission, audience, label: permission, description: "" };
}

const invoices: ModuleResponse = {
  key: "invoices",
  label: "Invoices",
  description: "",
  group: "finance",
  actions: [
    action("invoices.view"),
    action("invoices.edit", "operations"),
    action("invoices.pay", "customer"),
  ],
};
const users: ModuleResponse = {
  key: "users",
  label: "Users",
  description: "",
  group: "administration",
  actions: [action("users.view", "operations")],
};

describe("modulesForPortal", () => {
  it("leaves out actions and modules of the other portal", () => {
    const [only, ...rest] = modulesForPortal([invoices, users], "customer");
    expect(rest).toEqual([]);
    expect(only?.actions.map((item) => item.permission)).toEqual([
      "invoices.view",
      "invoices.pay",
    ]);
  });
});

describe("toggleAction", () => {
  it("ticks view together with any other action", () => {
    const next = toggleAction(new Set(), invoices, "invoices.edit", true);
    expect([...next].sort()).toEqual(["invoices.edit", "invoices.view"]);
  });

  it("clears the module when view is unticked", () => {
    const all = new Set(["invoices.view", "invoices.edit", "users.view"]);
    const next = toggleAction(all, invoices, "invoices.view", false);
    expect([...next]).toEqual(["users.view"]);
  });

  it("does not change the original selection", () => {
    const original = new Set(["invoices.view"]);
    toggleAction(original, invoices, "invoices.view", false);
    expect(original.size).toBe(1);
  });
});

describe("toggleModules", () => {
  it("skips what the person may not grant", () => {
    const next = toggleModules(
      new Set(),
      [invoices, users],
      true,
      (permission) => permission !== "users.view",
    );
    expect(next.has("users.view")).toBe(false);
    expect(moduleState(next, invoices)).toBe("all");
  });
});

describe("moduleState", () => {
  it("tells all, some and none apart", () => {
    expect(moduleState(new Set(), invoices)).toBe("none");
    expect(moduleState(new Set(["invoices.view"]), invoices)).toBe("some");
  });
});
