import { ImageOff } from "lucide-react";

import { useDataRoot } from "@/hooks/use-data-root";
import { assetUrl } from "@/lib/photos";
import { cn } from "@/lib/utils";

/** Square thumbnail of a photo path relative to the data folder; a placeholder when empty. */
export function Thumb({
  path,
  alt,
  className,
}: {
  path: string | null | undefined;
  alt: string;
  className?: string;
}) {
  const root = useDataRoot();
  return (
    <div
      className={cn(
        "flex shrink-0 items-center justify-center overflow-hidden rounded-md bg-muted",
        className,
      )}
    >
      {path && root ? (
        <img src={assetUrl(root, path)} alt={alt} loading="lazy" className="size-full object-cover" />
      ) : (
        <ImageOff aria-hidden className="size-1/3 text-muted-foreground/50" />
      )}
    </div>
  );
}
