import {
  useMutation,
  useQueryClient,
  type UseMutationResult,
} from "@tanstack/react-query";

/**
 * A request that changes a project, location, ISP, link or anything on them.
 *
 * These records show each other's names, counts and history, so everything on
 * screen is loaded again afterwards. Only what is visible sends a request.
 */
export function useChange<Result, Input = void>(
  send: (input: Input) => Promise<Result>,
): UseMutationResult<Result, Error, Input> {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: send,
    onSuccess: () => {
      // Not awaited, so that a deleted record's page can close before it reloads.
      void queryClient.invalidateQueries();
    },
  });
}
