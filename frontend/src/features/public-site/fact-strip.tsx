/** What RouteDesk keeps and checks, in numbers that are true of every install. */
const FACTS = [
  { figure: "1 min", text: "between checks of every live link" },
  { figure: "1 year", text: "of uptime, latency and packet loss per link" },
  { figure: "30 days", text: "of every single ping, kept for looking back" },
  { figure: "65", text: "details per link, from request to the end" },
];

/** A row of figures below the hero. */
export function FactStrip() {
  return (
    <section
      aria-label="RouteDesk in numbers"
      className="mx-auto max-w-[70rem] px-6 pt-12 pb-6"
    >
      <dl className="site-reveal grid grid-cols-[repeat(auto-fit,minmax(13.75rem,1fr))] gap-3.5">
        {FACTS.map((fact) => (
          <div
            key={fact.figure}
            className="border-line bg-panel flex flex-col-reverse rounded-[20px] border p-5"
          >
            <dt className="text-ink-soft">{fact.text}</dt>
            <dd className="font-code text-[30px] font-medium">{fact.figure}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
