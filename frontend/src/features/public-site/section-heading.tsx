import { classNames } from "@/lib/class-names";

interface SectionHeadingProps {
  /** A short label above the heading. */
  label: string;
  title: string;
  text?: string;
  isCentred?: boolean;
}

/** The label, heading and optional line that open a part of the landing page. */
export function SectionHeading({
  label,
  title,
  text,
  isCentred = false,
}: SectionHeadingProps) {
  return (
    <div
      className={classNames(
        "site-reveal mb-9 flex max-w-[45rem] flex-col gap-2.5",
        isCentred && "mx-auto items-center text-center",
      )}
    >
      <span className="font-code text-ink-muted text-[13px]">{label}</span>
      <h2 className="text-[30px] leading-[1.1] font-semibold tracking-[-0.02em] lg:text-[42px]">
        {title}
      </h2>
      {text && <p className="text-ink-soft text-[17px]">{text}</p>}
    </div>
  );
}
