import {
  Building2,
  Cable,
  FileText,
  FolderKanban,
  HandCoins,
  HardDrive,
  IndianRupee,
  KeyRound,
  MapPin,
  MessageSquare,
  Phone,
  RadioTower,
  ReceiptText,
  ShieldCheck,
  Ticket,
  UserRound,
  UsersRound,
  Wallet,
  type LucideIcon,
} from "lucide-react";

import type { SearchKind } from "@/lib/api/generated";

/** What each kind of match is called, and its icon. */
export const SEARCH_KINDS: Record<
  SearchKind,
  { label: string; icon: LucideIcon }
> = {
  project: { label: "Projects", icon: FolderKanban },
  location: { label: "Locations", icon: MapPin },
  link: { label: "Links", icon: Cable },
  ticket: { label: "Tickets", icon: Ticket },
  invoice: { label: "Invoices", icon: ReceiptText },
  isp_payment: { label: "ISP payments", icon: HandCoins },
  expense: { label: "Expenses", icon: Wallet },
  contact: { label: "Contacts", icon: Phone },
  isp: { label: "ISPs", icon: RadioTower },
  equipment: { label: "Equipment", icon: HardDrive },
  login: { label: "Logins", icon: KeyRound },
  file: { label: "Files", icon: FileText },
  ticket_entry: { label: "Ticket messages", icon: MessageSquare },
  billing_profile: { label: "Billing profiles", icon: Building2 },
  charge: { label: "Prices and costs", icon: IndianRupee },
  user: { label: "Users", icon: UserRound },
  team: { label: "Teams", icon: UsersRound },
  role: { label: "Roles", icon: ShieldCheck },
};
