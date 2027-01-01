"use client";

import { Monitor, Moon, Sun, type LucideIcon } from "lucide-react";

import { THEMES, type Theme } from "./theme";
import { useTheme } from "./theme-provider";

const LOOKS: Record<Theme, { label: string; icon: LucideIcon }> = {
  light: { label: "Light", icon: Sun },
  system: { label: "Same as this device", icon: Monitor },
  dark: { label: "Dark", icon: Moon },
};

/** Chooses between light, dark and whatever the device uses. */
export function ThemeSwitch() {
  const { theme, choose } = useTheme();
  return (
    <div
      role="group"
      aria-label="Theme"
      className="bg-well rounded-control flex gap-0.5 p-1"
    >
      {THEMES.map((option) => {
        const { label, icon: Icon } = LOOKS[option];
        return (
          <button
            key={option}
            type="button"
            title={label}
            aria-label={label}
            aria-pressed={option === theme}
            onClick={() => choose(option)}
            className="text-ink-muted hover:text-ink aria-pressed:bg-panel aria-pressed:text-brand grid size-9 place-items-center rounded-[10px] aria-pressed:shadow-sm"
          >
            <Icon size={17} aria-hidden />
          </button>
        );
      })}
    </div>
  );
}
