import {
  Activity,
  Cable,
  ChartNoAxesColumn,
  ChartPie,
  FolderKanban,
  HandCoins,
  House,
  MapPin,
  MonitorSmartphone,
  RadioTower,
  ReceiptText,
  Settings,
  ShieldCheck,
  Ticket,
  Tv,
  UsersRound,
  Users,
  Wallet,
  type LucideIcon,
} from "lucide-react";

import type { CurrentUserResponse, Portal } from "@/lib/api/generated";
import { can, canAny, type Permission } from "@/lib/auth/permissions";

/** One entry in the sidebar. */
export interface NavigationItem {
  label: string;
  href: string;
  icon: LucideIcon;
  /** Needed to see the entry. Leave out for pages everyone in the portal has. */
  permission?: Permission;
  /** For pages with several parts, where access to one of them is enough. */
  anyPermission?: readonly Permission[];
}

/** Entries under one heading. */
export interface NavigationGroup {
  /** Left out for the first group, whose entries need no heading. */
  label?: string;
  items: NavigationItem[];
}

/**
 * The menu of each portal. Add a module's entry here once its pages exist, so
 * the menu never leads nowhere.
 */
const NAVIGATION: Record<Portal, NavigationGroup[]> = {
  customer: [
    {
      items: [
        { label: "Home", href: "/customer", icon: House },
        {
          label: "Tickets",
          href: "/customer/tickets",
          icon: Ticket,
          permission: "tickets.view",
        },
      ],
    },
    {
      label: "Network",
      items: [
        {
          label: "Locations",
          href: "/customer/locations",
          icon: MapPin,
          permission: "locations.view",
        },
        {
          label: "Links",
          href: "/customer/links",
          icon: Cable,
          permission: "links.view",
        },
      ],
    },
    {
      label: "Monitoring",
      items: [
        {
          label: "Live view",
          href: "/customer/monitoring",
          icon: Activity,
          permission: "monitoring.view",
        },
        {
          label: "Uptime report",
          href: "/customer/uptime",
          icon: ChartNoAxesColumn,
          permission: "monitoring.view",
        },
      ],
    },
    {
      label: "Billing",
      items: [
        {
          label: "Invoices",
          href: "/customer/invoices",
          icon: ReceiptText,
          permission: "customer_invoices.view",
        },
      ],
    },
  ],
  operations: [
    {
      items: [
        { label: "Home", href: "/operations", icon: House },
        {
          label: "Tickets",
          href: "/operations/tickets",
          icon: Ticket,
          permission: "tickets.view",
        },
      ],
    },
    {
      label: "Network",
      items: [
        {
          label: "Projects",
          href: "/operations/projects",
          icon: FolderKanban,
          permission: "projects.view",
        },
        {
          label: "Locations",
          href: "/operations/locations",
          icon: MapPin,
          permission: "locations.view",
        },
        {
          label: "Links",
          href: "/operations/links",
          icon: Cable,
          permission: "links.view",
        },
        {
          label: "ISPs",
          href: "/operations/isps",
          icon: RadioTower,
          permission: "isps.view",
        },
      ],
    },
    {
      label: "Monitoring",
      items: [
        {
          label: "Live view",
          href: "/operations/monitoring",
          icon: Activity,
          permission: "monitoring.view",
        },
        {
          label: "NOC wall",
          href: "/operations/noc-wall",
          icon: Tv,
          permission: "noc_wall.view",
        },
        {
          label: "Uptime report",
          href: "/operations/uptime",
          icon: ChartNoAxesColumn,
          permission: "monitoring.view",
        },
      ],
    },
    {
      label: "Finance",
      items: [
        {
          label: "Invoices",
          href: "/operations/invoices",
          icon: ReceiptText,
          permission: "customer_invoices.view",
        },
        {
          label: "ISP payments",
          href: "/operations/isp-payments",
          icon: HandCoins,
          permission: "isp_payments.view",
        },
        {
          label: "Expenses",
          href: "/operations/expenses",
          icon: Wallet,
          anyPermission: ["office_expenses.view", "location_expenses.view"],
        },
        {
          label: "Reports",
          href: "/operations/reports",
          icon: ChartPie,
          permission: "reports.view",
        },
      ],
    },
    {
      label: "Administration",
      items: [
        {
          label: "Users",
          href: "/operations/users",
          icon: Users,
          permission: "users.view",
        },
        {
          label: "Teams",
          href: "/operations/teams",
          icon: UsersRound,
          permission: "teams.view",
        },
        {
          label: "Roles",
          href: "/operations/roles",
          icon: ShieldCheck,
          permission: "roles.view",
        },
        {
          label: "Devices",
          href: "/operations/devices",
          icon: MonitorSmartphone,
          permission: "devices.view",
        },
        {
          label: "Settings",
          href: "/operations/settings",
          icon: Settings,
          permission: "settings.view",
        },
      ],
    },
  ],
};

/** The menu for one person, without what they cannot open. */
export function navigationFor(user: CurrentUserResponse): NavigationGroup[] {
  return NAVIGATION[user.portal]
    .map((group) => ({
      ...group,
      items: group.items.filter(
        (item) =>
          (!item.permission || can(user, item.permission)) &&
          (!item.anyPermission || canAny(user, item.anyPermission)),
      ),
    }))
    .filter((group) => group.items.length > 0);
}
