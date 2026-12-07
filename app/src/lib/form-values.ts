import { z } from "zod";

/** Parses a user-typed number ("5,6" or "5.6"); empty text is `null`. */
export function parseNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === "") return null;
  const value = Number(trimmed.replace(",", "."));
  return Number.isFinite(value) ? value : Number.NaN;
}

/** Optional numeric text field within `[min, max]`. */
export function numberField(message: string, min = 0, max = Number.MAX_SAFE_INTEGER, integer = false) {
  return z.string().refine((text) => {
    const value = parseNumber(text);
    if (value === null) return true;
    if (Number.isNaN(value) || value < min || value > max) return false;
    return !integer || Number.isInteger(value);
  }, message);
}

export function textOrNull(text: string | undefined): string | null {
  const trimmed = text?.trim() ?? "";
  return trimmed === "" ? null : trimmed;
}

export function numberText(value: number | null | undefined): string {
  return value === null || value === undefined ? "" : String(value).replace(".", ",");
}
