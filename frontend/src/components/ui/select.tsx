import type { ComponentProps } from "react";

import { classNames } from "@/lib/class-names";

import { CONTROL_LOOK } from "./text-input";

/** A drop-down list. */
export function Select({ className, ...rest }: ComponentProps<"select">) {
  return <select className={classNames(CONTROL_LOOK, className)} {...rest} />;
}
