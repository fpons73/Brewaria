import { useEffect, useState } from "react";
import { Search, X } from "lucide-react";

import { CountryBadge } from "@/components/common/country-badge";
import { FilterSelect } from "@/components/common/filter-select";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useBreweries, useCountries, useFamilies } from "@/features/beers/queries";
import { isFiltered } from "@/features/beers/beer-filter-params";
import { useDebounced } from "@/hooks/use-debounced";
import { FORMAT_LABELS, ITEM_KIND_LABELS } from "@/lib/labels";
import type { BeerFilter, BeerFormat, ItemKind } from "@/lib/types";

/** Combinable beer filters (05-UI-UX §2.2). */
export function BeerFilterBar({
  filter,
  onChange,
}: {
  filter: BeerFilter;
  onChange: (filter: BeerFilter) => void;
}) {
  const countries = useCountries().data ?? [];
  const breweries = useBreweries(filter.countryId).data ?? [];
  const families = useFamilies().data ?? [];

  const [text, setText] = useState(filter.text ?? "");
  const debouncedText = useDebounced(text);
  useEffect(() => {
    if ((debouncedText || undefined) !== filter.text) {
      onChange({ ...filter, text: debouncedText || undefined });
    }
    // Only the typed text drives this effect; other filters change through their own controls.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [debouncedText]);

  const set = (patch: Partial<BeerFilter>) => onChange({ ...filter, ...patch });

  return (
    <div className="mb-4 flex flex-wrap items-center gap-2" role="search">
      <div className="relative w-64">
        <Search aria-hidden className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          aria-label="Buscar cervezas"
          placeholder="Nombre, cervecería, país, código…"
          className="pl-8"
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </div>
      <FilterSelect
        label="País"
        allLabel="Todos los países"
        value={filter.countryId?.toString()}
        options={countries.map((c) => ({
          value: String(c.id),
          text: c.name,
          label: <CountryBadge name={c.name} code={c.iso2} />,
        }))}
        onChange={(value) =>
          set({ countryId: value ? Number(value) : undefined, breweryId: undefined })
        }
      />
      <FilterSelect
        label="Cervecería"
        allLabel="Todas las cervecerías"
        className="w-52"
        value={filter.breweryId?.toString()}
        options={breweries.map((b) => ({ value: String(b.id), label: b.name, text: b.name }))}
        onChange={(value) => set({ breweryId: value ? Number(value) : undefined })}
      />
      <FilterSelect
        label="Familia"
        allLabel="Todas las familias"
        value={filter.family}
        options={families.map((f) => ({ value: f, label: f, text: f }))}
        onChange={(value) => set({ family: value })}
      />
      <FilterSelect
        label="Formato"
        allLabel="Todos los formatos"
        className="w-40"
        value={filter.format}
        options={(Object.keys(FORMAT_LABELS) as BeerFormat[]).map((f) => ({
          value: f,
          label: FORMAT_LABELS[f],
        }))}
        onChange={(value) => set({ format: value as BeerFormat | undefined })}
      />
      <FilterSelect
        label="Piezas"
        allLabel="Con y sin piezas"
        className="w-40"
        value={filter.hasItems === undefined ? undefined : filter.hasItems ? "with" : "without"}
        options={[
          { value: "with", label: "Con piezas" },
          { value: "without", label: "Sin piezas" },
        ]}
        onChange={(value) =>
          set({ hasItems: value === undefined ? undefined : value === "with" })
        }
      />
      <FilterSelect
        label="Tipo de pieza"
        allLabel="Cualquier pieza"
        className="w-40"
        value={filter.kind}
        options={(Object.keys(ITEM_KIND_LABELS) as ItemKind[]).map((k) => ({
          value: k,
          label: ITEM_KIND_LABELS[k],
        }))}
        onChange={(value) => set({ kind: value as ItemKind | undefined })}
      />
      {isFiltered(filter) && (
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            setText("");
            onChange({});
          }}
        >
          <X aria-hidden />
          Limpiar filtros
        </Button>
      )}
    </div>
  );
}
