import { describe, expect, it } from "vitest";

import { filterFromParams, filterToParams, isFiltered } from "@/features/beers/beer-filter-params";

describe("beer filter URL params", () => {
  it("round-trips country, text and the other filters", () => {
    const filter = {
      text: "mahou",
      countryId: 3,
      breweryId: 7,
      family: "Lager",
      format: "can" as const,
      kind: "cap" as const,
      hasItems: false,
    };
    expect(filterFromParams(filterToParams(filter))).toEqual(filter);
  });

  it("ignores invalid values", () => {
    const filter = filterFromParams(new URLSearchParams("country=-1&format=barrel&kind=x&items=maybe"));
    expect(isFiltered(filter)).toBe(false);
  });
});
