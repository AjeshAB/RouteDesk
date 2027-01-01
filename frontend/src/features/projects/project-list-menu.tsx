"use client";

import { Cable, MapPin } from "lucide-react";

import type { MenuItem } from "@/components/ui/menu";
import { MoreMenu } from "@/components/ui/more-menu";
import { useCan } from "@/features/auth/current-user-provider";

/** The way to the lists that go across all projects. */
export function ProjectListMenu() {
  const items: MenuItem[] = [];
  if (useCan("locations.view")) {
    items.push({
      label: "Locations of all projects",
      icon: MapPin,
      href: "/operations/locations",
    });
  }
  if (useCan("links.view")) {
    items.push({
      label: "ISP links of all projects",
      icon: Cable,
      href: "/operations/links",
    });
  }
  return <MoreMenu label="More lists" items={items} />;
}
