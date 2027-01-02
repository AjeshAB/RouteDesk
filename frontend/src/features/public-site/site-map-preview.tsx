import type { CSSProperties } from "react";

import { classNames } from "@/lib/class-names";

const PINS = [
  { left: "14%", top: "30%", look: "bg-good-mark", speed: "3s" },
  { left: "32%", top: "62%", look: "bg-good-mark", speed: "4s" },
  { left: "48%", top: "28%", look: "bg-warn-mark", speed: "2s" },
  { left: "63%", top: "70%", look: "bg-bad-mark", speed: "1s" },
  { left: "78%", top: "36%", look: "bg-good-mark", speed: "3.5s" },
  { left: "88%", top: "74%", look: "bg-good-mark", speed: "4.5s" },
];

/** A customer's sites as pins on a map, each blinking at its own pace. */
export function SiteMapPreview() {
  return (
    <div className="border-line bg-well relative h-full overflow-hidden rounded-2xl border bg-[radial-gradient(var(--color-line)_1px,transparent_1px)] bg-size-[14px_14px]">
      {PINS.map((pin) => (
        <span
          key={`${pin.left}-${pin.top}`}
          className={classNames(
            "site-blink ring-panel absolute -mt-1.5 -ml-1.5 size-3 rounded-full ring-4",
            pin.look,
          )}
          style={
            {
              left: pin.left,
              top: pin.top,
              "--site-speed": pin.speed,
            } as CSSProperties
          }
        />
      ))}
    </div>
  );
}
