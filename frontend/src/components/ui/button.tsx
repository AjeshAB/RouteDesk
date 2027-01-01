import Link from "next/link";
import type { ComponentProps } from "react";

import { classNames } from "@/lib/class-names";

type Look = "primary" | "secondary" | "danger" | "quiet";

const LOOKS: Record<Look, string> = {
  primary: "bg-brand text-on-brand hover:bg-brand-dark",
  secondary: "border border-line bg-panel text-ink hover:bg-well",
  danger: "bg-bad text-on-bad hover:opacity-90",
  quiet: "text-ink-soft hover:bg-well",
};

/** The classes of a button, for other parts that should look like one. */
export function buttonLook(name: Look, className?: string) {
  return classNames(
    "inline-flex min-h-11 lg:min-h-10 items-center justify-center gap-2 rounded-control px-4 font-semibold whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-50",
    LOOKS[name],
    className,
  );
}

interface ButtonProps extends ComponentProps<"button"> {
  look?: Look;
  /** Shows that work is under way and prevents a second click. */
  isBusy?: boolean;
}

/** A button. Does not submit a form unless `type="submit"` is given. */
export function Button({
  look: name = "secondary",
  isBusy = false,
  type = "button",
  disabled,
  className,
  children,
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      disabled={disabled || isBusy}
      className={buttonLook(name, className)}
      {...rest}
    >
      {isBusy ? "Please wait…" : children}
    </button>
  );
}

interface ButtonLinkProps extends ComponentProps<typeof Link> {
  look?: Look;
}

/** A link that looks like a button, for moving to another page. */
export function ButtonLink({
  look: name = "secondary",
  className,
  ...rest
}: ButtonLinkProps) {
  return <Link className={buttonLook(name, className)} {...rest} />;
}
