/** Formats hundredths of a percent: 900 is "9%". */
export function formatPercent(basisPoints: number): string {
  return `${basisPoints / 100}%`;
}
