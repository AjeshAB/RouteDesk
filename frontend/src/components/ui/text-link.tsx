import Link from "next/link";
import type { ComponentProps } from "react";

/** A link to another page, inside text or a table. */
export function TextLink(
  props: Omit<ComponentProps<typeof Link>, "className">,
) {
  return (
    <Link
      className="text-brand font-semibold underline-offset-4 hover:underline"
      {...props}
    />
  );
}
