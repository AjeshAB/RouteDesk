import Link from "next/link";
import type { ComponentProps } from "react";

import { classNames } from "@/lib/class-names";

import { Spinner } from "./spinner";

type Look = "primary" | "secondary" | "danger" | "quiet";

/** `small` fits beside a label in a dense side column. */
type Size = "normal" | "small";

const SIZES: Record<Size, string> = {
  normal: "min-h-11 lg:min-h-10 rounded-control px-4",
  small: "min-h-9 lg:min-h-8 rounded-[10px] px-3 text-sm",
};

const LOOKS: Record<Look, string> = {
  primary: "bg-brand text-on-brand hover:bg-brand-dark",
  secondary: "border border-line bg-panel text-ink hover:bg-well",
  danger: "bg-bad text-on-bad hover:opacity-90",
  quiet: "text-ink-soft hover:bg-well",
};

/**
 * The classes of a button, for other parts that should look like one. Colours
 * change softly on hover, and a press pushes the button in a little, so that
 * people see their click was taken.
 */
export function buttonLook(
  name: Look,
  className?: string,
  size: Size = "normal",
) {
  return classNames(
    "inline-flex items-center justify-center gap-2 font-semibold whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-50",
    SIZES[size],
    "transition-[background-color,opacity,transform] duration-150 ease-out active:not-disabled:scale-[0.97]",
    LOOKS[name],
    className,
  );
}

interface ButtonProps extends ComponentProps<"button"> {
  look?: Look;
  size?: Size;
  /** Shows that work is under way and prevents a second click. */
  isBusy?: boolean;
}

/** A button. Does not submit a form unless `type="submit"` is given. */
export function Button({
  look: name = "secondary",
  size = "normal",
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
      className={buttonLook(name, className, size)}
      {...rest}
    >
      {isBusy ? (
        <>
          <Spinner />
          Please wait…
        </>
      ) : (
        children
      )}
    </button>
  );
}

interface ButtonLinkProps extends ComponentProps<typeof Link> {
  look?: Look;
  size?: Size;
}

/** A link that looks like a button, for moving to another page. */
export function ButtonLink({
  look: name = "secondary",
  size = "normal",
  className,
  ...rest
}: ButtonLinkProps) {
  return <Link className={buttonLook(name, className, size)} {...rest} />;
}
