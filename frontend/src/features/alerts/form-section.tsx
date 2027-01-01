import type { ReactNode } from "react";

interface FormSectionProps {
  title: string;
  /** What is wrong with the section as a whole. */
  error?: string;
  children: ReactNode;
}

/** A part of the alert form under its own heading. */
export function FormSection({ title, error, children }: FormSectionProps) {
  return (
    <section className="border-line flex flex-col gap-4 border-t pt-4">
      <h3 className="font-semibold">{title}</h3>
      {error && <p className="text-bad text-sm">{error}</p>}
      {children}
    </section>
  );
}
