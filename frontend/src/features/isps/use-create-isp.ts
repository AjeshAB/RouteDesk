import { unwrap } from "@/lib/api/client";
import { createIsp, type IspInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds an ISP. */
export function useCreateIsp() {
  return useChange((body: IspInput) => unwrap(createIsp({ body })));
}
