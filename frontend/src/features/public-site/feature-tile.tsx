import type { ReactNode } from "react";

interface FeatureTileProps {
  title: string;
  text: string;
  /** A small moving picture of the feature, drawn with made-up data. */
  preview: ReactNode;
}

/** One feature of the landing page, with its picture above. */
export function FeatureTile({ title, text, preview }: FeatureTileProps) {
  return (
    <div className="site-reveal border-line bg-ground flex flex-col gap-2.5 rounded-2xl border p-5">
      <div aria-hidden className="h-[130px]">
        {preview}
      </div>
      <h3 className="mt-1.5 text-xl font-semibold">{title}</h3>
      <p className="text-ink-soft">{text}</p>
    </div>
  );
}
