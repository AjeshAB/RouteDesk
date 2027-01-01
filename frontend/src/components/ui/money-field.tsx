"use client";

import { useState } from "react";

import { moneyToText, textToMoney } from "@/lib/format/money";

import { TextField } from "./text-field";

interface MoneyFieldProps {
  label: string;
  hint?: string;
  error?: string;
  required?: boolean;
  /** Amount in hundredths, such as paise. */
  value: number | null | undefined;
  /** Receives null while the text is not an amount. */
  onChange: (amount: number | null) => void;
}

/** An input for an amount, typed in whole units such as rupees. */
export function MoneyField({
  value,
  onChange,
  hint,
  error,
  ...rest
}: MoneyFieldProps) {
  // Kept as typed, because "20." is on its way to "20.50".
  const [text, setText] = useState(moneyToText(value));
  const isUnclear = text !== "" && textToMoney(text) === null;
  return (
    <TextField
      {...rest}
      inputMode="decimal"
      hint={hint}
      error={isUnclear ? "Enter an amount such as 2000 or 2000.50." : error}
      value={text}
      onChange={(next) => {
        setText(next);
        onChange(textToMoney(next));
      }}
    />
  );
}
