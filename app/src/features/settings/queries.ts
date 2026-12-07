import { useMutation, useMutationState, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { api } from "@/lib/api";
import type { BackupSummary } from "@/lib/settings";

export const BACKUP_MUTATION_KEY = ["backup"];

export function useAppInfo() {
  return useQuery({ queryKey: ["app-info"], queryFn: api.getAppInfo, staleTime: Infinity });
}

export function useSettings() {
  return useQuery({ queryKey: ["settings"], queryFn: api.getSettings });
}

export function useBackups() {
  return useQuery({ queryKey: ["backups"], queryFn: api.listBackups });
}

/** Manual (`true`) or automatic (`false`) backup. Shares state with the status bar. */
export function useRunBackup(manual: boolean) {
  const client = useQueryClient();
  return useMutation({
    mutationKey: BACKUP_MUTATION_KEY,
    mutationFn: () => api.runBackup(manual),
    // The automatic backup reports failures in the status bar only (05-UI-UX §4).
    meta: { silentError: !manual },
    onSuccess: (backup) => {
      if (manual && backup) toast.success(`Backup creado: ${backup.fileName}`);
      void client.invalidateQueries({ queryKey: ["backups"] });
      void client.invalidateQueries({ queryKey: ["settings"] });
    },
  });
}

export type BackupStatus =
  | { state: "idle" }
  | { state: "running" }
  | { state: "done"; backup: BackupSummary | null }
  | { state: "failed"; error: unknown };

/** State of the latest backup run in this session (manual or automatic). */
export function useBackupStatus(): BackupStatus {
  const runs = useMutationState({
    filters: { mutationKey: BACKUP_MUTATION_KEY },
    select: (m) => m.state,
  });
  const last = runs[runs.length - 1];
  if (!last || last.status === "idle") return { state: "idle" };
  if (last.status === "pending") return { state: "running" };
  if (last.status === "error") return { state: "failed", error: last.error };
  return { state: "done", backup: (last.data as BackupSummary | null) ?? null };
}
