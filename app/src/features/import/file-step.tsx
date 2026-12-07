import { useState } from "react";
import { FileSpreadsheet, FolderOpen, Loader2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { useFileDrop } from "@/features/import/tauri-events";
import { IMPORT_KIND_LABELS, formatBytes, type ImportPreview } from "@/lib/import";
import { cn } from "@/lib/utils";

const ACCEPTED = /\.(csv|tsv|txt|xlsx|xlsm|xls|ods)$/i;

/** Step 1: pick or drop a CSV/XLSX file and show what was detected (05-UI-UX §2.6). */
export function FileStep({
  preview,
  loading,
  onFile,
  onPick,
  onNext,
}: {
  preview: ImportPreview | null;
  loading: boolean;
  onFile: (path: string) => void;
  onPick: () => void;
  onNext: () => void;
}) {
  const [over, setOver] = useState(false);
  const [rejected, setRejected] = useState<string | null>(null);
  useFileDrop(
    (paths) => {
      const path = paths.find((p) => ACCEPTED.test(p));
      setRejected(path ? null : "Suelta un archivo .csv o .xlsx");
      if (path) onFile(path);
    },
    setOver,
    !loading,
  );

  return (
    <div className="flex flex-col gap-4">
      <div
        className={cn(
          "flex flex-col items-center justify-center gap-3 rounded-lg border-2 border-dashed px-6 py-12 text-center transition-colors",
          over ? "border-primary bg-primary/5" : "border-border",
        )}
      >
        {loading ? (
          <Loader2 className="size-8 animate-spin text-muted-foreground" aria-hidden />
        ) : (
          <FileSpreadsheet className="size-8 text-muted-foreground" aria-hidden />
        )}
        <p className="text-sm text-muted-foreground">
          Arrastra aquí un archivo <strong>.csv</strong> o <strong>.xlsx</strong> exportado de Colnect o tu Excel de la colección
        </p>
        <Button variant="outline" disabled={loading} onClick={onPick}>
          <FolderOpen aria-hidden />
          Seleccionar archivo
        </Button>
        {rejected && <p className="text-sm text-destructive">{rejected}</p>}
      </div>

      {preview && (
        <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1 rounded-lg border p-4 text-sm">
          <dt className="text-muted-foreground">Archivo</dt>
          <dd className="truncate font-medium">{preview.fileName}</dd>
          <dt className="text-muted-foreground">Tamaño</dt>
          <dd>{formatBytes(preview.fileSize)}</dd>
          <dt className="text-muted-foreground">Tipo</dt>
          <dd>{IMPORT_KIND_LABELS[preview.detectedKind]}</dd>
          {preview.encoding && (
            <>
              <dt className="text-muted-foreground">Codificación</dt>
              <dd>{preview.encoding}</dd>
            </>
          )}
          <dt className="text-muted-foreground">Contenido</dt>
          <dd>
            {preview.columns.length} columnas · {preview.rowsTotal.toLocaleString("es-ES")} filas
          </dd>
        </dl>
      )}

      <div className="flex justify-end">
        <Button disabled={!preview || loading} onClick={onNext}>
          Siguiente
        </Button>
      </div>
    </div>
  );
}
