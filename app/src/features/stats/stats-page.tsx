import { Link } from "react-router";
import { useQuery } from "@tanstack/react-query";
import { BarChart3 } from "lucide-react";

import { CountryBadge } from "@/components/common/country-badge";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorState } from "@/components/common/error-state";
import { ItemKindIcon, KIND_COLORS } from "@/components/common/item-kind-icon";
import { PageHeader } from "@/components/layout/page-header";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { BarList, ColumnChart, MeterList, SegmentedBar, StatCard } from "@/features/stats/charts";
import { api } from "@/lib/api";
import { formatDate, ITEM_KIND_LABELS, RATING_LABELS } from "@/lib/labels";
import type { Stats } from "@/lib/types";
import type { ReactNode } from "react";

const TOP_COUNTRIES = 10;
const TOP_FAMILIES = 12;

function Panel({ title, description, children, className }: { title: string; description?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <section className={`flex flex-col gap-4 rounded-lg border p-5 ${className ?? ""}`} aria-label={title}>
      <div>
        <h2 className="font-medium">{title}</h2>
        {description && <p className="text-sm text-muted-foreground">{description}</p>}
      </div>
      {children}
    </section>
  );
}

function plural(n: number, one: string, many: string) {
  return `${n.toLocaleString("es-ES")} ${n === 1 ? one : many}`;
}

function DateRangeLine({ label, range, unit }: { label: string; range: Stats["drankRange"]; unit: [string, string] }) {
  return (
    <div className="flex flex-col gap-0.5">
      <span className="text-sm text-muted-foreground">{label}</span>
      {range ? (
        <span>
          {formatDate(range.from)} – {formatDate(range.to)}
          <span className="text-sm text-muted-foreground"> · {plural(range.count, ...unit)}</span>
        </span>
      ) : (
        <span className="text-muted-foreground">Sin fechas</span>
      )}
    </div>
  );
}

/** Collection dashboard (05-UI-UX §2.1, H5). */
export function StatsPage() {
  const query = useQuery({ queryKey: ["stats"], queryFn: api.getStats });

  if (query.isPending) {
    return (
      <div className="flex flex-col gap-4" aria-busy="true" aria-label="Cargando estadísticas">
        <div className="grid grid-cols-5 gap-4">
          {Array.from({ length: 5 }, (_, i) => <Skeleton key={i} className="h-24" />)}
        </div>
        <Skeleton className="h-32" />
        <div className="grid grid-cols-2 gap-4">
          <Skeleton className="h-72" />
          <Skeleton className="h-72" />
        </div>
      </div>
    );
  }
  const stats = query.data;
  if (!stats) {
    return (
      <>
        <PageHeader title="Panel" />
        <ErrorState error={query.error} onRetry={() => void query.refetch()} />
      </>
    );
  }
  const { totals } = stats;

  if (totals.beers === 0) {
    return (
      <>
        <PageHeader title="Panel" />
        <EmptyState
          icon={<BarChart3 />}
          title="Aún no hay datos que resumir"
          description="Las estadísticas aparecen en cuanto añadas o importes cervezas."
          action={<Button asChild><Link to="/beers">Ir a cervezas</Link></Button>}
        />
      </>
    );
  }

  const countries = stats.byCountry.filter((c) => c.countryId !== null);
  const withoutCountry = stats.byCountry.find((c) => c.countryId === null)?.beers ?? 0;
  const families = stats.byStyleFamily.filter((f) => f.family !== null);
  const withoutFamily = stats.byStyleFamily.find((f) => f.family === null)?.count ?? 0;
  const excluded = stats.ratings.reduce((sum, r) => sum + r.outOfRange, 0);
  const rated = stats.mineDistribution.reduce((sum, b) => sum + b.count, 0);

  return (
    <div className="flex flex-col gap-6">
      <PageHeader title="Panel" description="Resumen de tu colección" />

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 xl:grid-cols-5">
        <StatCard label="Cervezas" value={totals.beers} hint={totals.beersWithoutItems > 0 ? `${plural(totals.beersWithoutItems, "pendiente", "pendientes")} de pieza` : undefined} />
        <StatCard label="Piezas" value={totals.items} hint={totals.units !== totals.items ? `${plural(totals.units, "unidad", "unidades")} en total` : undefined} />
        <StatCard label="Fotos" value={totals.photos} />
        <StatCard label="Cervecerías" value={totals.breweries} />
        <StatCard label="Países" value={totals.countries} />
      </div>

      <Panel title="Piezas por tipo">
        <SegmentedBar
          unit="piezas"
          segments={stats.byKind.map((k) => ({
            key: k.kind,
            label: ITEM_KIND_LABELS[k.kind],
            value: k.count,
            color: KIND_COLORS[k.kind],
            icon: <ItemKindIcon kind={k.kind} />,
          }))}
        />
      </Panel>

      <div className="grid gap-6 lg:grid-cols-2">
        <Panel
          title={`Países (top ${Math.min(TOP_COUNTRIES, countries.length)})`}
          description={withoutCountry > 0 ? `${plural(withoutCountry, "cerveza", "cervezas")} sin país` : undefined}
        >
          <BarList
            unit="cervezas"
            rows={countries.slice(0, TOP_COUNTRIES).map((c) => ({
              key: String(c.countryId),
              label: <CountryBadge name={c.country} code={c.iso2} />,
              text: c.country ?? "",
              value: c.beers,
              detail: plural(c.items, "pieza", "piezas"),
            }))}
          />
        </Panel>

        <Panel
          title="Familias de estilo"
          description={withoutFamily > 0 ? `${plural(withoutFamily, "cerveza", "cervezas")} sin familia` : undefined}
        >
          {families.length === 0 ? (
            <p className="text-sm text-muted-foreground">Ninguna cerveza tiene familia de estilo.</p>
          ) : (
            <BarList
              unit="cervezas"
              rows={families.slice(0, TOP_FAMILIES).map((f) => ({
                key: f.family ?? "",
                label: f.family,
                text: f.family ?? "",
                value: f.count,
              }))}
            />
          )}
        </Panel>

        <Panel
          title="Notas medias"
          description={
            excluded > 0
              ? `Escala 0–5. Se ignoran ${plural(excluded, "nota fuera de escala", "notas fuera de escala")}.`
              : "Escala 0–5."
          }
        >
          <MeterList
            rows={stats.ratings.map((r) => ({
              key: r.source,
              label: RATING_LABELS[r.source],
              value: r.average,
              max: 5,
              detail:
                `${plural(r.count, "nota", "notas")}` +
                (r.outOfRange > 0 ? `; ${plural(r.outOfRange, "ignorada", "ignoradas")} por estar fuera de 0–5` : ""),
            }))}
          />
        </Panel>

        <Panel title="Mi valoración" description={`${plural(rated, "cerveza valorada", "cervezas valoradas")}, en tramos de medio punto`}>
          <ColumnChart
            label="Distribución de mi valoración"
            unit="cervezas"
            columns={stats.mineDistribution.map((b) => ({
              key: b.bucket.toLocaleString("es-ES", { minimumFractionDigits: 1 }),
              label: `De ${b.bucket.toLocaleString("es-ES", { minimumFractionDigits: 1 })} a ${(b.bucket + 0.5).toLocaleString("es-ES", { minimumFractionDigits: 1 })}`,
              value: b.count,
            }))}
          />
        </Panel>
      </div>

      <Panel title="Fechas">
        <div className="grid gap-4 sm:grid-cols-2">
          <DateRangeLine label="Catas" range={stats.drankRange} unit={["cerveza", "cervezas"]} />
          <DateRangeLine label="Adquisición de piezas" range={stats.acquiredRange} unit={["pieza", "piezas"]} />
        </div>
      </Panel>
    </div>
  );
}
