import {
  useMutation,
  useQueryClient,
  type UseMutationResult,
} from "@tanstack/react-query";

import type { ActionSound } from "@/lib/sounds/sound";

/**
 * A request that changes a project, location, ISP, link or anything on them.
 *
 * These records show each other's names, counts and history, so everything on
 * screen is loaded again afterwards. Only what is visible sends a request.
 *
 * `sound` is played once it worked, and the error sound if it failed. Saving is
 * the default; give "delete" or "status" for those, or "none" for changes that
 * people do not make on purpose.
 */
export function useChange<Result, Input = void>(
  send: (input: Input) => Promise<Result>,
  sound: ActionSound = "save",
): UseMutationResult<Result, Error, Input> {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: send,
    meta: { sound },
    onSuccess: () => {
      // Not awaited, so that a deleted record's page can close before it reloads.
      void queryClient.invalidateQueries();
    },
  });
}
