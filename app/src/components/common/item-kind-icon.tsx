import { CircleDot, GlassWater, Package, Square, Tag } from "lucide-react";

import { ITEM_KIND_LABELS } from "@/lib/labels";
import type { ItemKind } from "@/lib/types";
import { cn } from "@/lib/utils";

const ICONS = { label: Tag, cap: CircleDot, coaster: Square, glass: GlassWater, other: Package };
const COLORS: Record<ItemKind, string> = {
  label: "text-amber-600 dark:text-amber-400",
  cap: "text-sky-600 dark:text-sky-400",
  coaster: "text-emerald-600 dark:text-emerald-400",
  glass: "text-violet-600 dark:text-violet-400",
  other: "text-muted-foreground",
};

export function ItemKindIcon({
  kind,
  withLabel = false,
  className,
}: {
  kind: ItemKind;
  withLabel?: boolean;
  className?: string;
}) {
  const Icon = ICONS[kind];
  return (
    <span className={cn("inline-flex items-center gap-1.5", className)}>
      <Icon aria-hidden className={cn("size-4", COLORS[kind])} />
      {withLabel ? (
        <span>{ITEM_KIND_LABELS[kind]}</span>
      ) : (
        <span className="sr-only">{ITEM_KIND_LABELS[kind]}</span>
      )}
    </span>
  );
}
