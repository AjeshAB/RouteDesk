import { expect, test } from "vitest";

import { ApiError } from "@/lib/api/api-error";

import { soundAfterError, soundAfterSuccess } from "./mutation-sounds";

test("plays the sound a change asks for", () => {
  expect(soundAfterSuccess({ sound: "save" })).toBe("save");
  expect(soundAfterSuccess({ sound: "delete" })).toBe("delete");
  expect(soundAfterSuccess({ sound: "status" })).toBe("status");
});

test("stays quiet for changes without a sound", () => {
  expect(soundAfterSuccess(undefined)).toBeNull();
  expect(soundAfterSuccess({})).toBeNull();
  expect(soundAfterSuccess({ sound: "none" })).toBeNull();
});

test("plays the error sound when a change with a sound fails", () => {
  const refused = new ApiError("invalid_input", "Please check the form.");
  expect(soundAfterError({ sound: "save" }, refused)).toBe("error");
  expect(soundAfterError({ sound: "delete" }, new Error("lost"))).toBe("error");
});

test("keeps failures quiet for quiet changes and ended sessions", () => {
  const refused = new ApiError("invalid_input", "Please check the form.");
  expect(soundAfterError(undefined, refused)).toBeNull();
  expect(soundAfterError({ sound: "none" }, refused)).toBeNull();
  const signedOut = new ApiError("not_signed_in", "Please log in.");
  expect(soundAfterError({ sound: "save" }, signedOut)).toBeNull();
});
