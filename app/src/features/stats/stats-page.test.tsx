import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";

import { TooltipProvider } from "@/components/ui/tooltip";
import { StatsPage } from "@/features/stats/stats-page";
import type { Stats } from "@/lib/types";

const stats: Stats = {
  totals: { beers: 1183, items: 3, units: 5, photos: 1, breweries: 465, countries: 48, beersWithoutItems: 1181 },
  byKind: [
    { kind: "label", count: 1, units: 1 },
    { kind: "cap", count: 2, units: 4 },
    { kind: "coaster", count: 0, units: 0 },
    { kind: "glass", count: 0, units: 0 },
    { kind: "other", count: 0, units: 0 },
  ],
  byCountry: [
    { countryId: 1, country: "España", iso2: "es", beers: 600, items: 2 },
    { countryId: 2, country: "Bélgica", iso2: "be", beers: 100, items: 1 },
    { countryId: null, country: null, iso2: null, beers: 8, items: 0 },
  ],
  byStyleFamily: [
    { family: "Pale Lager", count: 14 },
    { family: null, count: 1104 },
  ],
  ratings: [
    { source: "mine", average: 3.17, count: 59, outOfRange: 0 },
    { source: "rt", average: 3.4, count: 669, outOfRange: 1 },
    { source: "ut", average: 3.6, count: 736, outOfRange: 5 },
    { source: "ba", average: null, count: 0, outOfRange: 0 },
    { source: "avg", average: 3.5, count: 744, outOfRange: 4 },
    { source: "style", average: 3, count: 24, outOfRange: 0 },
  ],
  mineDistribution: [1, 1.5, 2, 2.5, 3, 3.5, 4, 4.5, 5].map((bucket) => ({ bucket, count: bucket === 3.5 ? 15 : 0 })),
  acquiredRange: null,
  drankRange: { from: "2024-03-30", to: "2024-11-10", count: 59 },
};

vi.mock("@/lib/api", () => ({ api: { getStats: () => Promise.resolve(stats) } }));

function renderPage() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <TooltipProvider>
        <MemoryRouter>
          <StatsPage />
        </MemoryRouter>
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

describe("StatsPage (T4.2, T4.3)", () => {
  it("shows the five KPIs and beers pending an item", async () => {
    renderPage();
    expect(await screen.findByText("1183")).toBeInTheDocument();
    expect(screen.getByText("465")).toBeInTheDocument();
    expect(screen.getByText("48")).toBeInTheDocument();
    expect(screen.getByText("1181 pendientes de pieza")).toBeInTheDocument();
    expect(screen.getByText("5 unidades en total")).toBeInTheDocument();
  });

  it("ranks countries with flags and reports beers without country or family", async () => {
    renderPage();
    const countries = await screen.findByRole("region", { name: /Países/ });
    expect(within(countries).getByRole("img", { name: "Bandera de España" })).toBeInTheDocument();
    expect(within(countries).getByText("8 cervezas sin país")).toBeInTheDocument();
    expect(screen.getByText("1104 cervezas sin familia")).toBeInTheDocument();
  });

  it("says how many out-of-range ratings were ignored and shows the date range", async () => {
    renderPage();
    expect(await screen.findByText("Escala 0–5. Se ignoran 10 notas fuera de escala.")).toBeInTheDocument();
    const dates = screen.getByRole("region", { name: "Fechas" });
    expect(within(dates).getByText(/30 mar 2024/)).toBeInTheDocument();
    expect(within(dates).getByText("Sin fechas")).toBeInTheDocument();
  });
});
