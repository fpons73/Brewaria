import { ITEM_KIND_LABELS } from "@/lib/labels";
import type { Item } from "@/lib/types";

/** Display name of an item: its name, else its Colnect code, else its kind. */
export function itemTitle(item: Pick<Item, "kind" | "name" | "colnectCode">): string {
  return item.name ?? item.colnectCode ?? ITEM_KIND_LABELS[item.kind];
}
