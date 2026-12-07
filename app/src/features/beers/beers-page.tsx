import { useCallback, useEffect, useMemo, useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router";
import { Beer as BeerIcon, MoreHorizontal, Plus } from "lucide-react";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { CountryBadge } from "@/components/common/country-badge";
import { DataTable, type Column } from "@/components/common/data-table";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { Thumb } from "@/components/common/thumb";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Skeleton } from "@/components/ui/skeleton";
import { BeerFilterBar } from "@/features/beers/beer-filter-bar";
import { filterFromParams, filterToParams, isFiltered } from "@/features/beers/beer-filter-params";
import { BeerFormSheet } from "@/features/beers/beer-form-sheet";
import { useBeerList, useDeleteBeer } from "@/features/beers/queries";
import { ExportMenu } from "@/features/export/export-menu";
import { formatNumber } from "@/lib/labels";
import type { Beer, BeerFilter } from "@/lib/types";

export function BeersPage() {
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  const filter = useMemo(() => filterFromParams(params), [params]);
  const setFilter = useCallback(
    (next: BeerFilter) => setParams(filterToParams(next), { replace: true }),
    [setParams],
  );

  const list = useBeerList(filter);
  const rows = useMemo(() => list.data?.pages.flatMap((p) => p.items) ?? [], [list.data]);
  const total = list.data?.pages[0]?.total ?? 0;
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = list;
  const loadMore = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) void fetchNextPage();
  }, [hasNextPage, isFetchingNextPage, fetchNextPage]);

  const [sheet, setSheet] = useState<{ open: boolean; beer?: Beer }>({ open: false });
  // Ctrl+N lands here with `?new=1` (05-UI-UX §5).
  useEffect(() => {
    if (params.get("new") !== "1") return;
    setSheet({ open: true });
    const next = new URLSearchParams(params);
    next.delete("new");
    setParams(next, { replace: true });
  }, [params, setParams]);
  const [toDelete, setToDelete] = useState<Beer | null>(null);
  const remove = useDeleteBeer();

  const columns: Column<Beer>[] = [
    {
      id: "cover",
      header: "",
      width: "3.5rem",
      cell: (b) => <Thumb path={b.coverThumb} alt={`Portada de ${b.name}`} className="size-10" />,
    },
    {
      id: "name",
      header: "Nombre",
      width: "minmax(0,2fr)",
      cell: (b) => <span className="font-medium">{b.name}</span>,
    },
    { id: "brewery", header: "Cervecería", width: "minmax(0,1.5fr)", cell: (b) => b.brewery ?? "—" },
    {
      id: "country",
      header: "País",
      width: "minmax(0,1fr)",
      cell: (b) => <CountryBadge name={b.country} code={b.countryIso2} />,
    },
    {
      id: "style",
      header: "Estilo",
      width: "minmax(0,1.2fr)",
      cell: (b) => b.bjcpStyle ?? b.family ?? "—",
    },
    { id: "abv", header: "ABV", width: "4rem", align: "right", cell: (b) => (b.abv === null ? "—" : `${formatNumber(b.abv)} %`) },
    { id: "items", header: "Piezas", width: "4rem", align: "right", cell: (b) => b.itemCount },
    { id: "rating", header: "Mi nota", width: "4.5rem", align: "right", cell: (b) => formatNumber(b.ratingMine) },
    {
      id: "actions",
      header: "",
      width: "3rem",
      cell: (b) => (
        <div onClick={(e) => e.stopPropagation()} onKeyDown={(e) => e.stopPropagation()}>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon-sm" aria-label={`Acciones de ${b.name}`}>
                <MoreHorizontal />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onSelect={() => navigate(`/beers/${b.id}`)}>Ver</DropdownMenuItem>
              <DropdownMenuItem onSelect={() => setSheet({ open: true, beer: b })}>Editar</DropdownMenuItem>
              <DropdownMenuItem variant="destructive" onSelect={() => setToDelete(b)}>
                Borrar
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      ),
    },
  ];

  let body;
  if (list.isError && rows.length === 0) {
    body = <ErrorState error={list.error} onRetry={() => void list.refetch()} />;
  } else if (list.isPending) {
    body = (
      <div className="flex flex-col gap-2" aria-busy="true" aria-label="Cargando cervezas">
        {Array.from({ length: 8 }, (_, i) => (
          <Skeleton key={i} className="h-12 w-full" />
        ))}
      </div>
    );
  } else if (rows.length === 0 && isFiltered(filter)) {
    body = (
      <EmptyState
        title="Ninguna cerveza coincide"
        action={<Button variant="outline" onClick={() => setFilter({})}>Limpiar filtros</Button>}
      />
    );
  } else if (rows.length === 0) {
    body = (
      <EmptyState
        icon={<BeerIcon />}
        title="Todavía no hay cervezas"
        description="Crea la primera o importa tu colección desde un Excel."
        action={
          <div className="flex gap-2">
            <Button onClick={() => setSheet({ open: true })}>Nueva cerveza</Button>
            <Button variant="outline" asChild>
              <Link to="/import">Importar</Link>
            </Button>
          </div>
        }
      />
    );
  } else {
    body = (
      <DataTable
        label="Cervezas"
        rows={rows}
        columns={columns}
        rowKey={(b) => b.id}
        onRowClick={(b) => navigate(`/beers/${b.id}`)}
        onEndReached={loadMore}
      />
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <PageHeader
        title="Cervezas"
        description={list.isPending ? "Cargando…" : `${total.toLocaleString("es-ES")} cervezas`}
        actions={
          <>
            <ExportMenu filter={filter} filtered={isFiltered(filter)} />
            <Button aria-keyshortcuts="Control+N" onClick={() => setSheet({ open: true })}>
              <Plus aria-hidden />
              Nueva cerveza
            </Button>
          </>
        }
      />
      <BeerFilterBar filter={filter} onChange={setFilter} />
      {body}
      <BeerFormSheet
        open={sheet.open}
        beer={sheet.beer}
        onOpenChange={(open) => setSheet((s) => ({ ...s, open }))}
      />
      <ConfirmDialog
        open={toDelete !== null}
        onOpenChange={(open) => !open && setToDelete(null)}
        title={`¿Borrar «${toDelete?.name}»?`}
        description={`La cerveza y sus ${toDelete?.itemCount ?? 0} piezas irán a la papelera. Podrás restaurarlas desde allí.`}
        confirmLabel="Borrar"
        onConfirm={() => {
          if (!toDelete) return;
          remove.mutate(toDelete.id, {
            onSuccess: () => toast.success("Cerveza enviada a la papelera"),
          });
          setToDelete(null);
        }}
      />
    </div>
  );
}
