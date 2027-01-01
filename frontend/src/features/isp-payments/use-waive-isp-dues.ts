import { unwrap } from "@/lib/api/client";
import { waiveIspDues, type IspWaiverInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Takes periods for which there is nothing to pay off the list. */
export function useWaiveIspDues() {
  return useChange((body: IspWaiverInput) => unwrap(waiveIspDues({ body })));
}
