"use client";

import {
  ChevronDown,
  KeyRound,
  LogOut,
  Smartphone,
  Volume2,
  VolumeX,
} from "lucide-react";

import { Menu } from "@/components/ui/menu";
import { useCurrentUser } from "@/features/auth/current-user-provider";
import { useLogout } from "@/features/auth/use-logout";
import { THEMES } from "@/features/theme/theme";
import { THEME_LOOKS } from "@/features/theme/theme-looks";
import { useTheme } from "@/features/theme/theme-provider";
import { useSoundSetting } from "@/lib/sounds/use-sound-setting";

/**
 * Who is signed in, with the theme, sounds, the password, two-step sign-in and
 * logging out.
 */
export function AccountMenu() {
  const user = useCurrentUser();
  const logout = useLogout();
  const { theme, choose } = useTheme();
  const sounds = useSoundSetting();
  return (
    <Menu
      label={`Your account, ${user.full_name}`}
      align="end"
      isDisabled={logout.isPending}
      className="hover:bg-well inline-flex min-h-11 shrink-0 items-center gap-1.5 rounded-full p-1 lg:min-h-9"
      header={
        <div className="border-line mb-1.5 border-b px-2.5 pt-1 pb-2.5">
          <strong className="block">{user.full_name}</strong>
          <span className="text-ink-muted block text-sm">
            {user.role_names.join(", ")}
          </span>
        </div>
      }
      items={[
        ...THEMES.map((option) => ({
          ...THEME_LOOKS[option],
          isChosen: option === theme,
          onSelect: () => choose(option),
        })),
        {
          label: sounds.isOn ? "Turn sounds off" : "Turn sounds on",
          icon: sounds.isOn ? VolumeX : Volume2,
          startsGroup: true,
          onSelect: () => sounds.choose(!sounds.isOn),
        },
        {
          label: "Change password",
          icon: KeyRound,
          href: "/change-password",
          startsGroup: true,
        },
        {
          label: "Two-step sign-in",
          icon: Smartphone,
          href: "/two-step-sign-in",
        },
        { label: "Log out", icon: LogOut, onSelect: () => logout.mutate() },
      ]}
    >
      <span
        aria-hidden
        className="bg-brand-soft text-brand-dark grid size-8 place-items-center rounded-full font-bold"
      >
        {user.full_name.charAt(0).toUpperCase()}
      </span>
      <ChevronDown size={14} aria-hidden className="text-ink-muted" />
    </Menu>
  );
}
