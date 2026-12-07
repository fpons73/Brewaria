import type { BeerFormat, Condition, ItemKind, RatingSource } from "@/lib/types";

export const ITEM_KIND_LABELS: Record<ItemKind, string> = {
  label: "Etiqueta",
  cap: "Chapa",
  coaster: "Posavasos",
  glass: "Cristal",
  other: "Otro",
};

export const FORMAT_LABELS: Record<BeerFormat, string> = {
  bottle: "Botella",
  can: "Lata",
  tap: "Grifo",
  other: "Otro",
};

export const CONDITION_LABELS: Record<Condition, string> = {
  mint: "Nueva",
  excellent: "Excelente",
  good: "Buena",
  fair: "Aceptable",
  poor: "Mala",
};

export function formatDateTime(iso: string): string {
  return new Date(iso).toLocaleString("es-ES", { dateStyle: "medium", timeStyle: "short" });
}

export function formatNumber(value: number | null | undefined, digits = 1): string {
  if (value === null || value === undefined) return "—";
  return value.toLocaleString("es-ES", { maximumFractionDigits: digits });
}

export const RATING_LABELS: Record<RatingSource, string> = {
  mine: "Mía",
  rt: "RateBeer",
  ut: "Untappd",
  ba: "BeerAdvocate",
  avg: "Media",
  style: "Estilo",
};

/** `2024-03-30` → `30 mar 2024`. */
export function formatDate(isoDate: string): string {
  const [year, month, day] = isoDate.split("-").map(Number);
  if (!year || !month || !day) return isoDate;
  return new Date(year, month - 1, day).toLocaleDateString("es-ES", { dateStyle: "medium" });
}
