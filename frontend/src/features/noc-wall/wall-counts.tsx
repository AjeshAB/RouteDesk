import type { NocWall } from "@/lib/api/generated";

interface Count {
  label: string;
  value: number;
  meaning: string;
  /** Marks a count that needs someone, beside its word, never by colour alone. */
  mark: string;
}

/** The figures at the top of the wall, large enough to read across a room. */
export function WallCounts({ wall }: { wall: NocWall | undefined }) {
  const counts: Count[] = [
    {
      label: "Links down",
      value: wall?.down ?? 0,
      meaning: "No answer",
      mark: "bg-bad-mark",
    },
    {
      label: "Links weak",
      value: wall?.weak ?? 0,
      meaning: "Slow or losing packets",
      mark: "bg-warn-mark",
    },
    {
      label: "Sites cut off",
      value: wall?.locations_down ?? 0,
      meaning: "No link works",
      mark: "bg-bad-mark",
    },
    {
      label: "Sites on backup",
      value: wall?.locations_on_backup ?? 0,
      meaning: "Another link works",
      mark: "bg-warn-mark",
    },
    {
      label: "Links up",
      value: wall?.up ?? 0,
      meaning: "Working",
      mark: "bg-good-mark",
    },
  ];
  return (
    <dl className="grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-5">
      {counts.map(({ label, value, meaning, mark }) => (
        <div
          key={label}
          className="rounded-panel border-line bg-panel border px-4 py-3"
        >
          <dt className="flex items-center gap-2 font-medium">
            <span aria-hidden className={`size-2.5 rounded-full ${mark}`} />
            {label}
          </dt>
          <dd>
            <span className="block text-4xl font-semibold tracking-tight [font-variant-numeric:normal]">
              {wall ? value : "–"}
            </span>
            <span className="text-ink-muted block text-sm">{meaning}</span>
          </dd>
        </div>
      ))}
    </dl>
  );
}
