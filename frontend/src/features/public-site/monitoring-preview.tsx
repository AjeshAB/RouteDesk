import { BeatStrip } from "./beat-strip";

/** Three links whose recent checks slide by. */
export function MonitoringPreview() {
  return (
    <div className="border-line bg-panel flex h-full flex-col justify-center gap-2.5 rounded-2xl border px-3.5">
      <BeatStrip pattern="uuuuuuuuuuuuuuuuuuuuuuuu" speed="14s" />
      <BeatStrip pattern="uuuuuuuwwuuuuuuuuwwwuuuu" speed="18s" />
      <BeatStrip pattern="uuuuuuuuuuudddduuuuuuuuu" speed="11s" />
    </div>
  );
}
