import { MutationCache, QueryCache, QueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { toCommandError } from "@/lib/api";

/** Red toast with the command's `code` and `message` (05-UI-UX §4). */
export function showError(error: unknown, retry?: () => void) {
  const { code, message } = toCommandError(error);
  toast.error(message, {
    description: code,
    action: retry ? { label: "Reintentar", onClick: retry } : undefined,
  });
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: (error, query) => showError(error, () => void query.fetch()),
  }),
  mutationCache: new MutationCache({
    onError: (error, _variables, _context, mutation) => {
      if (!mutation.options.meta?.silentError) showError(error);
    },
  }),
  defaultOptions: {
    queries: { retry: false, refetchOnWindowFocus: false, staleTime: 30_000 },
  },
});

declare module "@tanstack/react-query" {
  interface Register {
    mutationMeta: { silentError?: boolean };
  }
}
