import { ApiError } from "./api-error";

/** What every generated API function resolves to. */
interface ApiResult<T> {
  data?: T;
  error?: unknown;
}

/**
 * Turns the result of a generated API function into plain data, or throws an
 * `ApiError`. This is the form that queries and mutations expect.
 */
export async function unwrap<T>(request: Promise<ApiResult<T>>): Promise<T> {
  const { data, error } = await request;
  if (error !== undefined) {
    throw ApiError.from(error);
  }
  return data as T;
}
