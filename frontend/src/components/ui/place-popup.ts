/** Free space between the popup, its button and the edge of the window. */
const GAP = 6;

/** Opens upwards if there is less space than this below, and more above. */
const COMFORTABLE_HEIGHT = 280;

/**
 * Puts a popup below a button, or above it near the bottom of the window. It
 * is at least as wide as the button and never leaves the window.
 */
export function placePopup(
  popup: HTMLElement,
  button: HTMLElement,
  align: "start" | "end",
) {
  const box = button.getBoundingClientRect();
  const width = document.documentElement.clientWidth;
  const height = window.innerHeight;
  const below = height - box.bottom - 2 * GAP;
  const above = box.top - 2 * GAP;
  const opensUp = below < COMFORTABLE_HEIGHT && above > below;
  // A button near the far edge leaves no room on its own side.
  const fromRight = align === "end" || box.left > width * 0.7;
  Object.assign(popup.style, {
    top: opensUp ? "auto" : `${box.bottom + GAP}px`,
    bottom: opensUp ? `${height - box.top + GAP}px` : "auto",
    left: fromRight ? "auto" : `${Math.max(GAP, box.left)}px`,
    right: fromRight ? `${Math.max(GAP, width - box.right)}px` : "auto",
    minWidth: `${Math.min(box.width, width - 2 * GAP)}px`,
    maxWidth: `min(24rem, ${width - 2 * GAP}px)`,
    maxHeight: `${Math.max(120, Math.min(360, opensUp ? above : below))}px`,
  });
}
