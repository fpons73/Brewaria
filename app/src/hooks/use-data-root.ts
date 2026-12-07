import { useQuery } from "@tanstack/react-query";

import { getDataRoot } from "@/lib/photos";

/** Absolute data folder, needed to turn relative photo paths into `asset:` URLs. */
export function useDataRoot(): string | undefined {
  return useQuery({ queryKey: ["data-root"], queryFn: getDataRoot, staleTime: Infinity }).data;
}
