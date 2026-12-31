import "@fontsource-variable/figtree";
import "@/styles/globals.css";

import type { Metadata } from "next";
import type { ReactNode } from "react";

import { Providers } from "./providers";

export const metadata: Metadata = {
  title: { default: "RouteDesk", template: "%s | RouteDesk" },
  description: "Manage internet connections across all your sites.",
};

/** The outermost frame of every page. */
export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>
        <Providers>{children}</Providers>
      </body>
    </html>
  );
}
