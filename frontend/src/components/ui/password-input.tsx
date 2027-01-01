"use client";

import { Eye, EyeOff } from "lucide-react";
import { useState, type ComponentProps } from "react";

import { TextInput } from "./text-input";

/** A password input with a button to show what was typed. */
export function PasswordInput(
  props: Omit<ComponentProps<typeof TextInput>, "type">,
) {
  const [isShown, setIsShown] = useState(false);
  const Icon = isShown ? EyeOff : Eye;
  return (
    <div className="relative">
      <TextInput
        type={isShown ? "text" : "password"}
        {...props}
        className="pr-12"
      />
      <button
        type="button"
        onClick={() => setIsShown(!isShown)}
        aria-label={isShown ? "Hide password" : "Show password"}
        className="rounded-control text-ink-muted absolute inset-y-0 right-0 grid w-11 place-items-center"
      >
        <Icon size={18} aria-hidden />
      </button>
    </div>
  );
}
