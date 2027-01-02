import type { CSSProperties } from "react";

const POINTS = [
  "A forecast for every link on the customer dashboard",
  "Best and worst links and locations of the last 30 days",
  "Alerts for links and locations that are down or weak",
];

/**
 * The forecasts: RouteDesk reads each link's own past and warns before it
 * turns weak. They follow fixed rules, so the page does not call them AI.
 */
export function Insights() {
  return (
    <section
      id="insights"
      className="mx-auto max-w-[70rem] scroll-mt-24 px-6 py-[88px]"
    >
      <div className="site-reveal bg-night text-on-night flex flex-wrap items-center gap-10 rounded-[20px] p-7 lg:p-12">
        <div className="flex min-w-0 flex-[1_1_23rem] flex-col gap-4">
          <span className="font-code text-on-night-muted text-[13px]">
            Insights
          </span>
          <h2 className="text-[30px] leading-[1.1] font-semibold tracking-[-0.02em] lg:text-[42px]">
            See trouble coming before the link goes down
          </h2>
          <p className="text-on-night-muted text-[17px]">
            RouteDesk reads each link&apos;s own past, spots latency and packet
            loss that are creeping up, and tells you which links may turn weak.
          </p>
          <ul className="flex flex-col gap-2.5">
            {POINTS.map((point) => (
              <li key={point} className="flex gap-2.5">
                <span aria-hidden className="font-code text-night-accent">
                  —
                </span>
                {point}
              </li>
            ))}
          </ul>
        </div>
        <ForecastCard />
      </div>
    </section>
  );
}

/** Latency of one made-up link, drawn as it rises, with the forecast ahead. */
function ForecastCard() {
  const insight = "Latency is rising. Expect weak in 4 days.";
  return (
    <div className="border-night-line bg-night-raised flex min-w-0 flex-[1_1_26rem] flex-col gap-3.5 rounded-[20px] border p-5">
      <div className="flex justify-between text-[13px]">
        <strong>Branch 014 · latency</strong>
        <span className="text-on-night-muted">Sample data</span>
      </div>
      <svg
        role="img"
        aria-label="Latency rising over 30 days, with a dashed forecast that crosses the weak level"
        viewBox="0 0 420 160"
        className="h-auto w-full"
      >
        <line
          x1="0"
          y1="52"
          x2="420"
          y2="52"
          className="stroke-night-warn"
          strokeDasharray="4 6"
          strokeWidth="1.5"
        />
        <text x="4" y="44" className="fill-night-warn text-[11px]">
          Weak
        </text>
        <path
          d="M0 130 L30 126 L60 128 L90 120 L120 124 L150 116 L180 118 L210 106 L240 110 L270 96 L300 98"
          fill="none"
          className="site-draw stroke-night-accent"
          strokeWidth="3"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        <path
          d="M300 98 L330 84 L360 72 L390 60 L420 48"
          fill="none"
          className="stroke-night-accent"
          strokeWidth="3"
          strokeDasharray="6 7"
          strokeLinecap="round"
        />
        <circle
          cx="300"
          cy="98"
          r="6"
          className="site-pulse fill-night-accent"
        />
        <circle cx="300" cy="98" r="6" className="fill-night-accent" />
      </svg>
      <p className="bg-night-accent/10 rounded-[14px] px-3.5 py-3 font-semibold">
        <span
          className="site-type border-night-accent inline-block max-w-full overflow-hidden border-r-2 whitespace-nowrap"
          style={
            {
              width: `${insight.length}ch`,
              "--site-letters": insight.length,
            } as CSSProperties
          }
        >
          {insight}
        </span>
      </p>
    </div>
  );
}
