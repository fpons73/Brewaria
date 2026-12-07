import { z } from "zod";

import { numberField, numberText, parseNumber, textOrNull } from "@/lib/form-values";
import type { Beer, BeerFormat, BeerInput } from "@/lib/types";

const FORMATS = ["bottle", "can", "tap", "other"] as const satisfies readonly BeerFormat[];

const rating = numberField("Debe ser un número mayor o igual que 0");

/** Beer form (T3.4): name, brewery, country and format are required. */
export const beerFormSchema = z.object({
  name: z.string().trim().min(1, "El nombre es obligatorio").max(200, "Máximo 200 caracteres"),
  breweryName: z.string().trim().min(1, "La cervecería es obligatoria"),
  countryName: z.string().trim().min(1, "El país es obligatorio"),
  format: z.union([z.enum(FORMATS), z.literal("")]).refine((v): boolean => v !== "", "El formato es obligatorio"),
  region: z.string(),
  city: z.string(),
  collaboration: z.string(),
  fermentation: z.string(),
  bjcpStyle: z.string(),
  family: z.string(),
  styleOrigin: z.string(),
  labelStyle: z.string(),
  abv: numberField("El ABV debe estar entre 0 y 100", 0, 100),
  ibu: numberField("Debe ser un número mayor o igual que 0"),
  smr: numberField("Debe ser un número mayor o igual que 0"),
  volumeMl: numberField("Debe ser un número entero de ml", 1, 100_000, true),
  glassware: z.string(),
  price: numberField("Debe ser un importe mayor o igual que 0"),
  bestBefore: z.string(),
  drankAt: z.string(),
  ratingRt: rating,
  ratingUt: rating,
  ratingBa: rating,
  ratingAvg: rating,
  ratingMine: numberField("La nota personal debe estar entre 1 y 5", 1, 5),
  ratingStyle: rating,
  notes: z.string(),
});

export type BeerFormValues = z.infer<typeof beerFormSchema>;

export const EMPTY_BEER_FORM: BeerFormValues = {
  name: "",
  breweryName: "",
  countryName: "",
  format: "",
  region: "",
  city: "",
  collaboration: "",
  fermentation: "",
  bjcpStyle: "",
  family: "",
  styleOrigin: "",
  labelStyle: "",
  abv: "",
  ibu: "",
  smr: "",
  volumeMl: "",
  glassware: "",
  price: "",
  bestBefore: "",
  drankAt: "",
  ratingRt: "",
  ratingUt: "",
  ratingBa: "",
  ratingAvg: "",
  ratingMine: "",
  ratingStyle: "",
  notes: "",
};

export function beerToFormValues(beer: Beer): BeerFormValues {
  return {
    name: beer.name,
    breweryName: beer.brewery ?? "",
    countryName: beer.country ?? "",
    format: beer.format ?? "",
    region: beer.region ?? "",
    city: beer.city ?? "",
    collaboration: beer.collaboration ?? "",
    fermentation: beer.fermentation ?? "",
    bjcpStyle: beer.bjcpStyle ?? "",
    family: beer.family ?? "",
    styleOrigin: beer.styleOrigin ?? "",
    labelStyle: beer.labelStyle ?? "",
    abv: numberText(beer.abv),
    ibu: numberText(beer.ibu),
    smr: numberText(beer.smr),
    volumeMl: numberText(beer.volumeMl),
    glassware: beer.glassware ?? "",
    price: numberText(beer.price),
    bestBefore: beer.bestBefore ?? "",
    drankAt: beer.drankAt ?? "",
    ratingRt: numberText(beer.ratingRt),
    ratingUt: numberText(beer.ratingUt),
    ratingBa: numberText(beer.ratingBa),
    ratingAvg: numberText(beer.ratingAvg),
    ratingMine: numberText(beer.ratingMine),
    ratingStyle: numberText(beer.ratingStyle),
    notes: beer.notes ?? "",
  };
}

/** Converts validated form values to the `BeerInput` of `create_beer` / `update_beer`. */
export function formValuesToInput(values: BeerFormValues): BeerInput {
  return {
    name: values.name.trim(),
    breweryName: textOrNull(values.breweryName),
    countryName: textOrNull(values.countryName),
    format: values.format === "" ? null : values.format,
    region: textOrNull(values.region),
    city: textOrNull(values.city),
    collaboration: textOrNull(values.collaboration),
    fermentation: textOrNull(values.fermentation),
    bjcpStyle: textOrNull(values.bjcpStyle),
    family: textOrNull(values.family),
    styleOrigin: textOrNull(values.styleOrigin),
    labelStyle: textOrNull(values.labelStyle),
    abv: parseNumber(values.abv),
    ibu: parseNumber(values.ibu),
    smr: parseNumber(values.smr),
    volumeMl: parseNumber(values.volumeMl),
    glassware: textOrNull(values.glassware),
    price: parseNumber(values.price),
    bestBefore: textOrNull(values.bestBefore),
    drankAt: textOrNull(values.drankAt),
    ratingRt: parseNumber(values.ratingRt),
    ratingUt: parseNumber(values.ratingUt),
    ratingBa: parseNumber(values.ratingBa),
    ratingAvg: parseNumber(values.ratingAvg),
    ratingMine: parseNumber(values.ratingMine),
    ratingStyle: parseNumber(values.ratingStyle),
    notes: textOrNull(values.notes),
  };
}
