import { ApiError } from "@/lib/api/api-error";

import { Alert } from "./alert";

/** Shows why a request failed, or nothing if it did not. */
export function ErrorAlert({ error }: { error: unknown }) {
  if (!error) return null;
  return <Alert tone="bad">{ApiError.from(error).message}</Alert>;
}
