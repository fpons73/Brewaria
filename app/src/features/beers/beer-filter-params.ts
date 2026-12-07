import type { BeerFilter, BeerFormat, ItemKind } from "@/lib/types";

const FORMATS = new Set<string>(["bottle", "can", "tap", "other"]);
const KINDS = new Set<string>(["label", "cap", "coaster", "glass", "other"]);

function positiveInt(value: string | null): number | undefined {
  const n = Number(value);
  return Number.isInteger(n) && n > 0 ? n : undefined;
}

/** Reads the beer filter from the URL so it survives navigation to a detail and back. */
export function filterFromParams(params: URLSearchParams): BeerFilter {
  const items = params.get("items");
  const format = params.get("format");
  const kind = params.get("kind");
  return {
    text: params.get("q") || undefined,
    countryId: positiveInt(params.get("country")),
    breweryId: positiveInt(params.get("brewery")),
    family: params.get("family") || undefined,
    format: format && FORMATS.has(format) ? (format as BeerFormat) : undefined,
    kind: kind && KINDS.has(kind) ? (kind as ItemKind) : undefined,
    hasItems: items === "with" ? true : items === "without" ? false : undefined,
  };
}

export function filterToParams(filter: BeerFilter): URLSearchParams {
  const params = new URLSearchParams();
  if (filter.text) params.set("q", filter.text);
  if (filter.countryId) params.set("country", String(filter.countryId));
  if (filter.breweryId) params.set("brewery", String(filter.breweryId));
  if (filter.family) params.set("family", filter.family);
  if (filter.format) params.set("format", filter.format);
  if (filter.kind) params.set("kind", filter.kind);
  if (filter.hasItems !== undefined) params.set("items", filter.hasItems ? "with" : "without");
  return params;
}

export function isFiltered(filter: BeerFilter): boolean {
  return filterToParams(filter).size > 0;
}
