import { useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { Trash2 } from "lucide-react";
import { toast } from "sonner";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { CountryBadge } from "@/components/common/country-badge";
import { EmptyState } from "@/components/common/empty-state";
import { ItemKindIcon } from "@/components/common/item-kind-icon";
import { PageHeader } from "@/components/layout/page-header";
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { ItemForm } from "@/features/items/item-form";
import { itemFormValuesToInput, itemToFormValues } from "@/features/items/item-schema";
import { useDeleteItem, useItem, usePhotoMutations, useUpdateItem } from "@/features/items/queries";
import { PhotoGallery } from "@/features/photos/photo-gallery";
import { itemTitle } from "@/features/items/item-title";

export function ItemDetailPage() {
  const id = Number(useParams().id);
  const navigate = useNavigate();
  const query = useItem(id);
  const update = useUpdateItem();
  const remove = useDeleteItem();
  const photos = usePhotoMutations(id);
  const [confirmDelete, setConfirmDelete] = useState(false);

  if (query.isPending) {
    return (
      <div className="flex flex-col gap-4" aria-busy="true">
        <Skeleton className="h-8 w-72" />
        <Skeleton className="h-40 w-full" />
      </div>
    );
  }
  const item = query.data;
  if (!item || item.deletedAt) {
    return (
      <EmptyState
        title="Pieza no encontrada"
        description="Puede que esté en la papelera."
        action={<Button asChild variant="outline"><Link to="/items">Ver piezas</Link></Button>}
      />
    );
  }
  const title = itemTitle(item);

  return (
    <div className="flex flex-col gap-6">
      <Breadcrumb>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink asChild>
              <Link to="/beers">Cervezas</Link>
            </BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbSeparator />
          <BreadcrumbItem>
            <BreadcrumbLink asChild>
              <Link to={`/beers/${item.beerId}`}>{item.beerName}</Link>
            </BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbSeparator />
          <BreadcrumbItem>
            <BreadcrumbPage>{title}</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>

      <PageHeader
        title={title}
        description={
          <span className="flex items-center gap-3">
            <ItemKindIcon kind={item.kind} withLabel />
            <span>×{item.quantity}</span>
            <CountryBadge name={item.country} code={item.countryIso2} />
          </span>
        }
        actions={
          <Button variant="outline" onClick={() => setConfirmDelete(true)}>
            <Trash2 aria-hidden />
            Borrar
          </Button>
        }
      />

      <PhotoGallery
        photos={item.photos}
        title={title}
        adding={photos.add.isPending}
        onAdd={() =>
          photos.add.mutate(undefined, {
            onSuccess: ({ added, rejected }) => {
              if (added.length) toast.success(`${added.length} foto(s) añadida(s)`);
              for (const r of rejected) toast.error(`${r.file}: ${r.message}`);
            },
          })
        }
        onReorder={(ids) => photos.reorder.mutate(ids)}
        onDelete={(photo) =>
          photos.remove.mutate(photo.id, { onSuccess: () => toast.success("Foto borrada") })
        }
      />

      <section aria-label="Datos de la pieza" className="max-w-3xl">
        <h2 className="mb-3 font-medium">Datos</h2>
        <ItemForm
          key={item.updatedAt}
          defaultValues={itemToFormValues(item)}
          submitting={update.isPending}
          submitLabel="Guardar cambios"
          onSubmit={(values) =>
            update.mutate(
              { id, input: itemFormValuesToInput(values) },
              { onSuccess: () => toast.success("Pieza actualizada") },
            )
          }
        />
      </section>

      <ConfirmDialog
        open={confirmDelete}
        onOpenChange={setConfirmDelete}
        title={`¿Borrar «${title}»?`}
        description="La pieza irá a la papelera con sus fotos. Podrás restaurarla desde allí."
        confirmLabel="Borrar"
        onConfirm={() =>
          remove.mutate(id, {
            onSuccess: () => {
              toast.success("Pieza enviada a la papelera");
              navigate(`/beers/${item.beerId}`);
            },
          })
        }
      />
    </div>
  );
}
