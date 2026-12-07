import { useMemo, useState } from "react";
import { useInfiniteQuery } from "@tanstack/react-query";
import { Link } from "react-router";
import { ChevronLeft, ChevronRight, Images } from "lucide-react";

import { CountryBadge } from "@/components/common/country-badge";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { FilterSelect } from "@/components/common/filter-select";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import { useCountries } from "@/features/beers/queries";
import { itemTitle } from "@/features/items/item-title";
import { useDataRoot } from "@/hooks/use-data-root";
import { api } from "@/lib/api";
import { ITEM_KIND_LABELS } from "@/lib/labels";
import { assetUrl, type GalleryFilter, type GalleryPhoto } from "@/lib/photos";
import type { ItemKind } from "@/lib/types";

const PAGE_SIZE = 120;

function photoTitle(photo: GalleryPhoto) {
  const item = itemTitle({ kind: photo.kind, name: photo.itemName, colnectCode: photo.colnectCode });
  return `${ITEM_KIND_LABELS[photo.kind]} · ${photo.beerName}${item !== ITEM_KIND_LABELS[photo.kind] ? ` · ${item}` : ""}`;
}

function Viewer({
  photos,
  index,
  root,
  onIndex,
  onClose,
}: {
  photos: GalleryPhoto[];
  index: number | null;
  root: string;
  onIndex: (index: number) => void;
  onClose: () => void;
}) {
  const shown = index === null ? undefined : photos[index];
  const step = (delta: number) => index !== null && onIndex((index + delta + photos.length) % photos.length);
  return (
    <Dialog open={shown !== undefined} onOpenChange={(open) => !open && onClose()}>
      <DialogContent
        className="max-w-[90vw] sm:max-w-4xl"
        onKeyDown={(event) => {
          if (event.key === "ArrowRight") step(1);
          if (event.key === "ArrowLeft") step(-1);
        }}
      >
        {shown && (
          <>
            <DialogTitle>{photoTitle(shown)}</DialogTitle>
            <DialogDescription className="flex items-center justify-between gap-2">
              <span>
                Foto {index! + 1} de {photos.length} · ← → para moverte
              </span>
              <Link className="text-foreground underline underline-offset-4" to={`/items/${shown.itemId}`} onClick={onClose}>
                Ver pieza
              </Link>
            </DialogDescription>
            <div className="flex items-center gap-2">
              <Button variant="ghost" size="icon" aria-label="Foto anterior" onClick={() => step(-1)} disabled={photos.length < 2}>
                <ChevronLeft />
              </Button>
              <img
                src={assetUrl(root, shown.relPath)}
                alt={photoTitle(shown)}
                className="max-h-[70vh] min-w-0 flex-1 object-contain"
              />
              <Button variant="ghost" size="icon" aria-label="Foto siguiente" onClick={() => step(1)} disabled={photos.length < 2}>
                <ChevronRight />
              </Button>
            </div>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}

/** Thumbnails of every live item, filtered by type and country (05-UI-UX §2.5). */
export function GalleryPage() {
  const [filter, setFilter] = useState<GalleryFilter>({});
  const [viewer, setViewer] = useState<number | null>(null);
  const root = useDataRoot();
  const countries = useCountries().data ?? [];
  const query = useInfiniteQuery({
    queryKey: ["gallery", filter],
    queryFn: ({ pageParam }) => api.listGallery(filter, pageParam, PAGE_SIZE),
    initialPageParam: 1,
    getNextPageParam: (last) => (last.page * last.pageSize < last.total ? last.page + 1 : undefined),
  });
  const photos = useMemo(() => query.data?.pages.flatMap((p) => p.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  let body;
  if (query.isError) {
    body = <ErrorState error={query.error} onRetry={() => void query.refetch()} />;
  } else if (query.isPending || !root) {
    body = (
      <div className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-3" aria-busy="true">
        {Array.from({ length: 12 }, (_, i) => (
          <Skeleton key={i} className="aspect-square w-full" />
        ))}
      </div>
    );
  } else if (photos.length === 0) {
    body = (
      <EmptyState
        icon={<Images />}
        title={filter.kind || filter.countryId ? "Ninguna foto con estos filtros" : "Todavía no hay fotos"}
        description="Las fotos se añaden desde la ficha de cada pieza."
      />
    );
  } else {
    body = (
      <>
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-3" aria-label="Fotos">
          {photos.map((photo, index) => (
            <li key={photo.id}>
              <button
                type="button"
                className="group flex w-full flex-col overflow-hidden rounded-lg border text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                aria-label={`Abrir foto: ${photoTitle(photo)}`}
                onClick={() => setViewer(index)}
              >
                <img
                  src={assetUrl(root, photo.thumbPath ?? photo.relPath)}
                  alt=""
                  loading="lazy"
                  className="aspect-square w-full bg-muted object-cover transition-opacity group-hover:opacity-90"
                />
                <span className="flex items-center gap-1.5 px-2 py-1.5 text-xs">
                  <ItemKindIcon kind={photo.kind} />
                  <span className="min-w-0 flex-1 truncate">{photo.beerName}</span>
                  {photo.country && <CountryBadge name={photo.country} code={photo.countryIso2} flagOnly />}
                </span>
              </button>
            </li>
          ))}
        </ul>
        {query.hasNextPage && (
          <div className="mt-4 flex justify-center">
            <Button variant="outline" disabled={query.isFetchingNextPage} onClick={() => void query.fetchNextPage()}>
              Cargar más
            </Button>
          </div>
        )}
        <Viewer photos={photos} index={viewer} root={root} onIndex={setViewer} onClose={() => setViewer(null)} />
      </>
    );
  }

  return (
    <div className="flex flex-col">
      <PageHeader
        title="Galería"
        description={query.isPending ? "Cargando…" : `${total.toLocaleString("es-ES")} fotos`}
      />
      <div className="mb-4 flex flex-wrap items-center gap-2" role="search">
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
      </div>
      {body}
    </div>
  );
}
