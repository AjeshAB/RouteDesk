import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { createTeam, updateTeam, type TeamInput } from "@/lib/api/generated";

import { TEAMS_KEY } from "./use-teams";

/** Creates a team, or changes the one with the given id. */
export function useSaveTeam(id: string | undefined) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: TeamInput) =>
      id === undefined
        ? unwrap(createTeam({ body }))
        : unwrap(updateTeam({ path: { id }, body })),
    meta: { sound: "save" },
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: TEAMS_KEY }),
        queryClient.invalidateQueries({ queryKey: ["history", "team"] }),
      ]),
  });
}
