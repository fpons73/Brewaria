import { z } from "zod";

import { numberField, numberText, parseNumber, textOrNull } from "@/lib/form-values";
import type { Condition, Item, ItemInput, ItemKind } from "@/lib/types";

const KINDS = ["label", "cap", "coaster", "glass", "other"] as const satisfies readonly ItemKind[];
const CONDITIONS = ["mint", "excellent", "good", "fair", "poor"] as const satisfies readonly Condition[];

/** Colnect codes look like `ES-CAP-123`; other values are allowed with a warning (04 §5). */
export const COLNECT_PATTERN = /^[A-Z]{2}-[A-Z]{3}-\d+$/;

export const itemFormSchema = z.object({
  kind: z.enum(KINDS, "El tipo es obligatorio"),
  name: z.string(),
  colnectCode: z.string(),
  year: numberField("Año no válido", 1800, 2100, true),
  quantity: z.string().refine((text) => {
    const value = parseNumber(text);
    return value === null || (Number.isInteger(value) && value >= 1);
  }, "La cantidad debe ser un entero mayor o igual que 1"),
  condition: z.union([z.enum(CONDITIONS), z.literal("")]),
  estimatedValue: numberField("Debe ser un importe mayor o igual que 0"),
  paidPrice: numberField("Debe ser un importe mayor o igual que 0"),
  acquiredOn: z.string(),
  rating: z.number().int().min(1).max(5).nullable(),
  sizeMm: numberField("Debe ser un número mayor o igual que 0"),
  shape: z.string(),
  material: z.string(),
  notes: z.string(),
});

export type ItemFormValues = z.infer<typeof itemFormSchema>;

export function emptyItemForm(kind: ItemKind = "label"): ItemFormValues {
  return {
    kind,
    name: "",
    colnectCode: "",
    year: "",
    quantity: "1",
    condition: "",
    estimatedValue: "",
    paidPrice: "",
    acquiredOn: "",
    rating: null,
    sizeMm: "",
    shape: "",
    material: "",
    notes: "",
  };
}

export function itemToFormValues(item: Item): ItemFormValues {
  return {
    kind: item.kind,
    name: item.name ?? "",
    colnectCode: item.colnectCode ?? "",
    year: numberText(item.year),
    quantity: String(item.quantity),
    condition: item.condition ?? "",
    estimatedValue: numberText(item.estimatedValue),
    paidPrice: numberText(item.paidPrice),
    acquiredOn: item.acquiredOn ?? "",
    rating: item.rating,
    sizeMm: numberText(item.sizeMm),
    shape: item.shape ?? "",
    material: item.material ?? "",
    notes: item.notes ?? "",
  };
}

export function itemFormValuesToInput(values: ItemFormValues): ItemInput {
  return {
    kind: values.kind,
    name: textOrNull(values.name),
    colnectCode: textOrNull(values.colnectCode)?.toUpperCase() ?? null,
    year: parseNumber(values.year),
    quantity: parseNumber(values.quantity) ?? 1,
    condition: values.condition === "" ? null : values.condition,
    estimatedValue: parseNumber(values.estimatedValue),
    paidPrice: parseNumber(values.paidPrice),
    acquiredOn: textOrNull(values.acquiredOn),
    rating: values.rating,
    sizeMm: parseNumber(values.sizeMm),
    shape: textOrNull(values.shape),
    material: textOrNull(values.material),
    notes: textOrNull(values.notes),
  };
}
