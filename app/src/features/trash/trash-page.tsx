import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { RotateCcw, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useInvalidateCatalog } from "@/features/beers/queries";
import { api } from "@/lib/api";
import { formatDateTime } from "@/lib/labels";
import type { TrashEntry } from "@/lib/types";

/** Deleted beers and items: restore or empty for good (05-UI-UX §2.7). */
export function TrashPage() {
  const query = useQuery({ queryKey: ["trash"], queryFn: api.listTrash });
  const invalidate = useInvalidateCatalog();
  const [confirmEmpty, setConfirmEmpty] = useState(false);

  const restore = useMutation({
    mutationFn: (entry: TrashEntry) =>
      entry.kind === "beer" ? api.restoreBeer(entry.id) : api.restoreItem(entry.id),
    onSuccess: (_data, entry) => {
      toast.success(entry.kind === "beer" ? "Cerveza restaurada" : "Pieza restaurada");
      void invalidate();
    },
  });
  const empty = useMutation({
    mutationFn: api.emptyTrash,
    onSuccess: (result) => {
      toast.success(
        `Papelera vaciada: ${result.beers} cervezas, ${result.items} piezas y ${result.photos} fotos eliminadas`,
      );
      void invalidate();
    },
  });

  const entries = query.data ?? [];
  const beerCount = entries.filter((e) => e.kind === "beer").length;
  const itemCount = entries.reduce((sum, e) => sum + (e.kind === "beer" ? e.itemCount : 1), 0);

  return (
    <div className="flex flex-col">
      <PageHeader
        title="Papelera"
        description="Lo borrado se puede restaurar hasta que vacíes la papelera."
        actions={
          <Button
            variant="destructive"
            disabled={entries.length === 0 || empty.isPending}
            onClick={() => setConfirmEmpty(true)}
          >
            <Trash2 aria-hidden />
            Vaciar papelera
          </Button>
        }
      />
      {query.isError ? (
        <ErrorState error={query.error} onRetry={() => void query.refetch()} />
      ) : query.isPending ? (
        <div className="flex flex-col gap-2" aria-busy="true">
          {Array.from({ length: 4 }, (_, i) => (
            <Skeleton key={i} className="h-10 w-full" />
          ))}
        </div>
      ) : entries.length === 0 ? (
        <EmptyState icon={<Trash2 />} title="La papelera está vacía" />
      ) : (
        <div className="rounded-lg border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Elemento</TableHead>
                <TableHead>Detalle</TableHead>
                <TableHead>Borrado</TableHead>
                <TableHead className="w-32" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {entries.map((entry) => (
                <TableRow key={`${entry.kind}-${entry.id}`}>
                  <TableCell>
                    <span className="flex items-center gap-2">
                      {entry.itemKind ? <ItemKindIcon kind={entry.itemKind} /> : null}
                      <span className="font-medium">{entry.title || "Pieza sin nombre"}</span>
                    </span>
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {entry.kind === "beer"
                      ? `Cerveza${entry.subtitle ? ` de ${entry.subtitle}` : ""} · ${entry.itemCount} piezas`
                      : `Pieza de ${entry.subtitle}`}
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {formatDateTime(entry.deletedAt)}
                  </TableCell>
                  <TableCell className="text-right">
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={restore.isPending}
                      onClick={() => restore.mutate(entry)}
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
        open={confirmEmpty}
        onOpenChange={setConfirmEmpty}
        title="¿Vaciar la papelera?"
        description={`Se eliminarán definitivamente ${beerCount} cervezas y ${itemCount} piezas, con sus fotos. No se puede deshacer.`}
        confirmLabel="Vaciar definitivamente"
        onConfirm={() => empty.mutate()}
      />
    </div>
  );
}
