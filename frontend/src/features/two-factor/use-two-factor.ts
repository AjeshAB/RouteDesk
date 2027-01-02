import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  confirmTwoFactorSetup,
  getTwoFactorStatus,
  replaceBackupCodes,
  startTwoFactorSetup,
  turnOffTwoFactor,
  type PasswordAndCodeRequest,
} from "@/lib/api/generated";

const TWO_FACTOR_KEY = ["two-factor"] as const;

/** Whether two-step sign-in is on for the signed-in person. */
export function useTwoFactorStatus() {
  return useQuery({
    queryKey: TWO_FACTOR_KEY,
    queryFn: () => unwrap(getTwoFactorStatus()),
  });
}

/** Creates a new secret and QR code. Nothing changes at sign-in yet. */
export function useStartTwoFactorSetup() {
  return useMutation({
    mutationFn: () => unwrap(startTwoFactorSetup()),
  });
}

/** Turns it on with a first code, and returns the backup codes. */
export function useConfirmTwoFactorSetup() {
  return useMutation({
    mutationFn: (code: string) =>
      unwrap(confirmTwoFactorSetup({ body: { code } })),
    meta: { sound: "save" },
  });
}

/** Replaces the backup codes. */
export function useReplaceBackupCodes() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: PasswordAndCodeRequest) =>
      unwrap(replaceBackupCodes({ body })),
    meta: { sound: "save" },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: TWO_FACTOR_KEY }),
  });
}

/** Turns it off. */
export function useTurnOffTwoFactor() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: PasswordAndCodeRequest) =>
      unwrap(turnOffTwoFactor({ body })),
    meta: { sound: "delete" },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: TWO_FACTOR_KEY }),
  });
}
