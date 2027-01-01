import Link from "next/link";

/** The last invitation on the landing page. */
export function ClosingCall() {
  return (
    <section className="px-6 pb-24">
      <div className="site-reveal bg-brand text-on-brand mx-auto flex max-w-[70rem] flex-col items-center gap-4 rounded-[20px] px-8 py-16 text-center">
        <h2 className="text-[30px] leading-[1.08] font-semibold tracking-[-0.02em] lg:text-[42px]">
          Tell us about your sites
        </h2>
        <p className="max-w-[35rem] text-lg">
          How many locations and links you look after, and where it hurts today.
          We reply by email.
        </p>
        <div className="flex flex-wrap justify-center gap-3 pt-2">
          <Link
            href="/contact"
            className="bg-panel text-brand-dark rounded-xl px-6 py-3.5 font-bold"
          >
            Contact us
          </Link>
          <Link
            href="/demo"
            className="border-on-brand rounded-xl border-2 px-6 py-3.5 font-bold"
          >
            See the live demo
          </Link>
        </div>
      </div>
    </section>
  );
}
