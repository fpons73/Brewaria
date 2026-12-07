import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet";
import { ItemForm } from "@/features/items/item-form";
import { emptyItemForm, itemFormValuesToInput } from "@/features/items/item-schema";
import { useCreateItem } from "@/features/items/queries";
import type { Item, ItemInput } from "@/lib/types";

/** "Añadir pieza" panel. A repeated Colnect code adds quantity unless the user asks for a new row (H2). */
export function ItemFormSheet({
  beerId,
  beerName,
  existing,
  open,
  onOpenChange,
}: {
  beerId: number;
  beerName: string;
  existing: Item[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const navigate = useNavigate();
  const create = useCreateItem();
  const [pending, setPending] = useState<{ input: ItemInput; match: Item } | null>(null);

  const submit = (input: ItemInput, forceNew: boolean) =>
    create.mutate(
      { beerId, input, forceNew },
      {
        onSuccess: ({ item, merged }) => {
          toast.success(merged ? `Cantidad sumada a la pieza existente (×${item.quantity})` : "Pieza creada");
          onOpenChange(false);
          navigate(`/items/${item.id}`);
        },
      },
    );

  return (
    <>
      <Sheet open={open} onOpenChange={onOpenChange}>
        <SheetContent className="flex w-full flex-col overflow-y-auto sm:max-w-xl">
          <SheetHeader>
            <SheetTitle>Añadir pieza</SheetTitle>
            <SheetDescription>{beerName}</SheetDescription>
          </SheetHeader>
          {open && (
            <div className="px-4 pb-4">
              <ItemForm
                defaultValues={emptyItemForm()}
                submitting={create.isPending}
                submitLabel="Crear pieza"
                onCancel={() => onOpenChange(false)}
                onSubmit={(values) => {
                  const input = itemFormValuesToInput(values);
                  const match = existing.find(
                    (i) => i.kind === input.kind && input.colnectCode && i.colnectCode === input.colnectCode,
                  );
                  if (match) setPending({ input, match });
                  else submit(input, false);
                }}
              />
            </div>
          )}
        </SheetContent>
      </Sheet>
      <ConfirmDialog
        open={pending !== null}
        onOpenChange={(o) => !o && setPending(null)}
        title="Ya tienes esta pieza"
        description={`Hay una pieza con el código ${pending?.match.colnectCode} (×${pending?.match.quantity}). ¿Sumas ${pending?.input.quantity ?? 1} a esa pieza o creas una pieza aparte?`}
        confirmLabel="Sumar cantidad"
        destructive={false}
        secondaryLabel="Crear pieza aparte"
        onSecondary={() => {
          if (pending) submit(pending.input, true);
          setPending(null);
        }}
        onConfirm={() => {
          if (pending) submit(pending.input, false);
          setPending(null);
        }}
      />
    </>
  );
}
