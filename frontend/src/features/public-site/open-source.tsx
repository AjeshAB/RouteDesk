import { SOURCE_CODE_URL } from "./site-links";

/** That RouteDesk is open source, with the commands that start it. */
export function OpenSource() {
  return (
    <section
      id="open-source"
      className="mx-auto max-w-[70rem] scroll-mt-24 px-6 pb-[88px]"
    >
      <div className="site-reveal border-line bg-panel flex flex-wrap items-center gap-8 rounded-[20px] border p-7 lg:p-10">
        <div className="flex min-w-0 flex-[1_1_22rem] flex-col gap-3.5">
          <span className="font-code text-ink-muted text-[13px]">
            Open source
          </span>
          <h2 className="text-[30px] leading-[1.1] font-semibold tracking-[-0.02em] lg:text-4xl">
            Run it on your own server
          </h2>
          <p className="text-ink-soft text-[17px]">
            The core of RouteDesk is free under the MIT licence. You need a
            server with Docker and a domain name.
          </p>
          <a
            href={SOURCE_CODE_URL}
            className="border-line bg-well text-ink hover:bg-ground self-start rounded-xl border px-5 py-3 font-bold"
          >
            View the code on GitHub
          </a>
        </div>
        <pre className="bg-night text-on-night font-code min-w-0 flex-[1_1_27rem] overflow-x-auto rounded-[18px] p-5 text-[13px] leading-[1.7]">
          {[
            "git clone https://github.com/AjeshAB/RouteDesk.git",
            "cd RouteDesk/self-host",
            "cp .env.example .env",
            "docker compose up -d --build",
          ].join("\n")}
        </pre>
      </div>
    </section>
  );
}
