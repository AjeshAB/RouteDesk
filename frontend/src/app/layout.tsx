import "@fontsource-variable/figtree";
import "@/styles/globals.css";

import type { Metadata } from "next";
import type { ReactNode } from "react";

import { ThemeProvider } from "@/features/theme/theme-provider";
import { getTheme } from "@/features/theme/theme.server";

import { Providers } from "./providers";

export const metadata: Metadata = {
  title: { default: "RouteDesk", template: "%s | RouteDesk" },
  description: "Manage internet connections across all your sites.",
};

/** The outermost frame of every page. */
export default async function RootLayout({
  children,
}: {
  children: ReactNode;
}) {
  const theme = await getTheme();
  return (
    <html lang="en" data-theme={theme}>
      <body>
        <ThemeProvider initial={theme}>
          <Providers>{children}</Providers>
        </ThemeProvider>
      </body>
    </html>
  );
}
