import { unwrap } from "@/lib/api/client";
import { moveLink, type StageChange } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Moves a link to another stage. */
export function useMoveLink(linkId: string) {
  return useChange(
    (body: StageChange) => unwrap(moveLink({ path: { id: linkId }, body })),
    "status",
  );
}
