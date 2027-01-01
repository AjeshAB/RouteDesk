/** Writes the speed of a link, such as "100 down, 50 up (Mbps)". */
export function formatSpeed(
  download: number | null | undefined,
  upload: number | null | undefined,
): string {
  const parts = [
    typeof download === "number" && `${download} down`,
    typeof upload === "number" && `${upload} up`,
  ].filter(Boolean);
  return parts.length > 0 ? `${parts.join(", ")} (Mbps)` : "";
}
