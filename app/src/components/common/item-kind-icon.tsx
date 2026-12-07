import { CircleDot, GlassWater, Package, Square, Tag } from "lucide-react";

import { ITEM_KIND_LABELS } from "@/lib/labels";
import type { ItemKind } from "@/lib/types";
import { cn } from "@/lib/utils";

const ICONS = { label: Tag, cap: CircleDot, coaster: Square, glass: GlassWater, other: Package };
/** Each kind keeps one series color everywhere (icons and charts). */
export const KIND_COLORS: Record<ItemKind, string> = {
  label: "var(--series-1)",
  cap: "var(--series-2)",
  coaster: "var(--series-3)",
  glass: "var(--series-4)",
  other: "var(--series-5)",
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
      <Icon aria-hidden className="size-4" style={{ color: KIND_COLORS[kind] }} />
      {withLabel ? (
        <span>{ITEM_KIND_LABELS[kind]}</span>
      ) : (
        <span className="sr-only">{ITEM_KIND_LABELS[kind]}</span>
      )}
    </span>
  );
}
