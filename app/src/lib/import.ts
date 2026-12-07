import type { ItemKind } from "@/lib/types";

/** Import and export contracts (04-API-Y-FLUJOS §3.5–3.6). */

export type ImportKind = "colnect_csv" | "colnect_xlsx" | "collection_xlsx";
export type ImportMode = "merge" | "replace";
export type ExportFormat = "csv" | "xlsx";

export type BeerTarget =
  | "name"
  | "fermentation"
  | "bjcpStyle"
  | "family"
  | "styleOrigin"
  | "labelStyle"
  | "abv"
  | "ibu"
  | "smr"
  | "city"
  | "country"
  | "brewery"
  | "collaboration"
  | "format"
  | "volume"
  | "glassware"
  | "price"
  | "bestBefore"
  | "drankAt"
  | "ratingRt"
  | "ratingUt"
  | "ratingBa"
  | "ratingAvg"
  | "ratingMine"
  | "ratingStyle";

export type ItemTarget =
  | "kind"
  | "colnectCode"
  | "itemName"
  | "year"
  | "quantity"
  | "condition"
  | "estimatedValue"
  | "paidPrice"
  | "acquiredOn"
  | "itemRating"
  | "sizeMm"
  | "shape"
  | "material"
  | "notes";

export type ImportTarget = BeerTarget | ItemTarget;

export type ImportPreview = {
  fileName: string;
  fileSize: number;
  detectedKind: ImportKind;
  encoding: string | null;
  sheet: string | null;
  columns: string[];
  sampleRows: string[][];
  rowsTotal: number;
  suggestedMapping: (ImportTarget | null)[];
};

export type ImportOptions = {
  mapping: (ImportTarget | null)[];
  mode: ImportMode;
  defaultKind?: ItemKind;
};

export type ImportIssue = { row: number; severity: "error" | "warning"; message: string };

export type ImportReport = {
  importId: number;
  detectedKind: ImportKind;
  rowsTotal: number;
  rowsCreated: number;
  rowsUpdated: number;
  rowsSkipped: number;
  rowsFailed: number;
  beersTrashed: number;
  errors: ImportIssue[];
  ignoredColumns: string[];
};

export type ImportProgress = { done: number; total: number };

export type ExportResult = { path: string; rows: number; items: number };

export const BEER_TARGET_LABELS: Record<BeerTarget, string> = {
  name: "Nombre",
  brewery: "Cervecería",
  country: "País (y región)",
  city: "Ciudad",
  collaboration: "Colaboración",
  fermentation: "Fermentación",
  bjcpStyle: "Estilo BJCP",
  family: "Familia",
  styleOrigin: "Origen del estilo",
  labelStyle: "Estilo de la etiqueta",
  abv: "ABV",
  ibu: "IBU",
  smr: "SMR",
  format: "Formato",
  volume: "Volumen (ml)",
  glassware: "Vajilla",
  price: "Precio",
  bestBefore: "Fecha preferente",
  drankAt: "Fecha bebida",
  ratingRt: "Nota RT",
  ratingUt: "Nota UT",
  ratingBa: "Nota BA",
  ratingAvg: "Nota media",
  ratingMine: "Nota propia",
  ratingStyle: "Nota de estilo",
};

export const ITEM_TARGET_LABELS: Record<ItemTarget, string> = {
  kind: "Tipo de pieza",
  colnectCode: "Código Colnect",
  itemName: "Nombre de la pieza",
  year: "Año",
  quantity: "Cantidad",
  condition: "Condición",
  estimatedValue: "Valor estimado",
  paidPrice: "Precio pagado",
  acquiredOn: "Fecha de adquisición",
  itemRating: "Valoración (1–5)",
  sizeMm: "Tamaño (mm)",
  shape: "Forma",
  material: "Material",
  notes: "Notas",
};

export const IMPORT_KIND_LABELS: Record<ImportKind, string> = {
  colnect_csv: "CSV",
  colnect_xlsx: "Excel",
  collection_xlsx: "Excel de la colección (hoja DB)",
};

export function isItemTarget(target: ImportTarget): target is ItemTarget {
  return target in ITEM_TARGET_LABELS;
}

export function targetLabel(target: ImportTarget): string {
  return isItemTarget(target) ? ITEM_TARGET_LABELS[target] : BEER_TARGET_LABELS[target];
}

/** Client-side check of the rules `run_import` enforces; `null` when the mapping is valid. */
export function mappingProblem(mapping: (ImportTarget | null)[], defaultKind?: ItemKind): string | null {
  const used = mapping.filter((t): t is ImportTarget => t !== null);
  if (!used.includes("name") && !used.includes("itemName")) {
    return "Asigna la columna del nombre de la cerveza o de la pieza.";
  }
  if (new Set(used).size !== used.length) {
    return "Hay dos columnas asignadas al mismo campo.";
  }
  if (importsItems(mapping, defaultKind) && !used.includes("kind") && defaultKind === undefined) {
    return "Elige el tipo de pieza por defecto o asigna la columna del tipo.";
  }
  return null;
}

/** Rows become items when an item column is mapped or a default type is chosen. */
export function importsItems(mapping: (ImportTarget | null)[], defaultKind?: ItemKind): boolean {
  return defaultKind !== undefined || mapping.some((t) => t !== null && isItemTarget(t));
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toLocaleString("es-ES", { maximumFractionDigits: 1 })} KB`;
  return `${(bytes / 1024 / 1024).toLocaleString("es-ES", { maximumFractionDigits: 1 })} MB`;
}
