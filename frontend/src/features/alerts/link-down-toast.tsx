"use client";

import { Unplug, X } from "lucide-react";
import { useEffect, useEffectEvent, useRef, useState } from "react";

import { Badge } from "@/components/ui/badge";
import { ButtonLink } from "@/components/ui/button";
import { ICON_BUTTON_LOOK } from "@/components/ui/icon-button-look";
import { useCan } from "@/features/auth/current-user-provider";
import type { WallLink } from "@/lib/api/generated";

import { describeDownLinks } from "./describe-down-links";
import { flyToBell } from "./fly-to-bell";

/** How long a toast stays, in milliseconds, unless the pointer rests on it. */
const SHOWN_FOR = 7_000;

interface LinkDownToastProps {
  links: WallLink[];
  /** Called once the toast has flown into the bell or was followed. */
  onGone: () => void;
}

/**
 * Says that links went down, with a way to look at them. After a while it
 * flies into the alert bell, where the alerts about them wait. It stays while
 * the pointer or the keyboard is on it, so nobody loses it while reading.
 */
export function LinkDownToast({ links, onGone }: LinkDownToastProps) {
  const box = useRef<HTMLLIElement>(null);
  const [isHeld, setIsHeld] = useState(false);
  const [isLeaving, setIsLeaving] = useState(false);
  const canSeeUptime = useCan("monitoring.view");
  const words = describeDownLinks(links);
  const [first] = links;
  const href =
    links.length === 1 && first && canSeeUptime
      ? `/operations/links/${first.link.link_id}/monitoring`
      : "/operations/noc-wall?status=down&sort=newest";

  function leave() {
    if (isLeaving || !box.current) return;
    setIsLeaving(true);
    void flyToBell(box.current).then(onGone);
  }

  const leaveInTime = useEffectEvent(leave);

  // Starts again from the full time when the pointer leaves, which is simpler
  // to follow than a toast that vanishes right after.
  useEffect(() => {
    if (isHeld || isLeaving) return;
    const timer = window.setTimeout(() => leaveInTime(), SHOWN_FOR);
    return () => window.clearTimeout(timer);
  }, [isHeld, isLeaving]);

  return (
    <li
      ref={box}
      className="toast-motion rounded-panel border-line bg-panel pointer-events-auto relative overflow-hidden border shadow-lg"
      onPointerEnter={() => setIsHeld(true)}
      onPointerLeave={() => setIsHeld(false)}
      onFocus={() => setIsHeld(true)}
      onBlur={() => setIsHeld(false)}
    >
      <span
        aria-hidden
        className="bg-bad-mark absolute inset-y-0 left-0 w-1.5"
      />
      <div className="flex items-start gap-3 py-3 pr-2 pl-5">
        <span
          aria-hidden
          className="bg-bad-soft text-bad mt-0.5 grid size-9 shrink-0 place-items-center rounded-full"
        >
          <Unplug size={18} />
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <p className="font-semibold">{words.title}</p>
          <p className="text-ink-muted text-sm">{words.detail}</p>
          <p className="flex flex-wrap items-center gap-2 pt-1">
            {words.cutOff > 0 ? (
              <Badge tone="bad">
                {words.cutOff === 1
                  ? "Site cut off"
                  : `${words.cutOff} sites cut off`}
              </Badge>
            ) : (
              <Badge tone="warn">On backup</Badge>
            )}
            <ButtonLink size="small" href={href} onClick={onGone}>
              View
            </ButtonLink>
          </p>
        </div>
        <button
          type="button"
          aria-label="Put it away with the alerts"
          title="Put it away with the alerts"
          onClick={leave}
          className={ICON_BUTTON_LOOK}
        >
          <X size={18} aria-hidden />
        </button>
      </div>
    </li>
  );
}
