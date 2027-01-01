import type { DashboardSite } from "@/lib/api/generated";

/** Puts into words where a site stands, and its colour. */
export function siteState(site: Pick<DashboardSite, "status" | "links">): {
  label: string;
  tone: "neutral" | "good" | "warn" | "bad";
} {
  switch (site.status) {
    case "down":
      return { label: "Offline", tone: "bad" };
    case "weak":
      return site.links.some((link) => link.status === "down")
        ? { label: "On backup", tone: "warn" }
        : { label: "Weak", tone: "warn" };
    case "up":
      return { label: "Online", tone: "good" };
    case "waiting":
      return { label: "Not checked yet", tone: "neutral" };
    case "unmonitored":
      return { label: "Not monitored", tone: "neutral" };
  }
}
