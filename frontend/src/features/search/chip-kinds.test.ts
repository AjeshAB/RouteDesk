import { House } from "lucide-react";
import { expect, test } from "vitest";

import type { SearchGroup } from "@/lib/api/generated";

import { chipKinds } from "./chip-kinds";

const MENU = [
  {
    label: "Network",
    icon: House,
    items: [
      { label: "ISP links", href: "/customer/links", icon: House },
      { label: "Locations", href: "/customer/locations", icon: House },
    ],
  },
];

const group = (kind: SearchGroup["kind"], total: number): SearchGroup => ({
  kind,
  total,
  hits: [],
});

test("main kinds come from the menu of the person", () => {
  expect(chipKinds("customer", MENU, undefined, null)).toEqual([
    { kind: "link", total: undefined },
    { kind: "location", total: undefined },
  ]);
});

test("other kinds join once they have matches, with their counts", () => {
  expect(
    chipKinds("customer", MENU, [group("invoice", 3), group("link", 9)], null),
  ).toEqual([
    { kind: "link", total: 9 },
    { kind: "location", total: undefined },
    { kind: "invoice", total: 3 },
  ]);
});

test("the chosen kind always has a chip", () => {
  expect(
    chipKinds("customer", MENU, undefined, "ticket").map((chip) => chip.kind),
  ).toEqual(["link", "location", "ticket"]);
});
