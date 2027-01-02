import { Plus } from "lucide-react";

const QUESTIONS = [
  {
    question: "Which ISPs does RouteDesk work with?",
    answer:
      "Any ISP. Monitoring pings the static IP of each live link, so it does not depend on the provider.",
  },
  {
    question: "Can customers see our costs or router passwords?",
    answer:
      "No. Customers see their own locations, links, tickets and invoices, without internal notes, costs or passwords.",
  },
  {
    question: "Does it handle GST?",
    answer:
      "Yes. Invoices carry GST, and tax rates and service codes are settings, so a new country needs no new code.",
  },
  {
    question: "Can we bring our existing links?",
    answer:
      "Yes. Import locations and links from Excel. Every mistake is listed before anything is saved.",
  },
  {
    question: "Can we host it ourselves?",
    answer:
      "Yes. The core is open source under the MIT licence and runs on one server with Docker.",
  },
];

/** Answers to what people ask first, each opened on its own. */
export function Questions() {
  return (
    <section
      id="questions"
      className="mx-auto max-w-[54rem] scroll-mt-24 px-6 pb-[88px]"
    >
      <h2 className="site-reveal mb-6 text-center text-[30px] leading-[1.1] font-semibold tracking-[-0.02em] lg:text-[42px]">
        Questions
      </h2>
      <div className="flex flex-col gap-2.5">
        {QUESTIONS.map((item) => (
          <details
            key={item.question}
            className="site-reveal group border-line bg-panel rounded-[18px] border px-5"
          >
            <summary className="flex min-h-14 list-none items-center justify-between gap-3 font-bold [&::-webkit-details-marker]:hidden">
              {item.question}
              <Plus
                size={20}
                aria-hidden
                className="text-brand shrink-0 transition-transform group-open:rotate-45"
              />
            </summary>
            <p className="text-ink-soft mb-4">{item.answer}</p>
          </details>
        ))}
      </div>
    </section>
  );
}
