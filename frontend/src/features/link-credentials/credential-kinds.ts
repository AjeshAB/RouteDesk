import type { CredentialKind } from "@/lib/api/generated";
import type { Permission } from "@/lib/auth/permissions";

/** What each kind of login is called, and what it takes to see its password. */
export const CREDENTIAL_KINDS: Record<
  CredentialKind,
  { label: string; usernameLabel: string; permission: Permission }
> = {
  wifi: {
    label: "Wi-Fi",
    usernameLabel: "Network name (SSID)",
    permission: "links.reveal_wifi_passwords",
  },
  router: {
    label: "Router admin",
    usernameLabel: "Username",
    permission: "links.reveal_passwords",
  },
  isp_portal: {
    label: "ISP portal",
    usernameLabel: "Username",
    permission: "links.reveal_passwords",
  },
  connection: {
    label: "Connection (PPPoE)",
    usernameLabel: "Username",
    permission: "links.reveal_passwords",
  },
  other: {
    label: "Other",
    usernameLabel: "Username",
    permission: "links.reveal_passwords",
  },
};
