/** Finds the alert bell in the top bar, where toasts about alerts fly to. */
const ALERT_BELL = "[data-alert-bell]";

/** The bell shakes a little when a toast lands in it. */
const RING: Keyframe[] = [
  { transform: "rotate(0)" },
  { transform: "rotate(16deg)" },
  { transform: "rotate(-13deg)" },
  { transform: "rotate(9deg)" },
  { transform: "rotate(-5deg)" },
  { transform: "rotate(0)" },
];

/**
 * Lets a toast shrink into the alert bell, so that people see where to find it
 * again, and rings the bell as it lands. Where the bell is out of sight, as on
 * a wall screen in full screen, or for people who asked their device for less
 * motion, the toast only fades. Resolves once it is out of sight.
 */
export async function flyToBell(toast: HTMLElement): Promise<void> {
  const bell = document.querySelector<HTMLElement>(ALERT_BELL);
  const target = bell?.getBoundingClientRect();
  const isCalm = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!bell || !target || target.width === 0 || isCalm) {
    await toast.animate([{ opacity: 1 }, { opacity: 0 }], {
      duration: 180,
      easing: "ease-out",
      fill: "forwards",
    }).finished;
    return;
  }
  const start = toast.getBoundingClientRect();
  const x = target.left + target.width / 2 - (start.left + start.width / 2);
  const y = target.top + target.height / 2 - (start.top + start.height / 2);
  await toast.animate(
    [
      { transform: "none", opacity: 1 },
      // It lifts a little first, as if picked up.
      { transform: "translateY(-4px) scale(0.98)", opacity: 1, offset: 0.15 },
      { transform: `translate(${x}px, ${y}px) scale(0.06)`, opacity: 0.4 },
    ],
    // Slow at the start and quick at the end, as things fall into place.
    {
      duration: 620,
      easing: "cubic-bezier(0.55, 0, 0.75, 0.2)",
      fill: "forwards",
    },
  ).finished;
  bell.animate(RING, { duration: 560, easing: "ease-out" });
}
