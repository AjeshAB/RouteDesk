import { useState } from "react";

/** The values of a form, with a function that changes one of them. */
export function useFormState<Values extends object>(initial: Values) {
  const [values, setValues] = useState(initial);

  function setValue<Name extends keyof Values>(
    name: Name,
    value: Values[Name],
  ) {
    setValues((current) => ({ ...current, [name]: value }));
  }

  return [values, setValue] as const;
}
