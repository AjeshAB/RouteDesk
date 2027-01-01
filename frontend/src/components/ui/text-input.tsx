import type { ComponentProps } from "react";

import { classNames } from "@/lib/class-names";

/** Shared by text inputs and selects, so they line up side by side. */
export const CONTROL_LOOK =
  "min-h-11 lg:min-h-10 w-full rounded-control border border-line-strong bg-panel px-3.5 aria-invalid:border-bad disabled:bg-well";

/** A single-line input. */
export function TextInput({ className, ...rest }: ComponentProps<"input">) {
  return <input className={classNames(CONTROL_LOOK, className)} {...rest} />;
}
