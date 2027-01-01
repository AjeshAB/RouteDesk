/** Minutes that the reader's clock is ahead of UTC, such as 330 in India. */
export function utcOffsetMinutes(): number {
  return -new Date().getTimezoneOffset();
}
