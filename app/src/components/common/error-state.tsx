import { TriangleAlert } from "lucide-react";

import { EmptyState } from "@/components/common/empty-state";
import { Button } from "@/components/ui/button";
import { toCommandError } from "@/lib/api";

/** A query that failed: never shown as "no data" (05-UI-UX §4). */
export function ErrorState({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { code, message } = toCommandError(error);
  return (
    <EmptyState
      icon={<TriangleAlert />}
      title="No se han podido cargar los datos"
      description={`${message} (${code})`}
      action={<Button variant="outline" onClick={onRetry}>Reintentar</Button>}
    />
  );
}
