import { ApiError } from "@/lib/api/api-error";

import type { ActionSound, Sound } from "./sound";

/** What a change tells the sound player about itself. */
export interface SoundMeta extends Record<string, unknown> {
  /** Played when it succeeds. Left out, a change plays nothing at all. */
  sound?: ActionSound;
}

declare module "@tanstack/react-query" {
  interface Register {
    mutationMeta: SoundMeta;
  }
}

/** Failures that send people to another page, where a sound would confuse. */
const QUIET_FAILURES = new Set(["not_signed_in", "password_change_required"]);

/** The sound for a change that worked, if any. */
export function soundAfterSuccess(meta: SoundMeta | undefined): Sound | null {
  const sound = meta?.sound;
  return sound === undefined || sound === "none" ? null : sound;
}

/**
 * The sound for a change that failed. Only changes that would have played a
 * sound on success play one on failure, so quiet requests stay quiet.
 */
export function soundAfterError(
  meta: SoundMeta | undefined,
  error: unknown,
): Sound | null {
  if (soundAfterSuccess(meta) === null) return null;
  return QUIET_FAILURES.has(ApiError.from(error).code) ? null : "error";
}
