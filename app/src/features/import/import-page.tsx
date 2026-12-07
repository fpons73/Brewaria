import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { PageHeader } from "@/components/layout/page-header";
import { useInvalidateCatalog } from "@/features/beers/queries";
import { FileStep } from "@/features/import/file-step";
import { MappingStep, type MappingState } from "@/features/import/mapping-step";
import { ResultStep } from "@/features/import/result-step";
import { useImportProgress } from "@/features/import/tauri-events";
import { api, toCommandError } from "@/lib/api";
import { type ImportPreview, type ImportProgress, type ImportReport, importsItems } from "@/lib/import";
import { showError } from "@/lib/query-client";
import { cn } from "@/lib/utils";

const STEPS = ["Archivo", "Mapeo", "Resultado"] as const;

function Stepper({ current }: { current: number }) {
  return (
    <ol className="mb-6 flex items-center gap-2 text-sm" aria-label="Pasos">
      {STEPS.map((label, index) => (
        <li
          key={label}
          aria-current={index === current ? "step" : undefined}
          className="flex items-center gap-2"
        >
          {index > 0 && <span className="h-px w-8 bg-border" aria-hidden />}
          <span
            className={cn(
              "flex size-6 items-center justify-center rounded-full border text-xs tabular-nums",
              index === current && "border-primary bg-primary text-primary-foreground",
              index < current && "border-primary text-primary",
            )}
          >
            {index + 1}
          </span>
          <span className={cn(index === current ? "font-medium" : "text-muted-foreground")}>{label}</span>
        </li>
      ))}
    </ol>
  );
}

/** Import wizard: file → mapping → result (05-UI-UX §2.6, PRD H6). */
export function ImportPage() {
  const invalidate = useInvalidateCatalog();
  const [step, setStep] = useState(0);
  const [path, setPath] = useState<string | null>(null);
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [mapping, setMapping] = useState<MappingState>({ mapping: [], mode: "merge" });
  const [progress, setProgress] = useState<ImportProgress | null>(null);
  const [report, setReport] = useState<ImportReport | null>(null);
  const [confirmReplace, setConfirmReplace] = useState(false);

  const load = useMutation({
    mutationFn: (file: string) => api.previewImport(file),
    onSuccess: (result, file) => {
      setPath(file);
      setPreview(result);
      setMapping({ mapping: result.suggestedMapping, mode: "merge" });
    },
  });
  const pick = useMutation({
    mutationFn: () => api.pickImportFile(),
    onSuccess: (file) => file && load.mutate(file),
  });
  const run = useMutation({
    mutationFn: () => api.runImport(path!, mapping),
    meta: { silentError: true },
    onMutate: () => setProgress(null),
    onSuccess: (result) => {
      setReport(result);
      setStep(2);
      void invalidate();
      toast.success(`Importación terminada: ${result.rowsCreated + result.rowsUpdated} filas importadas`);
    },
    onError: (error) => {
      if (toCommandError(error).code === "CANCELLED") {
        toast.info("Importación cancelada: no se ha importado nada");
      } else {
        showError(error);
      }
    },
  });
  const exportErrors = useMutation({
    mutationFn: () => api.exportImportErrors(report!.importId),
    onSuccess: (saved) => saved && toast.success(`Errores exportados a ${saved}`),
  });
  useImportProgress(setProgress, run.isPending);

  const restart = () => {
    setStep(0);
    setPath(null);
    setPreview(null);
    setReport(null);
    load.reset();
  };
  const start = () => (mapping.mode === "replace" ? setConfirmReplace(true) : run.mutate());

  return (
    <div className="flex flex-col">
      <PageHeader
        title="Importar"
        description="CSV o Excel exportado de Colnect, o el Excel de tu colección."
      />
      <Stepper current={step} />
      {step === 0 && (
        <FileStep
          preview={preview}
          loading={load.isPending || pick.isPending}
          onFile={(file) => load.mutate(file)}
          onPick={() => pick.mutate()}
          onNext={() => setStep(1)}
        />
      )}
      {step === 1 && preview && (
        <MappingStep
          preview={preview}
          state={mapping}
          onChange={setMapping}
          running={run.isPending}
          progress={progress}
          onBack={() => setStep(0)}
          onRun={start}
          onCancel={() => void api.cancelImport()}
        />
      )}
      {step === 2 && report && (
        <ResultStep
          report={report}
          itemsImported={importsItems(mapping.mapping, mapping.defaultKind)}
          exporting={exportErrors.isPending}
          onExportErrors={() => exportErrors.mutate()}
          onRestart={restart}
        />
      )}
      <ConfirmDialog
        open={confirmReplace}
        onOpenChange={setConfirmReplace}
        title="¿Reemplazar el catálogo?"
        description="Todas las cervezas y piezas actuales irán a la papelera antes de importar. Podrás restaurarlas desde la Papelera mientras no la vacíes."
        confirmLabel="Reemplazar e importar"
        onConfirm={() => {
          setConfirmReplace(false);
          run.mutate();
        }}
      />
    </div>
  );
}
