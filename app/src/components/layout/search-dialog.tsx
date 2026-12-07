import { useId, useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useNavigate } from "react-router";
import { Beer as BeerIcon, Loader2, Search } from "lucide-react";

import { CountryBadge } from "@/components/common/country-badge";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { itemTitle } from "@/features/items/item-title";
import { useDebounced } from "@/hooks/use-debounced";
import { api } from "@/lib/api";
import { cn } from "@/lib/utils";

const LIMIT = 6;

type Result = {
  key: string;
  to: string;
  title: string;
  detail: string;
  icon: React.ReactNode;
  country?: { name: string | null; iso2: string | null };
};

function SearchResults({ text, onClose }: { text: string; onClose: () => void }) {
  const navigate = useNavigate();
  const listId = useId();
  const [active, setActive] = useState(0);
  const [input, setInput] = useState(text);
  const query = useDebounced(input.trim(), 200);
  const enabled = query.length > 0;

  const beers = useQuery({
    queryKey: ["search", "beers", query],
    queryFn: () => api.listBeers({ text: query }, 1, LIMIT),
    enabled,
  });
  const items = useQuery({
    queryKey: ["search", "items", query],
    queryFn: () => api.listItems({ text: query }, 1, LIMIT),
    enabled,
  });

  const results: Result[] = useMemo(
    () => [
      ...(beers.data?.items ?? []).map((b) => ({
        key: `beer-${b.id}`,
        to: `/beers/${b.id}`,
        title: b.name,
        detail: ["Cerveza", b.brewery].filter(Boolean).join(" · "),
        icon: <BeerIcon className="size-4" aria-hidden />,
        country: { name: b.country, iso2: b.countryIso2 },
      })),
      ...(items.data?.items ?? []).map((i) => ({
        key: `item-${i.id}`,
        to: `/items/${i.id}`,
        title: itemTitle(i),
        detail: ["Pieza", i.name ? i.colnectCode : null, i.beerName].filter(Boolean).join(" · "),
        icon: <ItemKindIcon kind={i.kind} />,
        country: { name: i.country, iso2: i.countryIso2 },
      })),
    ],
    [beers.data, items.data],
  );
  const current = Math.min(active, Math.max(results.length - 1, 0));
  const loading = enabled && (beers.isFetching || items.isFetching);

  const open = (result: Result | undefined) => {
    if (!result) return;
    onClose();
    void navigate(result.to);
  };

  return (
    <>
      <div className="flex items-center gap-2 border-b px-3">
        {loading ? (
          <Loader2 className="size-4 animate-spin text-muted-foreground" aria-hidden />
        ) : (
          <Search className="size-4 text-muted-foreground" aria-hidden />
        )}
        <input
          autoFocus
          role="combobox"
          aria-expanded={results.length > 0}
          aria-controls={listId}
          aria-activedescendant={results[current] ? `${listId}-${current}` : undefined}
          aria-label="Buscar cervezas y piezas"
          placeholder="Nombre, cervecería, país o código Colnect…"
          className="h-11 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
          value={input}
          onChange={(event) => {
            setInput(event.target.value);
            setActive(0);
          }}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault();
              setActive(Math.min(current + 1, results.length - 1));
            } else if (event.key === "ArrowUp") {
              event.preventDefault();
              setActive(Math.max(current - 1, 0));
            } else if (event.key === "Enter") {
              event.preventDefault();
              open(results[current]);
            }
          }}
        />
      </div>
      <ul id={listId} role="listbox" aria-label="Resultados" className="max-h-80 overflow-y-auto p-1">
        {results.map((result, index) => (
          <li
            key={result.key}
            id={`${listId}-${index}`}
            role="option"
            aria-selected={index === current}
            className={cn(
              "flex cursor-pointer items-center gap-3 rounded-md px-2 py-2",
              index === current && "bg-muted",
            )}
            onMouseMove={() => setActive(index)}
            onClick={() => open(result)}
          >
            <span className="text-muted-foreground">{result.icon}</span>
            <span className="min-w-0 flex-1">
              <span className="block truncate font-medium">{result.title}</span>
              <span className="block truncate text-xs text-muted-foreground">{result.detail}</span>
            </span>
            {result.country?.name && <CountryBadge name={result.country.name} code={result.country.iso2} flagOnly />}
          </li>
        ))}
      </ul>
      {enabled && !loading && results.length === 0 && (
        <p className="px-4 pb-4 text-sm text-muted-foreground">Sin resultados para «{query}».</p>
      )}
      {!enabled && (
        <p className="px-4 pb-4 text-sm text-muted-foreground">
          Escribe para buscar. ↑↓ para moverte, Intro para abrir, Esc para cerrar.
        </p>
      )}
    </>
  );
}

/** Global search (Ctrl+K): beers and items by name, brewery, country or Colnect code. */
export function SearchDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="gap-0 p-0 sm:max-w-lg" showCloseButton={false}>
        <DialogTitle className="sr-only">Búsqueda global</DialogTitle>
        <DialogDescription className="sr-only">Busca cervezas y piezas por nombre, cervecería, país o código Colnect.</DialogDescription>
        {open && <SearchResults text="" onClose={() => onOpenChange(false)} />}
      </DialogContent>
    </Dialog>
  );
}
