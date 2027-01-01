"use client";

import { createContext, useContext, useState, type ReactNode } from "react";

import { savePreference } from "@/lib/save-preference";

import { THEME_COOKIE, type Theme } from "./theme";

interface ThemeChoice {
  theme: Theme;
  choose: (theme: Theme) => void;
}

const ThemeContext = createContext<ThemeChoice | null>(null);

/** Shows a theme at once. The colours follow from it in `globals.css`. */
function applyTheme(theme: Theme) {
  document.documentElement.dataset.theme = theme;
  savePreference(THEME_COOKIE, theme);
}

/** Holds the chosen theme, starting with the one the server drew. */
export function ThemeProvider({
  initial,
  children,
}: {
  initial: Theme;
  children: ReactNode;
}) {
  const [theme, setTheme] = useState(initial);
  const choose = (next: Theme) => {
    applyTheme(next);
    setTheme(next);
  };
  return <ThemeContext value={{ theme, choose }}>{children}</ThemeContext>;
}

/** The chosen theme, and a way to change it. */
export function useTheme(): ThemeChoice {
  const choice = useContext(ThemeContext);
  if (!choice) throw new Error("useTheme needs a ThemeProvider around it.");
  return choice;
}
