import { House } from "lucide-react";
import { expect, test } from "vitest";

import type { SearchGroup } from "@/lib/api/generated";

import { searchSections } from "./search-entries";

const MENU = [
  {
    label: "Network",
    icon: House,
    items: [
      { label: "ISP links", href: "/operations/links", icon: House },
      { label: "Locations", href: "/operations/locations", icon: House },
    ],
  },
];

const LINKS: SearchGroup = {
  kind: "link",
  total: 7,
  hits: [
    { id: "a", target: { page: "link", id: "a" }, title: "Jio, Primary" },
    { id: "b", target: { page: "link", id: "b" }, title: "Jio, Backup" },
  ],
};

test("pages come first, and a kind with more matches says so", () => {
  const sections = searchSections(
    "operations",
    MENU,
    "links ISP",
    [LINKS],
    null,
  );
  const keys = sections.map(({ entries }) => entries.map((entry) => entry.key));
  expect(keys).toEqual([
    ["/operations/links"],
    ["link-a", "link-b", "link-more"],
  ]);
});

test("pages are found by the name of their area too", () => {
  const [pages] = searchSections("operations", MENU, "network loc", [], null);
  expect(pages?.entries).toMatchObject([
    { label: "Network / Locations", href: "/operations/locations" },
  ]);
});

test("matches open in the portal of the person", () => {
  const [section] = searchSections("customer", [], "jio", [LINKS], "link");
  expect(section?.entries).toHaveLength(2);
  expect(section?.entries[0]).toMatchObject({ href: "/customer/links/a" });
});
