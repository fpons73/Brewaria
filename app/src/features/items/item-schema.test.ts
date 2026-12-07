import { describe, expect, it } from "vitest";

import { emptyItemForm, itemFormSchema, itemFormValuesToInput } from "@/features/items/item-schema";

describe("itemFormSchema", () => {
  it("requires an integer quantity of at least 1 and a rating within 1–5", () => {
    expect(itemFormSchema.safeParse({ ...emptyItemForm(), quantity: "0" }).success).toBe(false);
    expect(itemFormSchema.safeParse({ ...emptyItemForm(), quantity: "1,5" }).success).toBe(false);
    expect(itemFormSchema.safeParse({ ...emptyItemForm(), rating: 6 }).success).toBe(false);
    expect(itemFormSchema.safeParse({ ...emptyItemForm("cap"), quantity: "3", rating: 5 }).success).toBe(true);
  });

  it("upper-cases the Colnect code and defaults the quantity to 1", () => {
    const input = itemFormValuesToInput({ ...emptyItemForm("cap"), colnectCode: " es-cap-12 ", quantity: "" });
    expect(input).toMatchObject({ kind: "cap", colnectCode: "ES-CAP-12", quantity: 1, condition: null });
  });
});
