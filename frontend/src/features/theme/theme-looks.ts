import { Monitor, Moon, Sun, type LucideIcon } from "lucide-react";

import type { Theme } from "./theme";

/** What each theme is called, and its icon. */
export const THEME_LOOKS: Record<Theme, { label: string; icon: LucideIcon }> = {
  light: { label: "Light", icon: Sun },
  system: { label: "Same as this device", icon: Monitor },
  dark: { label: "Dark", icon: Moon },
};
