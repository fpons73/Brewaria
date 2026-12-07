import { invoke } from "@tauri-apps/api/core";

import type {
  ExportFormat,
  ExportResult,
  ImportOptions,
  ImportPreview,
  ImportReport,
} from "@/lib/import";
import type { AddPhotosResult, GalleryFilter, GalleryPhoto, Photo } from "@/lib/photos";
import type { AppInfo, BackupSummary, DataFolder, Settings } from "@/lib/settings";
import type {
  Beer,
  BeerDetail,
  BeerFilter,
  BeerInput,
  Brewery,
  Country,
  Item,
  ItemDetail,
  ItemFilter,
  ItemInput,
  Paged,
  PurgeResult,
  Stats,
  TrashEntry,
} from "@/lib/types";

/** Error returned by every command (`AppError` serialized as `{ code, message }`). */
export class CommandError extends Error {
  constructor(
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "CommandError";
  }
}

export function toCommandError(error: unknown): CommandError {
  if (error instanceof CommandError) return error;
  if (error && typeof error === "object" && "code" in error && "message" in error) {
    return new CommandError(String(error.code), String(error.message));
  }
  return new CommandError("UNKNOWN", error instanceof Error ? error.message : String(error));
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toCommandError(error);
  }
}

export const api = {
  listBeers: (filter: BeerFilter, page = 1, pageSize = 100) =>
    call<Paged<Beer>>("list_beers", { filter, page, pageSize }),
  getBeer: (id: number) => call<BeerDetail>("get_beer", { id }),
  createBeer: (input: BeerInput) => call<BeerDetail>("create_beer", { input }),
  updateBeer: (id: number, input: BeerInput) => call<BeerDetail>("update_beer", { id, input }),
  deleteBeer: (id: number) => call<void>("delete_beer", { id }),
  restoreBeer: (id: number) => call<void>("restore_beer", { id }),

  listItems: (filter: ItemFilter, page = 1, pageSize = 100) =>
    call<Paged<Item>>("list_items", { filter, page, pageSize }),
  getItem: (id: number) => call<ItemDetail>("get_item", { id }),
  createItem: (beerId: number, input: ItemInput, forceNew = false) =>
    call<{ item: ItemDetail; merged: boolean }>("create_item", { beerId, input, forceNew }),
  updateItem: (id: number, input: ItemInput) => call<ItemDetail>("update_item", { id, input }),
  deleteItem: (id: number) => call<void>("delete_item", { id }),
  restoreItem: (id: number) => call<void>("restore_item", { id }),

  pickAndAddPhotos: (itemId: number) => call<AddPhotosResult>("pick_and_add_photos", { itemId }),
  reorderPhotos: (itemId: number, orderedIds: number[]) =>
    call<Photo[]>("reorder_photos", { itemId, orderedIds }),
  deletePhoto: (id: number) => call<void>("delete_photo", { id }),
  listGallery: (filter: GalleryFilter, page = 1, pageSize = 120) =>
    call<Paged<GalleryPhoto>>("list_gallery", { filter, page, pageSize }),

  listCountries: () => call<Country[]>("list_countries"),
  listBreweries: (countryId?: number) => call<Brewery[]>("list_breweries", { countryId }),
  listFamilies: () => call<string[]>("list_families"),

  getStats: () => call<Stats>("get_stats"),

  listTrash: () => call<TrashEntry[]>("list_trash"),
  emptyTrash: () => call<PurgeResult>("empty_trash"),

  pickImportFile: () => call<string | null>("pick_import_file"),
  previewImport: (path: string) => call<ImportPreview>("preview_import", { path }),
  runImport: (path: string, options: ImportOptions) =>
    call<ImportReport>("run_import", { path, options }),
  cancelImport: () => call<void>("cancel_import"),
  exportImportErrors: (importId: number) =>
    call<string | null>("export_import_errors", { importId }),
  exportCatalog: (format: ExportFormat, filter?: BeerFilter) =>
    call<ExportResult | null>("export_catalog", { format, filter }),

  getAppInfo: () => call<AppInfo>("get_app_info"),
  getSettings: () => call<Settings>("get_settings"),
  setSetting: (key: "backup.retention" | "ui.theme", value: string) =>
    call<Settings>("set_setting", { key, value }),
  openDataFolder: (which: DataFolder) => call<void>("open_data_folder", { which }),
  listBackups: () => call<BackupSummary[]>("list_backups"),
  runBackup: (manual: boolean) => call<BackupSummary | null>("run_backup", { manual }),
  pickBackupFile: () => call<BackupSummary | null>("pick_backup_file"),
  restoreBackup: (path: string) => call<void>("restore_backup", { path }),
};
