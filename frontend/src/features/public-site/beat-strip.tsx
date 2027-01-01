import type { CSSProperties } from "react";

import { classNames } from "@/lib/class-names";

import { BEAT_LOOK, checkBeats } from "./check-beats";

interface BeatStripProps {
  /** The checks, such as `"uuwd"` for up, up, weak and down. */
  pattern: string;
  /** How long one pass takes, such as `"16s"`. */
  speed: string;
  className?: string;
}

/** A row of recent ping checks that slides by, as in the live view. */
export function BeatStrip({ pattern, speed, className }: BeatStripProps) {
  return (
    <span
      aria-hidden
      className={classNames("block overflow-hidden", className)}
    >
      <span
        className="site-marquee flex w-[200%] gap-0.5"
        style={{ "--site-speed": speed } as CSSProperties}
      >
        {checkBeats(pattern).map((state, index) => (
          <span
            key={index}
            className={classNames("h-5 flex-1 rounded-[2px]", BEAT_LOOK[state])}
          />
        ))}
      </span>
    </span>
  );
}
