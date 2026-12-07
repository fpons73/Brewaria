import { useNavigate } from "react-router";
import { toast } from "sonner";

import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import { BeerForm } from "@/features/beers/beer-form";
import {
  beerToFormValues,
  EMPTY_BEER_FORM,
  formValuesToInput,
} from "@/features/beers/beer-schema";
import { useBreweries, useCountries, useFamilies, useSaveBeer } from "@/features/beers/queries";
import type { Beer } from "@/lib/types";

type BeerFormSheetProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Beer to edit; omitted to create a new one. */
  beer?: Beer;
};

/** Side panel with the beer form (05-UI-UX §2.2). */
export function BeerFormSheet({ open, onOpenChange, beer }: BeerFormSheetProps) {
  const navigate = useNavigate();
  const countries = useCountries().data ?? [];
  const breweries = useBreweries().data ?? [];
  const families = useFamilies().data ?? [];
  const save = useSaveBeer();

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent className="flex w-full flex-col gap-0 sm:max-w-xl">
        <SheetHeader>
          <SheetTitle>{beer ? "Editar cerveza" : "Nueva cerveza"}</SheetTitle>
          <SheetDescription>Los campos con * son obligatorios.</SheetDescription>
        </SheetHeader>
        {open && (
          <BeerForm
            key={beer?.id ?? "new"}
            defaultValues={beer ? beerToFormValues(beer) : EMPTY_BEER_FORM}
            countries={countries.map((c) => c.name)}
            breweries={[...new Set(breweries.map((b) => b.name))]}
            families={families}
            submitting={save.isPending}
            submitLabel={beer ? "Guardar cambios" : "Crear cerveza"}
            onCancel={() => onOpenChange(false)}
            onSubmit={(values) =>
              save.mutate(
                { id: beer?.id, input: formValuesToInput(values) },
                {
                  onSuccess: (saved) => {
                    toast.success(beer ? "Cerveza actualizada" : "Cerveza creada");
                    onOpenChange(false);
                    if (!beer) navigate(`/beers/${saved.id}`);
                  },
                },
              )
            }
          />
        )}
      </SheetContent>
    </Sheet>
  );
}
