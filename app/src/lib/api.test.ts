import { describe, expect, it } from "vitest";

import { CommandError, toCommandError } from "@/lib/api";

describe("toCommandError", () => {
  it("keeps the code and message of a serialized AppError", () => {
    const error = toCommandError({ code: "VALIDATION", message: "El nombre es obligatorio" });
    expect(error).toBeInstanceOf(CommandError);
    expect(error.code).toBe("VALIDATION");
    expect(error.message).toBe("El nombre es obligatorio");
  });

  it("wraps unknown errors", () => {
    expect(toCommandError("boom")).toMatchObject({ code: "UNKNOWN", message: "boom" });
  });
});
