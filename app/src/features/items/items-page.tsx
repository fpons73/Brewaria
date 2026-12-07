import { useCallback, useMemo, useState } from "react";
import { useNavigate } from "react-router";
import { Search, Tags } from "lucide-react";

import { CountryBadge } from "@/components/common/country-badge";
import { DataTable, type Column } from "@/components/common/data-table";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { FilterSelect } from "@/components/common/filter-select";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { Thumb } from "@/components/common/thumb";
import { PageHeader } from "@/components/layout/page-header";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { useCountries } from "@/features/beers/queries";
import { itemTitle } from "@/features/items/item-title";
import { useItemList } from "@/features/items/queries";
import { useDebounced } from "@/hooks/use-debounced";
import { CONDITION_LABELS, ITEM_KIND_LABELS } from "@/lib/labels";
import type { Condition, Item, ItemFilter, ItemKind } from "@/lib/types";

/** All items across beers (05-UI-UX §1, `/items`). */
export function ItemsPage() {
  const navigate = useNavigate();
  const countries = useCountries().data ?? [];
  const [text, setText] = useState("");
  const debounced = useDebounced(text);
  const [filter, setFilter] = useState<Omit<ItemFilter, "text">>({});
  const fullFilter = useMemo(() => ({ ...filter, text: debounced || undefined }), [filter, debounced]);

  const list = useItemList(fullFilter);
  const rows = useMemo(() => list.data?.pages.flatMap((p) => p.items) ?? [], [list.data]);
  const total = list.data?.pages[0]?.total ?? 0;
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = list;
  const loadMore = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) void fetchNextPage();
  }, [hasNextPage, isFetchingNextPage, fetchNextPage]);

  const columns: Column<Item>[] = [
    { id: "cover", header: "", width: "3.5rem", cell: (i) => <Thumb path={i.coverThumb} alt={`Portada de ${itemTitle(i)}`} className="size-10" /> },
    { id: "kind", header: "Tipo", width: "7rem", cell: (i) => <ItemKindIcon kind={i.kind} withLabel /> },
    { id: "name", header: "Pieza", width: "minmax(0,1.5fr)", cell: (i) => <span className="font-medium">{itemTitle(i)}</span> },
    { id: "beer", header: "Cerveza", width: "minmax(0,1.5fr)", cell: (i) => i.beerName },
    { id: "country", header: "País", width: "minmax(0,1fr)", cell: (i) => <CountryBadge name={i.country} code={i.countryIso2} /> },
    { id: "condition", header: "Estado", width: "6rem", cell: (i) => (i.condition ? CONDITION_LABELS[i.condition] : "—") },
    { id: "qty", header: "Cant.", width: "4rem", align: "right", cell: (i) => i.quantity },
    { id: "photos", header: "Fotos", width: "4rem", align: "right", cell: (i) => i.photoCount },
  ];

  const filtered = Boolean(debounced) || Object.values(filter).some((v) => v !== undefined);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <PageHeader title="Piezas" description={list.isPending ? "Cargando…" : `${total.toLocaleString("es-ES")} piezas`} />
      <div className="mb-4 flex flex-wrap items-center gap-2" role="search">
        <div className="relative w-64">
          <Search aria-hidden className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input aria-label="Buscar piezas" placeholder="Cerveza, cervecería, código…" className="pl-8" value={text} onChange={(e) => setText(e.target.value)} />
        </div>
        <FilterSelect
          label="Tipo de pieza"
          allLabel="Todos los tipos"
          value={filter.kind}
          options={(Object.keys(ITEM_KIND_LABELS) as ItemKind[]).map((k) => ({ value: k, label: ITEM_KIND_LABELS[k] }))}
          onChange={(v) => setFilter((f) => ({ ...f, kind: v as ItemKind | undefined }))}
        />
        <FilterSelect
          label="País"
          allLabel="Todos los países"
          value={filter.countryId?.toString()}
          options={countries.map((c) => ({ value: String(c.id), text: c.name, label: <CountryBadge name={c.name} code={c.iso2} /> }))}
          onChange={(v) => setFilter((f) => ({ ...f, countryId: v ? Number(v) : undefined }))}
        />
        <FilterSelect
          label="Estado"
          allLabel="Cualquier estado"
          className="w-40"
          value={filter.condition}
          options={(Object.keys(CONDITION_LABELS) as Condition[]).map((c) => ({ value: c, label: CONDITION_LABELS[c] }))}
          onChange={(v) => setFilter((f) => ({ ...f, condition: v as Condition | undefined }))}
        />
        <FilterSelect
          label="Fotos"
          allLabel="Con y sin fotos"
          className="w-40"
          value={filter.hasPhotos === undefined ? undefined : filter.hasPhotos ? "with" : "without"}
          options={[{ value: "with", label: "Con fotos" }, { value: "without", label: "Sin fotos" }]}
          onChange={(v) => setFilter((f) => ({ ...f, hasPhotos: v === undefined ? undefined : v === "with" }))}
        />
      </div>
      {list.isError && rows.length === 0 ? (
        <ErrorState error={list.error} onRetry={() => void list.refetch()} />
      ) : list.isPending ? (
        <div className="flex flex-col gap-2" aria-busy="true">
          {Array.from({ length: 8 }, (_, i) => <Skeleton key={i} className="h-12 w-full" />)}
        </div>
      ) : rows.length === 0 ? (
        <EmptyState
          icon={<Tags />}
          title={filtered ? "Ninguna pieza coincide" : "Todavía no hay piezas"}
          description={filtered ? undefined : "Las piezas se añaden desde el detalle de cada cerveza."}
        />
      ) : (
        <DataTable label="Piezas" rows={rows} columns={columns} rowKey={(i) => i.id} onRowClick={(i) => navigate(`/items/${i.id}`)} onEndReached={loadMore} />
      )}
    </div>
  );
}
