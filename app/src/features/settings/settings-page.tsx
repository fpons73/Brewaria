import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useSearchParams } from "react-router";
import { Archive, FolderOpen, HardDriveDownload, Loader2, RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { ExportMenu } from "@/features/export/export-menu";
import { useAppInfo, useBackups, useRunBackup, useSettings } from "@/features/settings/queries";
import { api } from "@/lib/api";
import { formatBytes } from "@/lib/import";
import { formatDateTime } from "@/lib/labels";
import type { AppInfo, BackupSummary, DataFolder } from "@/lib/settings";
import { applyTheme, useTheme, type Theme } from "@/lib/theme";

const TABS = ["datos", "backups", "exportar", "apariencia", "acerca"] as const;
type Tab = (typeof TABS)[number];

function backupDate(backup: BackupSummary) {
  return backup.createdAt ? formatDateTime(backup.createdAt) : "Fecha desconocida";
}

function DataTab({ info }: { info: AppInfo }) {
  const open = useMutation({ mutationFn: (which: DataFolder) => api.openDataFolder(which) });
  const rows: { label: string; path: string; folder?: DataFolder }[] = [
    { label: "Carpeta de datos", path: info.paths.root, folder: "data" },
    { label: "Base de datos", path: info.paths.database },
    { label: "Fotos", path: info.paths.photos, folder: "photos" },
    { label: "Backups", path: info.paths.backups, folder: "backups" },
  ];
  return (
    <dl className="flex flex-col divide-y rounded-lg border">
      {rows.map((row) => (
        <div key={row.label} className="flex items-center gap-4 px-4 py-3">
          <dt className="w-40 shrink-0 text-sm text-muted-foreground">{row.label}</dt>
          <dd className="min-w-0 flex-1 truncate font-mono text-sm" title={row.path}>
            {row.path}
          </dd>
          {row.folder && (
            <Button
              variant="outline"
              size="sm"
              aria-label={`Abrir ${row.label.toLowerCase()}`}
              onClick={() => open.mutate(row.folder!)}
            >
              <FolderOpen aria-hidden />
              Abrir
            </Button>
          )}
        </div>
      ))}
    </dl>
  );
}

function RetentionForm({ value, disabled }: { value: number; disabled: boolean }) {
  const client = useQueryClient();
  const [draft, setDraft] = useState(String(value));
  const save = useMutation({
    mutationFn: () => api.setSetting("backup.retention", draft),
    onSuccess: (settings) => {
      client.setQueryData(["settings"], settings);
      toast.success(`Se conservarán los últimos ${settings.backupRetention} backups`);
    },
  });
  return (
    <form
      className="flex items-end gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        save.mutate();
      }}
    >
      <label className="flex flex-col gap-1 text-sm">
        <span className="text-muted-foreground">Backups que se conservan</span>
        <Input
          type="number"
          min={1}
          max={100}
          className="w-24"
          value={draft}
          disabled={disabled}
          onChange={(event) => setDraft(event.target.value)}
        />
      </label>
      <Button type="submit" variant="outline" disabled={disabled || save.isPending || draft === String(value)}>
        Guardar
      </Button>
    </form>
  );
}

function BackupsTab({ readOnly }: { readOnly: boolean }) {
  const backups = useBackups();
  const settings = useSettings();
  const backupNow = useRunBackup(true);
  const [toRestore, setToRestore] = useState<BackupSummary | null>(null);
  const pick = useMutation({
    mutationFn: () => api.pickBackupFile(),
    onSuccess: (backup) => backup && setToRestore(backup),
  });
  const restore = useMutation({ mutationFn: (path: string) => api.restoreBackup(path) });

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-end justify-between gap-4">
        {settings.data && <RetentionForm value={settings.data.backupRetention} disabled={readOnly} />}
        <div className="flex gap-2">
          <Button variant="outline" disabled={readOnly || pick.isPending} onClick={() => pick.mutate()}>
            <Archive aria-hidden />
            Restaurar desde archivo…
          </Button>
          <Button disabled={readOnly || backupNow.isPending} onClick={() => backupNow.mutate()}>
            {backupNow.isPending ? <Loader2 className="animate-spin" aria-hidden /> : <HardDriveDownload aria-hidden />}
            Crear backup ahora
          </Button>
        </div>
      </div>
      <p className="text-sm text-muted-foreground">
        Se hace un backup automático al abrir la app si el último tiene más de 24 horas. Cada ZIP lleva la base de datos y las fotos.
      </p>

      {backups.isError ? (
        <ErrorState error={backups.error} onRetry={() => void backups.refetch()} />
      ) : backups.isPending ? (
        <Skeleton className="h-24 w-full" />
      ) : backups.data.length === 0 ? (
        <EmptyState icon={<Archive />} title="Todavía no hay backups" />
      ) : (
        <div className="rounded-lg border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Fecha</TableHead>
                <TableHead>Archivo</TableHead>
                <TableHead className="text-right">Tamaño</TableHead>
                <TableHead className="w-32" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {backups.data.map((backup) => (
                <TableRow key={backup.path}>
                  <TableCell>{backupDate(backup)}</TableCell>
                  <TableCell className="font-mono text-xs">{backup.fileName}</TableCell>
                  <TableCell className="text-right tabular-nums">{formatBytes(backup.bytes)}</TableCell>
                  <TableCell className="text-right">
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={readOnly || restore.isPending}
                      aria-label={`Restaurar backup del ${backupDate(backup)}`}
                      onClick={() => setToRestore(backup)}
                    >
                      <RotateCcw aria-hidden />
                      Restaurar
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
      )}

      <ConfirmDialog
        open={toRestore !== null}
        onOpenChange={(open) => !open && setToRestore(null)}
        title="¿Restaurar este backup?"
        description={
          toRestore
            ? `Backup del ${backupDate(toRestore)} (${formatBytes(toRestore.bytes)}). La app se reiniciará y el catálogo y las fotos actuales se sustituirán; se guardarán en una carpeta restore-… dentro de la carpeta de datos.`
            : ""
        }
        confirmLabel="Restaurar y reiniciar"
        onConfirm={() => {
          if (toRestore) restore.mutate(toRestore.path);
          setToRestore(null);
        }}
      />
    </div>
  );
}

const THEMES: [Theme, string][] = [
  ["light", "Claro"],
  ["dark", "Oscuro"],
  ["system", "Según el sistema"],
];

function AppearanceTab({ readOnly }: { readOnly: boolean }) {
  const theme = useTheme();
  const choose = (next: Theme) => {
    applyTheme(next);
    // Kept in the catalog too (`ui.theme`); a read-only instance only changes this window.
    if (!readOnly) void api.setSetting("ui.theme", next).catch(() => undefined);
  };
  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="mb-2 text-sm font-medium">Tema</legend>
      {THEMES.map(([value, label]) => (
        <label key={value} className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="radio"
            name="theme"
            className="accent-primary"
            checked={theme === value}
            onChange={() => choose(value)}
          />
          {label}
        </label>
      ))}
    </fieldset>
  );
}

function AboutTab({ info }: { info: AppInfo }) {
  return (
    <dl className="grid max-w-md grid-cols-[max-content_1fr] gap-x-6 gap-y-2 text-sm">
      <dt className="text-muted-foreground">Versión</dt>
      <dd>{info.version}</dd>
      <dt className="text-muted-foreground">Esquema de datos</dt>
      <dd>v{info.schemaVersion}</dd>
      <dt className="text-muted-foreground">Modo</dt>
      <dd>{info.readOnly ? "Solo lectura (otra instancia abierta)" : "Lectura y escritura"}</dd>
    </dl>
  );
}

/** Ajustes: Datos, Backups, Exportar, Apariencia, Acerca de (05-UI-UX §2.8). */
export function SettingsPage() {
  const info = useAppInfo();
  const [params, setParams] = useSearchParams();
  const requested = params.get("tab");
  const tab: Tab = TABS.includes(requested as Tab) ? (requested as Tab) : "datos";

  return (
    <div className="flex flex-col">
      <PageHeader title="Ajustes" />
      {info.isError ? (
        <ErrorState error={info.error} onRetry={() => void info.refetch()} />
      ) : info.isPending ? (
        <Skeleton className="h-40 w-full" />
      ) : (
        <Tabs value={tab} onValueChange={(next) => setParams({ tab: next }, { replace: true })}>
          <TabsList>
            <TabsTrigger value="datos">Datos</TabsTrigger>
            <TabsTrigger value="backups">Backups</TabsTrigger>
            <TabsTrigger value="exportar">Exportar</TabsTrigger>
            <TabsTrigger value="apariencia">Apariencia</TabsTrigger>
            <TabsTrigger value="acerca">Acerca de</TabsTrigger>
          </TabsList>
          <TabsContent value="datos" className="pt-4">
            <DataTab info={info.data} />
          </TabsContent>
          <TabsContent value="backups" className="pt-4">
            <BackupsTab readOnly={info.data.readOnly} />
          </TabsContent>
          <TabsContent value="exportar" className="flex flex-col items-start gap-3 pt-4">
            <p className="text-sm text-muted-foreground">
              Exporta todo el catálogo. Para exportar solo una parte, usa el botón Exportar de Cervezas con un filtro.
            </p>
            <ExportMenu filter={{}} filtered={false} />
          </TabsContent>
          <TabsContent value="apariencia" className="pt-4">
            <AppearanceTab readOnly={info.data.readOnly} />
          </TabsContent>
          <TabsContent value="acerca" className="pt-4">
            <AboutTab info={info.data} />
          </TabsContent>
        </Tabs>
      )}
    </div>
  );
}
