import type { ReactNode } from "react";

/** A message about the whole form or page, announced by screen readers. */
export function Alert({
  tone,
  children,
}: {
  tone: "good" | "bad" | "warn";
  children: ReactNode;
}) {
  const look = {
    good: "bg-good-soft text-good",
    bad: "bg-bad-soft text-bad",
    warn: "bg-warn-soft text-warn",
  }[tone];
  return (
    <div
      role={tone === "bad" ? "alert" : "status"}
      className={`fade-in rounded-control px-4 py-3 font-medium ${look}`}
    >
      {children}
    </div>
  );
}
