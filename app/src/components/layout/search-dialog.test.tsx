import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes, useLocation } from "react-router";
import { describe, expect, it, vi } from "vitest";

import { SearchDialog } from "@/components/layout/search-dialog";

const api = vi.hoisted(() => ({ listBeers: vi.fn(), listItems: vi.fn() }));
vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));

function Where() {
  return <p data-testid="where">{useLocation().pathname}</p>;
}

describe("SearchDialog (T6.5)", () => {
  it("finds a beer and an item and opens the chosen one with the keyboard", async () => {
    api.listBeers.mockResolvedValue({
      items: [{ id: 3, name: "Mahou Clásica", brewery: "Mahou", country: "España", countryIso2: "es" }],
      total: 1,
      page: 1,
      pageSize: 6,
    });
    api.listItems.mockResolvedValue({
      items: [
        {
          id: 9,
          kind: "cap",
          name: null,
          colnectCode: "ES-CAP-0001",
          beerName: "Mahou Clásica",
          country: "España",
          countryIso2: "es",
        },
      ],
      total: 1,
      page: 1,
      pageSize: 6,
    });
    const onOpenChange = vi.fn();
    const user = userEvent.setup();
    render(
      <QueryClientProvider client={new QueryClient()}>
        <MemoryRouter>
          <SearchDialog open onOpenChange={onOpenChange} />
          <Routes>
            <Route path="*" element={<Where />} />
          </Routes>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    await user.type(screen.getByRole("combobox", { name: "Buscar cervezas y piezas" }), "mahou");

    expect(await screen.findByRole("option", { name: /Mahou Clásica.*Cerveza/ })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(screen.getByRole("option", { name: /ES-CAP-0001/ })).toBeInTheDocument();
    expect(api.listBeers).toHaveBeenCalledWith({ text: "mahou" }, 1, 6);

    await user.keyboard("{ArrowDown}{Enter}");

    expect(screen.getByTestId("where")).toHaveTextContent("/items/9");
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });
});
