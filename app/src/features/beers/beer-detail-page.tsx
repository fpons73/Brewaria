import { useEffect, useState, type ReactNode } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { CountryBadge } from "@/components/common/country-badge";
import { EmptyState } from "@/components/common/empty-state";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { RatingStars } from "@/components/common/rating-stars";
import { Thumb } from "@/components/common/thumb";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { BeerFormSheet } from "@/features/beers/beer-form-sheet";
import { useBeer, useDeleteBeer } from "@/features/beers/queries";
import { itemTitle } from "@/features/items/item-title";
import { ItemFormSheet } from "@/features/items/item-form-sheet";
import { CONDITION_LABELS, FORMAT_LABELS, formatNumber } from "@/lib/labels";
import type { BeerDetail } from "@/lib/types";

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="min-w-0">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="truncate text-sm">{children ?? "—"}</dd>
    </div>
  );
}

const RATINGS: { key: keyof BeerDetail; label: string }[] = [
  { key: "ratingMine", label: "Mía" },
  { key: "ratingRt", label: "RateBeer" },
  { key: "ratingUt", label: "Untappd" },
  { key: "ratingBa", label: "BeerAdvocate" },
  { key: "ratingAvg", label: "Media" },
  { key: "ratingStyle", label: "Estilo" },
];

/** Ratings shown as bars on a 0–5 scale (05-UI-UX §2.3). */
function RatingBars({ beer }: { beer: BeerDetail }) {
  const rows = RATINGS.filter(({ key }) => typeof beer[key] === "number");
  if (rows.length === 0) return <p className="text-sm text-muted-foreground">Sin notas.</p>;
  return (
    <dl className="flex max-w-md flex-col gap-2">
      {rows.map(({ key, label }) => {
        const value = beer[key] as number;
        return (
          <div key={key} className="grid grid-cols-[7rem_1fr_3rem] items-center gap-3 text-sm">
            <dt>{label}</dt>
            <dd className="h-2 overflow-hidden rounded-full bg-muted" aria-hidden>
              <div className="h-full rounded-full bg-primary" style={{ width: `${Math.min(100, (value / 5) * 100)}%` }} />
            </dd>
            <dd className="text-right tabular-nums">{formatNumber(value, 2)}</dd>
          </div>
        );
      })}
    </dl>
  );
}

export function BeerDetailPage() {
  const id = Number(useParams().id);
  const navigate = useNavigate();
  const query = useBeer(id);
  const remove = useDeleteBeer();
  const [editing, setEditing] = useState(false);
  const [adding, setAdding] = useState(false);
  const [params, setParams] = useSearchParams();
  // Ctrl+Shift+N lands here with `?newItem=1` (05-UI-UX §5).
  useEffect(() => {
    if (params.get("newItem") !== "1") return;
    setAdding(true);
    setParams({}, { replace: true });
  }, [params, setParams]);
  const [confirmDelete, setConfirmDelete] = useState(false);

  if (query.isPending) {
    return (
      <div className="flex flex-col gap-4" aria-busy="true">
        <Skeleton className="h-8 w-80" />
        <Skeleton className="h-24 w-full" />
        <Skeleton className="h-48 w-full" />
      </div>
    );
  }
  const beer = query.data;
  if (!beer || beer.deletedAt) {
    return (
      <EmptyState
        title="Cerveza no encontrada"
        description="Puede que esté en la papelera."
        action={<Button asChild variant="outline"><Link to="/beers">Volver a cervezas</Link></Button>}
      />
    );
  }

  const location = [beer.city, beer.region].filter(Boolean).join(", ");

  return (
    <div className="flex flex-col gap-6">
      <PageHeader
        title={beer.name}
        description={
          <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span>{beer.brewery ?? "Sin cervecería"}</span>
            <CountryBadge name={beer.country} code={beer.countryIso2} />
            {location && <span>{location}</span>}
          </span>
        }
        actions={
          <>
            <Button variant="outline" onClick={() => setEditing(true)}>
              <Pencil aria-hidden />
              Editar
            </Button>
            <Button variant="outline" onClick={() => setConfirmDelete(true)}>
              <Trash2 aria-hidden />
              Borrar
            </Button>
          </>
        }
      />

      <dl className="grid grid-cols-2 gap-4 rounded-lg border p-4 sm:grid-cols-4 lg:grid-cols-6">
        <Fact label="Estilo">{beer.bjcpStyle ?? beer.labelStyle}</Fact>
        <Fact label="Familia">{beer.family}</Fact>
        <Fact label="ABV">{beer.abv === null ? null : `${formatNumber(beer.abv)} %`}</Fact>
        <Fact label="Formato">{beer.format ? FORMAT_LABELS[beer.format] : null}</Fact>
        <Fact label="Volumen">{beer.volumeMl === null ? null : `${beer.volumeMl} ml`}</Fact>
        <Fact label="Vajilla">{beer.glassware}</Fact>
        <Fact label="IBU">{beer.ibu === null ? null : formatNumber(beer.ibu)}</Fact>
        <Fact label="SRM">{beer.smr === null ? null : formatNumber(beer.smr)}</Fact>
        <Fact label="Fermentación">{beer.fermentation}</Fact>
        <Fact label="Colaboración">{beer.collaboration}</Fact>
        <Fact label="Precio">{beer.price === null ? null : `${formatNumber(beer.price, 2)} €`}</Fact>
        <Fact label="Cata">{beer.drankAt}</Fact>
      </dl>

      <Tabs defaultValue="items">
        <TabsList>
          <TabsTrigger value="items">Piezas ({beer.items.length})</TabsTrigger>
          <TabsTrigger value="notes">Notas</TabsTrigger>
          <TabsTrigger value="photos">Fotos</TabsTrigger>
        </TabsList>

        <TabsContent value="items" className="mt-4 flex flex-col gap-3">
          <div>
            <Button onClick={() => setAdding(true)}>
              <Plus aria-hidden />
              Añadir pieza
            </Button>
          </div>
          {beer.items.length === 0 ? (
            <EmptyState title="Sin piezas" description="Añade etiquetas, chapas o posavasos de esta cerveza." />
          ) : (
            <ul className="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-3">
              {beer.items.map((item) => (
                <li key={item.id}>
                  <Link to={`/items/${item.id}`} className="block rounded-lg focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none">
                    <Card className="gap-0 overflow-hidden py-0 transition-colors hover:bg-muted/50">
                      <Thumb path={item.coverThumb} alt={`Portada de ${itemTitle(item)}`} className="aspect-square w-full rounded-none" />
                      <CardContent className="flex flex-col gap-1 p-3">
                        <span className="truncate text-sm font-medium">{itemTitle(item)}</span>
                        <span className="flex items-center justify-between text-xs text-muted-foreground">
                          <ItemKindIcon kind={item.kind} withLabel />
                          <span>×{item.quantity}</span>
                        </span>
                        <span className="text-xs text-muted-foreground">
                          {item.condition ? CONDITION_LABELS[item.condition] : "Estado sin indicar"}
                        </span>
                      </CardContent>
                    </Card>
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </TabsContent>

        <TabsContent value="notes" className="mt-4 flex flex-col gap-6">
          <section>
            <h2 className="mb-2 font-medium">Notas de cata</h2>
            {beer.ratingMine !== null && (
              <div className="mb-2">
                <RatingStars value={beer.ratingMine} label="Mi nota" />
              </div>
            )}
            <p className="text-sm whitespace-pre-wrap text-muted-foreground">
              {beer.notes ?? "Sin notas de cata."}
            </p>
          </section>
          <section>
            <h2 className="mb-2 font-medium">Notas externas</h2>
            <RatingBars beer={beer} />
          </section>
        </TabsContent>

        <TabsContent value="photos" className="mt-4">
          {beer.items.some((i) => i.photoCount > 0) ? (
            <ul className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-3">
              {beer.items
                .filter((i) => i.photoCount > 0)
                .map((item) => (
                  <li key={item.id}>
                    <Link to={`/items/${item.id}`} className="flex flex-col gap-1 text-sm">
                      <Thumb path={item.coverThumb} alt={`Portada de ${itemTitle(item)}`} className="aspect-square w-full" />
                      <span className="truncate">
                        {itemTitle(item)} · {item.photoCount} foto(s)
                      </span>
                    </Link>
                  </li>
                ))}
            </ul>
          ) : (
            <EmptyState title="Sin fotos" description="Las fotos se añaden desde cada pieza." />
          )}
        </TabsContent>
      </Tabs>

      <BeerFormSheet open={editing} onOpenChange={setEditing} beer={beer} />
      <ItemFormSheet
        beerId={beer.id}
        beerName={beer.name}
        existing={beer.items}
        open={adding}
        onOpenChange={setAdding}
      />
      <ConfirmDialog
        open={confirmDelete}
        onOpenChange={setConfirmDelete}
        title={`¿Borrar «${beer.name}»?`}
        description={`La cerveza y sus ${beer.items.length} piezas irán a la papelera. Podrás restaurarlas desde allí.`}
        confirmLabel="Borrar"
        onConfirm={() =>
          remove.mutate(beer.id, {
            onSuccess: () => {
              toast.success("Cerveza enviada a la papelera");
              navigate("/beers");
            },
          })
        }
      />
    </div>
  );
}
