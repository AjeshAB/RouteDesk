import { formatMs } from "@/lib/format/measurements";

/** Every ping of a check in order, in milliseconds. Lost ones say so. */
export function RoundTrips({ times }: { times: (number | null)[] }) {
  return (
    <ol className="flex flex-wrap gap-1">
      {times.map((time, index) => (
        <li
          key={index}
          className={`rounded-md px-1.5 py-0.5 text-sm whitespace-nowrap ${
            time === null ? "bg-bad-soft text-bad font-semibold" : "bg-well"
          }`}
        >
          {time === null ? "Lost" : formatMs(time).replace(" ms", "")}
        </li>
      ))}
    </ol>
  );
}
