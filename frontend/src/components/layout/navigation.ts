import {
  Activity,
  BellRing,
  Building2,
  Cable,
  ChartNoAxesColumn,
  ChartPie,
  Clock,
  FolderKanban,
  HandCoins,
  House,
  Inbox,
  LayoutDashboard,
  ListChecks,
  Mail,
  MailCheck,
  MapPin,
  MessageSquareText,
  MonitorSmartphone,
  Network,
  Percent,
  Plus,
  RadioTower,
  ReceiptText,
  Settings,
  ShieldCheck,
  SquarePen,
  Tags,
  Ticket,
  Tv,
  UsersRound,
  Users,
  Wallet,
  Workflow,
  type LucideIcon,
} from "lucide-react";

import type { CurrentUserResponse, Portal } from "@/lib/api/generated";
import { can, canAny, type Permission } from "@/lib/auth/permissions";

/** One page in the menu of an area. */
export interface NavigationItem {
  label: string;
  href: string;
  icon: LucideIcon;
  /** Heading above it, for areas with many pages. */
  group?: string;
  /** Needed to see the entry. Leave out for pages everyone in the portal has. */
  permission?: Permission;
  /** For pages with several parts, where access to one of them is enough. */
  anyPermission?: readonly Permission[];
  /** Hides the entry from people with this permission, who have a better way there. */
  unless?: Permission;
  /** Addresses of other pages that belong to this entry without one of their own. */
  alsoHolds?: readonly string[];
}

/** A main part of the product: an icon in the first bar, its pages in the second. */
export interface NavigationArea {
  label: string;
  icon: LucideIcon;
  /** Stands apart from the others, at the end of the bar. */
  isApart?: boolean;
  items: NavigationItem[];
}

/**
 * The menu of each portal. Add a module's entry here once its pages exist, so
 * the menu never leads nowhere.
 */
const NAVIGATION: Record<Portal, NavigationArea[]> = {
  customer: [
    {
      label: "Home",
      icon: House,
      items: [{ label: "Dashboard", href: "/customer", icon: LayoutDashboard }],
    },
    {
      label: "Tickets",
      icon: Ticket,
      items: [
        {
          label: "All tickets",
          href: "/customer/tickets",
          icon: Ticket,
          permission: "tickets.view",
        },
        {
          label: "New ticket",
          href: "/customer/tickets/new",
          icon: Plus,
          permission: "tickets.create",
        },
      ],
    },
    {
      label: "Network",
      icon: Network,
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
      icon: Activity,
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
      icon: ReceiptText,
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
      label: "Home",
      icon: House,
      items: [
        // Alerts open from the bell in the top bar, so they have no entry here.
        {
          label: "Overview",
          href: "/operations",
          icon: LayoutDashboard,
          alsoHolds: ["/operations/alerts"],
        },
      ],
    },
    {
      label: "Tickets",
      icon: Ticket,
      items: [
        {
          label: "All tickets",
          href: "/operations/tickets",
          icon: Ticket,
          permission: "tickets.view",
        },
        {
          label: "New ticket",
          href: "/operations/tickets/new",
          icon: Plus,
          permission: "tickets.create",
        },
      ],
    },
    {
      label: "Projects",
      icon: FolderKanban,
      items: [
        {
          label: "Projects",
          href: "/operations/projects",
          icon: FolderKanban,
          permission: "projects.view",
          alsoHolds: ["/operations/locations", "/operations/links"],
        },
        // Most people reach these through a project.
        {
          label: "Locations",
          href: "/operations/locations",
          icon: MapPin,
          permission: "locations.view",
          unless: "projects.view",
        },
        {
          label: "Links",
          href: "/operations/links",
          icon: Cable,
          permission: "links.view",
          unless: "projects.view",
        },
      ],
    },
    {
      label: "Monitoring",
      icon: Activity,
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
      icon: Wallet,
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
      label: "People",
      icon: Users,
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
          label: "Mail logs",
          href: "/operations/mail-logs",
          icon: Inbox,
          permission: "mail_logs.view",
        },
      ],
    },
    {
      label: "Settings",
      icon: Settings,
      isApart: true,
      items: [
        {
          label: "Company",
          href: "/operations/settings",
          icon: Building2,
          group: "General",
          permission: "settings.view",
        },
        {
          label: "Tax rates",
          href: "/operations/settings/taxes",
          icon: Percent,
          group: "General",
          permission: "settings.view",
        },
        {
          label: "Choice lists",
          href: "/operations/settings/lists",
          icon: ListChecks,
          group: "General",
          permission: "settings.view",
        },
        {
          label: "Form fields",
          href: "/operations/settings/fields",
          icon: SquarePen,
          group: "General",
          permission: "settings.view",
        },
        {
          label: "ISPs",
          href: "/operations/isps",
          icon: RadioTower,
          group: "General",
          permission: "isps.view",
        },
        {
          label: "Alert rules",
          href: "/operations/settings/alerts",
          icon: BellRing,
          group: "General",
          permission: "alerts.view",
        },
        {
          label: "Email reports",
          href: "/operations/settings/email-reports",
          icon: MailCheck,
          group: "General",
          permission: "alerts.view",
        },
        {
          label: "Statuses and types",
          href: "/operations/settings/tickets",
          icon: Tags,
          group: "Tickets",
          permission: "tickets.configure",
        },
        {
          label: "Time targets",
          href: "/operations/settings/tickets/times",
          icon: Clock,
          group: "Tickets",
          permission: "tickets.configure",
        },
        {
          label: "Rules",
          href: "/operations/settings/tickets/rules",
          icon: Workflow,
          group: "Tickets",
          permission: "tickets.configure",
        },
        {
          label: "Saved replies",
          href: "/operations/settings/tickets/replies",
          icon: MessageSquareText,
          group: "Tickets",
          permission: "tickets.configure",
        },
        {
          label: "Emails",
          href: "/operations/settings/tickets/emails",
          icon: Mail,
          group: "Tickets",
          permission: "tickets.configure",
        },
      ],
    },
  ],
};

/**
 * Names a page together with its area, such as "Finance / Invoices". An area
 * that is called like its page is named once.
 */
export function pageName(area: NavigationArea, item: NavigationItem): string {
  return area.label === item.label
    ? item.label
    : `${area.label} / ${item.label}`;
}

/** The menu for one person, without what they cannot open. */
export function navigationFor(user: CurrentUserResponse): NavigationArea[] {
  return NAVIGATION[user.portal]
    .map((area) => ({
      ...area,
      items: area.items.filter(
        (item) =>
          (!item.permission || can(user, item.permission)) &&
          (!item.anyPermission || canAny(user, item.anyPermission)) &&
          (!item.unless || !can(user, item.unless)),
      ),
    }))
    .filter((area) => area.items.length > 0);
}
