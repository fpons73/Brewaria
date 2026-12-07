import { describe, expect, it } from "vitest";

import {
  beerFormSchema,
  EMPTY_BEER_FORM,
  formValuesToInput,
} from "@/features/beers/beer-schema";

const complete = {
  ...EMPTY_BEER_FORM,
  name: "Mahou Clásica",
  breweryName: "Mahou",
  countryName: "España",
  format: "bottle" as const,
};

function errorPaths(values: typeof EMPTY_BEER_FORM) {
  const result = beerFormSchema.safeParse(values);
  return result.success ? [] : result.error.issues.map((issue) => issue.path.join("."));
}

describe("beerFormSchema (T3.4)", () => {
  it("does not save without name, brewery, country and format", () => {
    expect(errorPaths(EMPTY_BEER_FORM).sort()).toEqual(
      ["breweryName", "countryName", "format", "name"].sort(),
    );
  });

  it.each(["name", "breweryName", "countryName", "format"] as const)(
    "rejects a beer missing only %s",
    (field) => {
      expect(errorPaths({ ...complete, [field]: field === "format" ? "" : "   " })).toEqual([field]);
    },
  );

  it("accepts a complete beer", () => {
    expect(errorPaths(complete)).toEqual([]);
  });

  it("validates ABV range and personal rating like the backend", () => {
    expect(errorPaths({ ...complete, abv: "101" })).toEqual(["abv"]);
    expect(errorPaths({ ...complete, abv: "abc" })).toEqual(["abv"]);
    expect(errorPaths({ ...complete, ratingMine: "0" })).toEqual(["ratingMine"]);
    expect(errorPaths({ ...complete, volumeMl: "33,5" })).toEqual(["volumeMl"]);
  });
});

describe("formValuesToInput", () => {
  it("parses decimal commas and turns blank fields into null", () => {
    const input = formValuesToInput({ ...complete, abv: "5,6", volumeMl: "330", city: "  " });
    expect(input).toMatchObject({
      name: "Mahou Clásica",
      breweryName: "Mahou",
      countryName: "España",
      format: "bottle",
      abv: 5.6,
      volumeMl: 330,
      city: null,
      notes: null,
      ratingMine: null,
    });
  });
});
