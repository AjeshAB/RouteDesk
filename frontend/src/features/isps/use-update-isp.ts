import { unwrap } from "@/lib/api/client";
import { updateIsp, type IspInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes the details of an ISP. */
export function useUpdateIsp(id: string) {
  return useChange((body: IspInput) =>
    unwrap(updateIsp({ path: { id }, body })),
  );
}
