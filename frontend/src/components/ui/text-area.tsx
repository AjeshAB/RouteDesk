import type { ComponentProps } from "react";

import { classNames } from "@/lib/class-names";

import { CONTROL_LOOK } from "./text-input";

/** An input for several lines of text. */
export function TextArea({
  className,
  rows = 3,
  ...rest
}: ComponentProps<"textarea">) {
  return (
    <textarea
      rows={rows}
      className={classNames(CONTROL_LOOK, "py-2.5", className)}
      {...rest}
    />
  );
}
