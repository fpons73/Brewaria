import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { CountryBadge } from "@/components/common/country-badge";
import { flagFileName } from "@/lib/flags";

describe("CountryBadge (T3.8)", () => {
  it("shows es.png for España", () => {
    render(<CountryBadge name="España" code="es" />);
    const flag = screen.getByRole("img", { name: "Bandera de España" });
    expect(flag.getAttribute("src")).toMatch(/\/es\.png$/);
    expect(screen.getByText("España")).toBeInTheDocument();
  });

  it("uses the UK nation flags and falls back to no image", () => {
    expect(flagFileName("gb-eng")).toBe("gb-eng.png");
    expect(flagFileName("gb-wls")).toBe("gb-wls.png");
    expect(flagFileName("GB-ENG")).toBe("gb-eng.png");

    render(<CountryBadge name="Nómada" code={null} />);
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    expect(screen.getByText("Nómada")).toBeInTheDocument();
  });
});
