import {
  Cable,
  MapPin,
  MessageSquare,
  ReceiptText,
  Shield,
  Truck,
  Unplug,
  Wrench,
  type LucideIcon,
} from "lucide-react";

import type { TicketIcon as IconName } from "@/lib/api/generated";

/** The pictures that a ticket type can have, with their names. */
export const TICKET_ICONS: Record<
  IconName,
  { label: string; icon: LucideIcon }
> = {
  cable: { label: "Cable", icon: Cable },
  unplug: { label: "Unplugged", icon: Unplug },
  receipt: { label: "Receipt", icon: ReceiptText },
  message: { label: "Message", icon: MessageSquare },
  wrench: { label: "Wrench", icon: Wrench },
  shield: { label: "Shield", icon: Shield },
  truck: { label: "Van", icon: Truck },
  map_pin: { label: "Map pin", icon: MapPin },
};

/** The picture of a ticket type. The type's name always stands beside it. */
export function TicketIcon({ name }: { name: IconName }) {
  const { icon: Icon } = TICKET_ICONS[name];
  return (
    <Icon size={16} aria-hidden className="text-ink-muted inline shrink-0" />
  );
}
