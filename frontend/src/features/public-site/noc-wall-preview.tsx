import type { CSSProperties } from "react";

import { classNames } from "@/lib/class-names";

const TILES = "uuuuuuwuuuuuuduuuuuwuuuu";

/** A wall of links, most of them up, one of them down and blinking. */
export function NocWallPreview() {
  return (
    <div className="bg-night grid h-full grid-cols-8 gap-1.5 rounded-2xl p-3">
      {[...TILES].map((state, index) => (
        <span
          key={index}
          className={classNames(
            "rounded-md",
            state === "u" && "bg-good-mark/55",
            state === "w" && "bg-night-warn",
            state === "d" && "bg-bad-mark site-blink",
          )}
          style={{ "--site-speed": "1s" } as CSSProperties}
        />
      ))}
    </div>
  );
}
