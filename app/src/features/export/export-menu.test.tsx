import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import { ExportMenu } from "@/features/export/export-menu";

const api = vi.hoisted(() => ({ exportCatalog: vi.fn() }));
vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));

describe("ExportMenu (T5.7)", () => {
  it("exports the current filter in the chosen format", async () => {
    api.exportCatalog.mockResolvedValue({ path: "C:\brewaria.xlsx", rows: 2, items: 1 });
    const user = userEvent.setup();
    render(
      <QueryClientProvider client={new QueryClient()}>
        <ExportMenu filter={{ format: "can" }} filtered />
      </QueryClientProvider>,
    );

    await user.click(screen.getByRole("button", { name: "Exportar" }));
    await user.click(await screen.findByRole("menuitem", { name: /excel con cervezas y piezas \(filtro actual\)/i }));

    expect(api.exportCatalog).toHaveBeenCalledWith("xlsx", { format: "can" });
  });
});
