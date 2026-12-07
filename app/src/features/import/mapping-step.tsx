import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectSeparator,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  BEER_TARGET_LABELS,
  ITEM_TARGET_LABELS,
  type BeerTarget,
  type ImportMode,
  type ImportPreview,
  type ImportProgress,
  type ImportTarget,
  type ItemTarget,
  importsItems,
  mappingProblem,
} from "@/lib/import";
import { ITEM_KIND_LABELS } from "@/lib/labels";
import type { ItemKind } from "@/lib/types";
import { cn } from "@/lib/utils";

const IGNORE = "__ignore__";
const NO_KIND = "__none__";

export type MappingState = {
  mapping: (ImportTarget | null)[];
  mode: ImportMode;
  defaultKind?: ItemKind;
};

function TargetSelect({
  column,
  value,
  used,
  disabled,
  onChange,
}: {
  column: string;
  value: ImportTarget | null;
  used: Set<ImportTarget>;
  disabled: boolean;
  onChange: (value: ImportTarget | null) => void;
}) {
  const option = (target: ImportTarget, label: string) => (
    <SelectItem key={target} value={target} disabled={used.has(target) && target !== value}>
      {label}
    </SelectItem>
  );
  return (
    <Select
      value={value ?? IGNORE}
      disabled={disabled}
      onValueChange={(next) => onChange(next === IGNORE ? null : (next as ImportTarget))}
    >
      <SelectTrigger aria-label={`Campo destino de ${column}`} className="w-56">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={IGNORE}>Ignorar columna</SelectItem>
        <SelectSeparator />
        <SelectGroup>
          <SelectLabel>Cerveza</SelectLabel>
          {(Object.entries(BEER_TARGET_LABELS) as [BeerTarget, string][]).map(([t, l]) => option(t, l))}
        </SelectGroup>
        <SelectSeparator />
        <SelectGroup>
          <SelectLabel>Pieza</SelectLabel>
          {(Object.entries(ITEM_TARGET_LABELS) as [ItemTarget, string][]).map(([t, l]) => option(t, l))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function ProgressBar({ progress }: { progress: ImportProgress | null }) {
  const percent = progress && progress.total > 0 ? Math.round((progress.done / progress.total) * 100) : 0;
  return (
    <div className="flex min-w-48 flex-col gap-1">
      <div
        role="progressbar"
        aria-label="Progreso de la importación"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
        className="h-2 overflow-hidden rounded-full bg-muted"
      >
        <div className="h-full rounded-full bg-primary transition-[width]" style={{ width: `${percent}%` }} />
      </div>
      <span className="text-xs text-muted-foreground">
        {progress ? `${progress.done.toLocaleString("es-ES")} de ${progress.total.toLocaleString("es-ES")} filas` : "Leyendo el archivo…"}
      </span>
    </div>
  );
}

/** Step 2: column → field table with a 5-row preview, mode and default item type. */
export function MappingStep({
  preview,
  state,
  onChange,
  running,
  progress,
  onBack,
  onRun,
  onCancel,
}: {
  preview: ImportPreview;
  state: MappingState;
  onChange: (state: MappingState) => void;
  running: boolean;
  progress: ImportProgress | null;
  onBack: () => void;
  onRun: () => void;
  onCancel: () => void;
}) {
  const used = new Set(state.mapping.filter((t): t is ImportTarget => t !== null));
  const problem = mappingProblem(state.mapping, state.defaultKind);
  const items = importsItems(state.mapping, state.defaultKind);
  const setTarget = (index: number, target: ImportTarget | null) =>
    onChange({ ...state, mapping: state.mapping.map((t, i) => (i === index ? target : t)) });

  return (
    <div className="flex flex-col gap-4">
      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-56">Columna del archivo</TableHead>
              <TableHead className="w-60">Campo destino</TableHead>
              <TableHead>Primeras {preview.sampleRows.length} filas</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {preview.columns.map((column, index) => {
              const target = state.mapping[index] ?? null;
              const samples = preview.sampleRows.map((row) => row[index] ?? "");
              return (
                <TableRow key={index} className={cn(target === null && "text-muted-foreground")}>
                  <TableCell className="font-medium">
                    <span className="flex items-center gap-2">
                      <span className="truncate">{column || `Columna ${index + 1}`}</span>
                      {target === null && <Badge variant="outline">Ignorada</Badge>}
                    </span>
                  </TableCell>
                  <TableCell>
                    <TargetSelect
                      column={column || `Columna ${index + 1}`}
                      value={target}
                      used={used}
                      disabled={running}
                      onChange={(next) => setTarget(index, next)}
                    />
                  </TableCell>
                  <TableCell className="max-w-0">
                    <span className="block truncate text-xs" title={samples.join(" · ")}>
                      {samples.map((s) => s || "—").join(" · ")}
                    </span>
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      </div>

      <div className="grid gap-4 rounded-lg border p-4 md:grid-cols-2">
        <fieldset className="flex flex-col gap-2" disabled={running}>
          <legend className="mb-2 text-sm font-medium">Qué hacer con el catálogo actual</legend>
          {(
            [
              ["merge", "Añadir", "Se suman las filas al catálogo; las piezas con un código Colnect ya existente se actualizan."],
              ["replace", "Reemplazar", "Todo el catálogo actual va a la papelera antes de importar (se puede restaurar)."],
            ] as const
          ).map(([mode, label, help]) => (
            <label key={mode} className="flex cursor-pointer items-start gap-2 text-sm">
              <input
                type="radio"
                name="import-mode"
                className="mt-1 accent-primary"
                checked={state.mode === mode}
                onChange={() => onChange({ ...state, mode })}
              />
              <span>
                <span className="font-medium">{label}</span>
                <span className="block text-muted-foreground">{help}</span>
              </span>
            </label>
          ))}
        </fieldset>
        <div className="flex flex-col gap-2">
          <span className="text-sm font-medium" id="default-kind-label">
            Tipo de pieza por defecto
          </span>
          <Select
            value={state.defaultKind ?? NO_KIND}
            disabled={running}
            onValueChange={(next) =>
              onChange({ ...state, defaultKind: next === NO_KIND ? undefined : (next as ItemKind) })
            }
          >
            <SelectTrigger aria-labelledby="default-kind-label" className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={NO_KIND}>Ninguno</SelectItem>
              {(Object.entries(ITEM_KIND_LABELS) as [ItemKind, string][]).map(([kind, label]) => (
                <SelectItem key={kind} value={kind}>
                  {label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <p className="text-sm text-muted-foreground">
            {items
              ? "Cada fila será una pieza, asociada a la cerveza con el mismo nombre (se crea si no existe)."
              : "Cada fila será una cerveza nueva. Elige un tipo o asigna una columna de pieza para importar piezas."}
          </p>
        </div>
      </div>

      <div className="flex items-center justify-between gap-4">
        <Button variant="outline" disabled={running} onClick={onBack}>
          Atrás
        </Button>
        <div className="flex items-center gap-4">
          {problem && !running && <p className="text-sm text-destructive">{problem}</p>}
          {!problem && !running && used.size > 0 && (
            <p className="text-sm text-muted-foreground">
              {used.size} campos asignados
            </p>
          )}
          {running ? (
            <>
              <ProgressBar progress={progress} />
              <Button variant="outline" onClick={onCancel}>
                Cancelar
              </Button>
            </>
          ) : (
            <Button disabled={problem !== null} onClick={onRun}>
              Importar {preview.rowsTotal.toLocaleString("es-ES")} filas
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}
