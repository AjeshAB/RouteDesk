import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listDevices,
  revokeDevice,
  type ListDevicesData,
} from "@/lib/api/generated";

const DEVICES_KEY = ["devices"] as const;

/** One page of logged-in devices, kept up to date while it is on screen. */
export function useDevices(query: NonNullable<ListDevicesData["query"]>) {
  return useQuery({
    queryKey: [...DEVICES_KEY, query],
    queryFn: () => unwrap(listDevices({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: 30_000,
  });
}

/** Logs out one device. */
export function useRevokeDevice() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => unwrap(revokeDevice({ path: { id } })),
    meta: { sound: "delete" },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: DEVICES_KEY }),
  });
}
