import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { AppLayout } from "@/components/layout/app-layout";
import { resetAutoBackupForTests } from "@/components/layout/status-bar";
import { CommandError } from "@/lib/api";

const api = vi.hoisted(() => ({
  getAppInfo: vi.fn(),
  getSettings: vi.fn(),
  runBackup: vi.fn(),
  listBeers: vi.fn(),
  listItems: vi.fn(),
}));
vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));

const info = {
  version: "0.1.0",
  schemaVersion: 4,
  readOnly: false,
  restoredFrom: null,
  startupWarning: null,
  paths: { root: "r", database: "d", photos: "p", backups: "b" },
};

function renderLayout() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter>
        <AppLayout />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("AppLayout (T6.2, T6.6)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resetAutoBackupForTests();
    api.getSettings.mockResolvedValue({ backupRetention: 10, backupLastRun: null, uiTheme: "system" });
  });

  it("runs the automatic backup once at start", async () => {
    api.getAppInfo.mockResolvedValue(info);
    api.runBackup.mockResolvedValue(null);
    renderLayout();

    await vi.waitFor(() => expect(api.runBackup).toHaveBeenCalledWith(false));
    expect(api.runBackup).toHaveBeenCalledTimes(1);
  });

  it("shows a failed backup in the status bar without blocking", async () => {
    api.getAppInfo.mockResolvedValue(info);
    api.runBackup.mockRejectedValue(new CommandError("IO", "Disco lleno"));
    renderLayout();

    expect(await screen.findByText("No se pudo hacer el backup: Disco lleno")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Principal" })).toBeInTheDocument();
  });

  it("shows the read-only banner and skips the automatic backup", async () => {
    api.getAppInfo.mockResolvedValue({ ...info, readOnly: true });
    renderLayout();

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Otra instancia tiene la base abierta: modo solo lectura",
    );
    expect(api.runBackup).not.toHaveBeenCalled();
  });

  it("opens the global search with Ctrl+K and the skip link focuses the content", async () => {
    api.getAppInfo.mockResolvedValue(info);
    api.runBackup.mockResolvedValue(null);
    const user = userEvent.setup();
    renderLayout();

    await user.keyboard("{Control>}k{/Control}");
    expect(await screen.findByRole("combobox", { name: "Buscar cervezas y piezas" })).toHaveFocus();
    await user.keyboard("{Escape}");

    await user.click(screen.getByRole("link", { name: "Saltar al contenido" }));
    expect(screen.getByRole("main")).toHaveFocus();
  });

  it("makes a manual backup with Ctrl+B", async () => {
    api.getAppInfo.mockResolvedValue(info);
    api.runBackup.mockResolvedValue(null);
    const user = userEvent.setup();
    renderLayout();
    await vi.waitFor(() => expect(api.runBackup).toHaveBeenCalledWith(false));

    await user.keyboard("{Control>}b{/Control}");

    await vi.waitFor(() => expect(api.runBackup).toHaveBeenCalledWith(true));
  });
});
