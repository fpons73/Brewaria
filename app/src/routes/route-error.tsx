import { isRouteErrorResponse, Link, useRouteError } from "react-router";
import { TriangleAlert } from "lucide-react";

import { EmptyState } from "@/components/common/empty-state";
import { Button } from "@/components/ui/button";

/** Shown instead of a blank window when a screen crashes while rendering. */
export function RouteError() {
  const error = useRouteError();
  const message = isRouteErrorResponse(error)
    ? `${error.status} ${error.statusText}`
    : error instanceof Error
      ? error.message
      : String(error);
  return (
    <div className="flex min-h-screen items-center justify-center bg-background p-6 text-foreground">
      <EmptyState
        icon={<TriangleAlert />}
        title="Algo ha fallado en esta pantalla"
        description={message}
        action={
          <div className="flex gap-2">
            <Button onClick={() => window.location.reload()}>Recargar</Button>
            <Button variant="outline" asChild>
              <Link to="/">Ir al panel</Link>
            </Button>
          </div>
        }
      />
    </div>
  );
}
