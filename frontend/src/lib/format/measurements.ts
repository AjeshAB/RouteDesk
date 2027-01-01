/** Writes milliseconds: "0 ms", "8.4 ms", "120 ms". */
export function formatMs(value: number | null | undefined): string {
  if (value === null || value === undefined) return "–";
  if (value === 0) return "0 ms";
  if (value < 0.05) return "<0.1 ms";
  return `${value < 9.95 ? value.toFixed(1) : Math.round(value)} ms`;
}

/** Writes a share of lost pings: "0%", "0.4%", "12%". */
export function formatLoss(value: number | null | undefined): string {
  if (value === null || value === undefined) return "–";
  if (value > 0 && value < 0.1) return "<0.1%";
  return `${Number(value.toFixed(value < 10 ? 1 : 0))}%`;
}

/**
 * Writes an uptime with two decimals. Rounded down, so that a link with any
 * outage never shows 100%.
 */
export function formatUptime(value: number | null | undefined): string {
  if (value === null || value === undefined) return "–";
  return `${(Math.floor(value * 100 + 1e-6) / 100).toFixed(2)}%`;
}
