/** Settings, backups and app information (04-API-Y-FLUJOS §3.6). */

export type BackupSummary = {
  fileName: string;
  path: string;
  bytes: number;
  /** Local time `YYYY-MM-DDTHH:MM:SS`; `null` for a ZIP with a foreign name. */
  createdAt: string | null;
};

export type Settings = {
  backupRetention: number;
  backupLastRun: string | null;
  uiTheme: "light" | "dark" | "system";
};

export type AppInfo = {
  version: string;
  schemaVersion: number;
  readOnly: boolean;
  restoredFrom: string | null;
  startupWarning: string | null;
  paths: { root: string; database: string; photos: string; backups: string };
};

export type DataFolder = "data" | "photos" | "backups";
