import { useEffect, useRef } from "react";
import { AlertTriangle, CheckCircle2, Loader2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { useBackupStatus, useRunBackup, useSettings } from "@/features/settings/queries";
import { toCommandError } from "@/lib/api";
import { formatDateTime } from "@/lib/labels";

/** Runs the automatic backup once per session (it does nothing when the last one is recent). */
let autoBackupRequested = false;

function useAutoBackup(enabled: boolean) {
  const auto = useRunBackup(false);
  const run = useRef(auto.mutate);
  run.current = auto.mutate;
  useEffect(() => {
    if (!enabled || autoBackupRequested) return;
    autoBackupRequested = true;
    run.current();
  }, [enabled]);
}

/** Bottom bar: last backup, or a non-blocking warning when it failed (05-UI-UX §4). */
export function StatusBar({ readOnly }: { readOnly: boolean | undefined }) {
  useAutoBackup(readOnly === false);
  const status = useBackupStatus();
  const settings = useSettings();
  const retry = useRunBackup(true);
  const lastRun = settings.data?.backupLastRun;

  return (
    <footer
      aria-label="Estado"
      className="flex h-8 shrink-0 items-center gap-2 border-t px-4 text-xs text-muted-foreground"
    >
      <span role="status" className="flex min-w-0 items-center gap-2">
        {status.state === "running" ? (
          <>
            <Loader2 className="size-3.5 animate-spin" aria-hidden />
            Haciendo backup…
          </>
        ) : status.state === "failed" ? (
          <>
            <AlertTriangle className="size-3.5 text-destructive" aria-hidden />
            <span className="truncate text-foreground">
              No se pudo hacer el backup: {toCommandError(status.error).message}
            </span>
          </>
        ) : lastRun ? (
          <>
            <CheckCircle2 className="size-3.5" aria-hidden />
            Último backup: {formatDateTime(lastRun)}
          </>
        ) : readOnly ? null : (
          "Sin backups todavía"
        )}
      </span>
      {status.state === "failed" && (
        <Button variant="ghost" size="sm" className="h-6 px-2 text-xs" onClick={() => retry.mutate()}>
          Reintentar
        </Button>
      )}
    </footer>
  );
}

/** Test hook: lets each test start with a fresh session. */
export function resetAutoBackupForTests() {
  autoBackupRequested = false;
}
