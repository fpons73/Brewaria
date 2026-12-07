import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SettingsPage } from "@/features/settings/settings-page";
import type { AppInfo, BackupSummary } from "@/lib/settings";

const info: AppInfo = {
  version: "0.1.0",
  schemaVersion: 4,
  readOnly: false,
  restoredFrom: null,
  startupWarning: null,
  paths: {
    root: "C:\\Datos\\com.fpons.brewaria",
    database: "C:\\Datos\\com.fpons.brewaria\\brewaria.db",
    photos: "C:\\Datos\\com.fpons.brewaria\\photos",
    backups: "C:\\Datos\\com.fpons.brewaria\\backups",
  },
};

const backup: BackupSummary = {
  fileName: "brewaria-20261207T153012.zip",
  path: "C:\\Datos\\com.fpons.brewaria\\backups\\brewaria-20261207T153012.zip",
  bytes: 3 * 1024 * 1024,
  createdAt: "2026-12-07T15:30:12",
};

const api = vi.hoisted(() => ({
  getAppInfo: vi.fn(),
  getSettings: vi.fn(),
  setSetting: vi.fn(),
  openDataFolder: vi.fn(),
  listBackups: vi.fn(),
  runBackup: vi.fn(),
  pickBackupFile: vi.fn(),
  restoreBackup: vi.fn(),
  exportCatalog: vi.fn(),
}));
vi.mock("@/lib/api", async (original) => ({
  ...(await original<typeof import("@/lib/api")>()),
  api,
}));

function renderPage(tab = "datos") {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <MemoryRouter initialEntries={[`/settings?tab=${tab}`]}>
        <SettingsPage />
      </MemoryRouter>
    </QueryClientProvider>,
  );
  return userEvent.setup();
}

describe("SettingsPage (T6.4)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    api.getAppInfo.mockResolvedValue(info);
    api.getSettings.mockResolvedValue({ backupRetention: 10, backupLastRun: null, uiTheme: "system" });
    api.listBackups.mockResolvedValue([backup]);
    api.openDataFolder.mockResolvedValue(undefined);
  });

  it("shows the data paths and opens the data folder", async () => {
    const user = renderPage();

    expect(await screen.findByText(info.paths.database)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Abrir carpeta de datos" }));

    expect(api.openDataFolder).toHaveBeenCalledWith("data");
  });

  it("lists backups and restores one after confirming date and size", async () => {
    api.restoreBackup.mockResolvedValue(undefined);
    const user = renderPage("backups");

    const row = await screen.findByRole("row", { name: /brewaria-20261207T153012\.zip/ });
    expect(within(row).getByText("3 MB")).toBeInTheDocument();
    await user.click(within(row).getByRole("button", { name: /restaurar/i }));

    const dialog = await screen.findByRole("alertdialog");
    expect(dialog).toHaveTextContent("3 MB");
    expect(dialog).toHaveTextContent("2026");
    expect(api.restoreBackup).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Restaurar y reiniciar" }));
    expect(api.restoreBackup).toHaveBeenCalledWith(backup.path);
  });

  it("creates a manual backup and saves the retention", async () => {
    api.runBackup.mockResolvedValue(backup);
    api.setSetting.mockResolvedValue({ backupRetention: 5, backupLastRun: null, uiTheme: "system" });
    const user = renderPage("backups");

    await user.click(await screen.findByRole("button", { name: /crear backup ahora/i }));
    expect(api.runBackup).toHaveBeenCalledWith(true);

    const retention = screen.getByRole("spinbutton", { name: "Backups que se conservan" });
    await user.clear(retention);
    await user.type(retention, "5");
    await user.click(screen.getByRole("button", { name: "Guardar" }));
    expect(api.setSetting).toHaveBeenCalledWith("backup.retention", "5");
  });

  it("disables backup and restore in a read-only instance", async () => {
    api.getAppInfo.mockResolvedValue({ ...info, readOnly: true });
    renderPage("backups");

    expect(await screen.findByRole("button", { name: /crear backup ahora/i })).toBeDisabled();
    expect(await screen.findByRole("button", { name: /restaurar backup del/i })).toBeDisabled();
  });
});
