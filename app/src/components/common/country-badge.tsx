import { Globe } from "lucide-react";

import { flagUrl } from "@/lib/flags";
import { cn } from "@/lib/utils";

type CountryBadgeProps = {
  name: string | null | undefined;
  code: string | null | undefined;
  className?: string;
  /** Hide the name and show only the flag (with the name as tooltip). */
  flagOnly?: boolean;
};

/** Flag (112×84 source, shown at 4:3) plus country name; a globe when there is no flag. */
export function CountryBadge({ name, code, className, flagOnly = false }: CountryBadgeProps) {
  if (!name) return <span className="text-muted-foreground">—</span>;
  const url = flagUrl(code);
  return (
    <span className={cn("inline-flex items-center gap-2", className)} title={name}>
      {url ? (
        <img
          src={url}
          alt={`Bandera de ${name}`}
          width={28}
          height={21}
          className="h-[21px] w-7 shrink-0 object-contain"
        />
      ) : (
        <Globe aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      )}
      {!flagOnly && <span className="truncate">{name}</span>}
    </span>
  );
}
