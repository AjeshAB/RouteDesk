import type { ErrorBody } from "./generated";

/** An error answer from the API, or a failure to reach it. */
export class ApiError extends Error {
  constructor(
    /** Stable code, such as `not_signed_in`. */
    readonly code: string,
    message: string,
    /** Messages per form field, when input was not valid. */
    readonly fields: Record<string, string> = {},
  ) {
    super(message);
    this.name = "ApiError";
  }

  /** Makes sense of anything a request can fail with. */
  static from(error: unknown): ApiError {
    if (error instanceof ApiError) return error;
    if (isErrorBody(error)) {
      return new ApiError(error.code, error.message, error.fields ?? {});
    }
    return new ApiError(
      "unreachable",
      "RouteDesk could not be reached. Please check your connection and try again.",
    );
  }
}

function isErrorBody(value: unknown): value is ErrorBody {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    "message" in value
  );
}
