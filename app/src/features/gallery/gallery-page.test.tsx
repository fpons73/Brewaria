import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";

import { GalleryPage } from "@/features/gallery/gallery-page";
import type { GalleryPhoto } from "@/lib/photos";

const photo = (id: number, beerName: string, kind: GalleryPhoto["kind"]): GalleryPhoto => ({
  id,
  relPath: `photos/${id}.jpg`,
  thumbPath: `photos/${id}.thumb.jpg`,
  itemId: id * 10,
  kind,
  itemName: null,
  colnectCode: null,
  beerId: id,
  beerName,
  country: "España",
  countryIso2: "es",
});

const api = vi.hoisted(() => ({ listGallery: vi.fn(), listCountries: vi.fn() }));
vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));
vi.mock("@/lib/photos", async (original) => ({
  ...(await original<typeof import("@/lib/photos")>()),
  getDataRoot: () => Promise.resolve("C:\datos"),
  assetUrl: (_root: string, rel: string) => `asset://${rel}`,
}));

describe("GalleryPage (05-UI-UX §2.5)", () => {
  it("shows thumbnails and a viewer that moves with the arrow keys", async () => {
    api.listCountries.mockResolvedValue([]);
    api.listGallery.mockResolvedValue({
      items: [photo(1, "Mahou", "cap"), photo(2, "Duvel", "label")],
      total: 2,
      page: 1,
      pageSize: 120,
    });
    const user = userEvent.setup();
    render(
      <QueryClientProvider client={new QueryClient()}>
        <MemoryRouter>
          <GalleryPage />
        </MemoryRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("2 fotos")).toBeInTheDocument();
    expect(api.listGallery).toHaveBeenCalledWith({}, 1, 120);
    await user.click(screen.getByRole("button", { name: "Abrir foto: Chapa · Mahou" }));

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByRole("img")).toHaveAttribute("src", "asset://photos/1.jpg");
    expect(within(dialog).getByRole("link", { name: "Ver pieza" })).toHaveAttribute("href", "/items/10");
    await user.keyboard("{ArrowRight}");
    expect(within(dialog).getByRole("heading")).toHaveTextContent("Etiqueta · Duvel");
    await user.keyboard("{ArrowRight}");
    expect(within(dialog).getByRole("heading")).toHaveTextContent("Chapa · Mahou");
  });
});
