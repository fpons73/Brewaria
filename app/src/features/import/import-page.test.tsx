import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { TooltipProvider } from "@/components/ui/tooltip";
import { ImportPage } from "@/features/import/import-page";
import { CommandError } from "@/lib/api";
import type { ImportPreview, ImportReport } from "@/lib/import";

const preview: ImportPreview = {
  fileName: "colnect.csv",
  fileSize: 2048,
  detectedKind: "colnect_csv",
  encoding: "Windows-1252",
  sheet: null,
  columns: ["Colnect", "Name", "Series", "Qty"],
  sampleRows: [
    ["ES-CAP-0001", "Mahou Clásica", "Serie 1", "2"],
    ["ES-CAP-0002", "Alhambra", "", "1"],
  ],
  rowsTotal: 2,
  suggestedMapping: ["colnectCode", "name", null, "quantity"],
};

/** Same file with a type column, so rows can become items. */
const withKind: ImportPreview = {
  ...preview,
  columns: [...preview.columns, "Type"],
  sampleRows: preview.sampleRows.map((row) => [...row, "Caps"]),
  suggestedMapping: [...preview.suggestedMapping, "kind"],
};

const report: ImportReport = {
  importId: 7,
  detectedKind: "colnect_csv",
  rowsTotal: 4,
  rowsCreated: 2,
  rowsUpdated: 0,
  rowsSkipped: 1,
  rowsFailed: 1,
  beersTrashed: 0,
  errors: [
    { row: 2, severity: "warning", message: "Código Colnect ES-CAP-0001 repetido: se usa la fila 4" },
    { row: 3, severity: "error", message: "Fila sin nombre" },
  ],
  ignoredColumns: ["Series"],
};

const api = vi.hoisted(() => ({
  pickImportFile: vi.fn(),
  previewImport: vi.fn(),
  runImport: vi.fn(),
  cancelImport: vi.fn(),
  exportImportErrors: vi.fn(),
}));

vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));

function renderPage() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <TooltipProvider>
        <MemoryRouter>
          <ImportPage />
        </MemoryRouter>
      </TooltipProvider>
    </QueryClientProvider>,
  );
}

async function goToMapping() {
  const user = userEvent.setup();
  renderPage();
  await user.click(screen.getByRole("button", { name: /seleccionar archivo/i }));
  expect(await screen.findByText("colnect.csv")).toBeInTheDocument();
  expect(screen.getByText("Windows-1252")).toBeInTheDocument();
  expect(screen.getByText("2 KB")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Siguiente" }));
  return user;
}

describe("ImportPage (T5.6)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    api.pickImportFile.mockResolvedValue("C:\datos\colnect.csv");
    api.previewImport.mockResolvedValue(withKind);
  });

  it("shows the suggested mapping, the 5-row preview and ignored columns", async () => {
    await goToMapping();

    expect(api.previewImport).toHaveBeenCalledWith("C:\datos\colnect.csv");
    const series = screen.getByRole("row", { name: /series/i });
    expect(within(series).getByText("Ignorada")).toBeInTheDocument();
    expect(within(series).getByText("Serie 1 · —")).toBeInTheDocument();
    expect(screen.getByRole("combobox", { name: "Campo destino de Colnect" })).toHaveTextContent(
      "Código Colnect",
    );
    expect(screen.getByText(/cada fila será una pieza/i)).toBeInTheDocument();
  });

  it("runs the import with the mapping and shows counters and errors", async () => {
    api.runImport.mockResolvedValue(report);
    const user = await goToMapping();

    await user.click(screen.getByRole("button", { name: /importar 2 filas/i }));

    expect(api.runImport).toHaveBeenCalledWith("C:\datos\colnect.csv", {
      mapping: ["colnectCode", "name", null, "quantity", "kind"],
      mode: "merge",
    });
    expect(await screen.findByText("Filas leídas")).toBeInTheDocument();
    expect(screen.getByText("Columnas ignoradas: Series")).toBeInTheDocument();
    expect(screen.getByRole("cell", { name: "Fila sin nombre" })).toBeInTheDocument();
    expect(screen.queryByText(/repetido/)).not.toBeInTheDocument();
    await user.click(screen.getByRole("checkbox", { name: "Solo errores" }));
    expect(screen.getByText(/repetido/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Ver piezas importadas" })).toBeInTheDocument();

    api.exportImportErrors.mockResolvedValue("C:\errores.csv");
    await user.click(screen.getByRole("button", { name: /exportar csv/i }));
    expect(api.exportImportErrors).toHaveBeenCalledWith(7);
  });

  it("asks before replacing the catalog", async () => {
    api.runImport.mockResolvedValue(report);
    const user = await goToMapping();

    await user.click(screen.getByRole("radio", { name: /reemplazar/i }));
    await user.click(screen.getByRole("button", { name: /importar 2 filas/i }));

    expect(api.runImport).not.toHaveBeenCalled();
    await user.click(await screen.findByRole("button", { name: "Reemplazar e importar" }));
    expect(api.runImport).toHaveBeenCalledWith(
      "C:\datos\colnect.csv",
      expect.objectContaining({ mode: "replace" }),
    );
  });

  it("stays on the mapping step when the import is cancelled", async () => {
    api.runImport.mockRejectedValue(new CommandError("CANCELLED", "Operación cancelada"));
    const user = await goToMapping();

    await user.click(screen.getByRole("button", { name: /importar 2 filas/i }));

    expect(await screen.findByRole("button", { name: /importar 2 filas/i })).toBeEnabled();
    expect(screen.queryByText("Filas leídas")).not.toBeInTheDocument();
  });

  it("blocks a mapping without a name column", async () => {
    api.previewImport.mockResolvedValue({ ...preview, suggestedMapping: ["colnectCode", null, null, null] });
    await goToMapping();

    expect(screen.getByText(/asigna la columna del nombre/i)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /importar 2 filas/i })).toBeDisabled();
  });

  it("asks for an item type when items have no type column", async () => {
    api.previewImport.mockResolvedValue(preview);
    await goToMapping();

    expect(screen.getByText(/elige el tipo de pieza por defecto/i)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /importar 2 filas/i })).toBeDisabled();
  });
});
