import { useMutation } from "@tanstack/react-query";
import { Download, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { api } from "@/lib/api";
import type { ExportFormat } from "@/lib/import";
import type { BeerFilter } from "@/lib/types";

/** Exports the beers matching `filter` (PRD H7). The save dialog is native; cancelling it does nothing. */
export function ExportMenu({ filter, filtered }: { filter: BeerFilter; filtered: boolean }) {
  const exportCatalog = useMutation({
    mutationFn: (format: ExportFormat) => api.exportCatalog(format, filter),
    onSuccess: (result) => {
      if (!result) return;
      const items = result.items > 0 ? ` y ${result.items.toLocaleString("es-ES")} piezas` : "";
      toast.success(`${result.rows.toLocaleString("es-ES")} cervezas${items} exportadas`, {
        description: result.path,
      });
    },
  });
  const scope = filtered ? " (filtro actual)" : "";

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" disabled={exportCatalog.isPending}>
          {exportCatalog.isPending ? <Loader2 className="animate-spin" aria-hidden /> : <Download aria-hidden />}
          Exportar
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={() => exportCatalog.mutate("csv")}>CSV para Excel{scope}</DropdownMenuItem>
        <DropdownMenuItem onSelect={() => exportCatalog.mutate("xlsx")}>
          Excel con cervezas y piezas{scope}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
