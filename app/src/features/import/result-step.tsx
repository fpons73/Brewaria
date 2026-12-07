import { useState } from "react";
import { useNavigate } from "react-router";
import { AlertTriangle, CircleX, Download } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { ImportReport } from "@/lib/import";

/** Issues rendered at once; the full list is in the CSV export. */
const MAX_SHOWN = 500;

function Counter({ label, value }: { label: string; value: number }) {
  return (
    <div className="rounded-lg border p-3">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="text-2xl font-semibold tabular-nums">{value.toLocaleString("es-ES")}</dd>
    </div>
  );
}

/** Step 3: counters, exportable error table and a link to what was imported. */
export function ResultStep({
  report,
  itemsImported,
  exporting,
  onExportErrors,
  onRestart,
}: {
  report: ImportReport;
  itemsImported: boolean;
  exporting: boolean;
  onExportErrors: () => void;
  onRestart: () => void;
}) {
  const navigate = useNavigate();
  const [onlyErrors, setOnlyErrors] = useState(report.rowsFailed > 0);
  const errorCount = report.errors.filter((e) => e.severity === "error").length;
  const issues = onlyErrors ? report.errors.filter((e) => e.severity === "error") : report.errors;

  return (
    <div className="flex flex-col gap-4">
      <dl className="grid grid-cols-2 gap-3 md:grid-cols-5">
        <Counter label="Filas leídas" value={report.rowsTotal} />
        <Counter label="Creadas" value={report.rowsCreated} />
        <Counter label="Actualizadas" value={report.rowsUpdated} />
        <Counter label="Omitidas" value={report.rowsSkipped} />
        <Counter label="Con error" value={report.rowsFailed} />
      </dl>
      {report.beersTrashed > 0 && (
        <p className="text-sm text-muted-foreground">
          {report.beersTrashed.toLocaleString("es-ES")} cervezas del catálogo anterior se movieron a la papelera.
        </p>
      )}
      {report.ignoredColumns.length > 0 && (
        <p className="text-sm text-muted-foreground">
          Columnas ignoradas: {report.ignoredColumns.join(", ")}
        </p>
      )}

      {report.errors.length > 0 && (
        <section aria-label="Errores y avisos" className="flex flex-col gap-2">
          <div className="flex items-center justify-between gap-4">
            <h2 className="text-sm font-medium">
              {errorCount.toLocaleString("es-ES")} errores y{" "}
              {(report.errors.length - errorCount).toLocaleString("es-ES")} avisos
            </h2>
            <div className="flex items-center gap-3">
              <label className="flex items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  className="accent-primary"
                  checked={onlyErrors}
                  onChange={(e) => setOnlyErrors(e.target.checked)}
                />
                Solo errores
              </label>
              <Button variant="outline" size="sm" disabled={exporting} onClick={onExportErrors}>
                <Download aria-hidden />
                Exportar CSV
              </Button>
            </div>
          </div>
          <div className="max-h-96 overflow-auto rounded-lg border">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead className="w-20">Fila</TableHead>
                  <TableHead className="w-28">Tipo</TableHead>
                  <TableHead>Motivo</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {issues.slice(0, MAX_SHOWN).map((issue, index) => (
                  <TableRow key={index}>
                    <TableCell className="tabular-nums">{issue.row}</TableCell>
                    <TableCell>
                      {issue.severity === "error" ? (
                        <span className="flex items-center gap-1 text-destructive">
                          <CircleX className="size-4" aria-hidden />
                          Error
                        </span>
                      ) : (
                        <span className="flex items-center gap-1 text-muted-foreground">
                          <AlertTriangle className="size-4" aria-hidden />
                          Aviso
                        </span>
                      )}
                    </TableCell>
                    <TableCell>{issue.message}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
          {issues.length > MAX_SHOWN && (
            <p className="text-xs text-muted-foreground">
              Se muestran {MAX_SHOWN} de {issues.length.toLocaleString("es-ES")}; exporta el CSV para verlos todos.
            </p>
          )}
        </section>
      )}

      <div className="flex justify-between gap-4">
        <Button variant="outline" onClick={onRestart}>
          Importar otro archivo
        </Button>
        <Button onClick={() => void navigate(itemsImported ? "/items" : "/beers")}>
          {itemsImported ? "Ver piezas importadas" : "Ver cervezas importadas"}
        </Button>
      </div>
    </div>
  );
}
