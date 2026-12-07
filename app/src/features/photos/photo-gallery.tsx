import { useEffect, useState } from "react";
import {
  closestCenter,
  DndContext,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import {
  arrayMove,
  rectSortingStrategy,
  SortableContext,
  sortableKeyboardCoordinates,
  useSortable,
} from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { ChevronLeft, ChevronRight, ImagePlus, Star, Trash2 } from "lucide-react";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { EmptyState } from "@/components/common/empty-state";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogTitle } from "@/components/ui/dialog";
import { useDataRoot } from "@/hooks/use-data-root";
import { assetUrl, thumbnailUrl, type Photo } from "@/lib/photos";
import { cn } from "@/lib/utils";

type PhotoGalleryProps = {
  photos: Photo[];
  title: string;
  adding?: boolean;
  onAdd: () => void;
  /** Receives every photo id in the new order; the first one becomes the cover. */
  onReorder: (orderedIds: number[]) => void;
  onDelete: (photo: Photo) => void;
};

function SortablePhoto({
  photo,
  index,
  root,
  title,
  onOpen,
  onDelete,
}: {
  photo: Photo;
  index: number;
  root: string;
  title: string;
  onOpen: () => void;
  onDelete: () => void;
}) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: photo.id,
  });
  return (
    <li
      ref={setNodeRef}
      style={{ transform: CSS.Transform.toString(transform), transition }}
      className={cn("group relative aspect-square", isDragging && "z-10 opacity-70")}
    >
      <button
        type="button"
        {...attributes}
        {...listeners}
        aria-label={`Foto ${index + 1}${index === 0 ? " (portada)" : ""}. Intro para ampliar; espacio y flechas para mover`}
        onClick={onOpen}
        onKeyDown={(event) => {
          if (event.key === "Enter") onOpen();
          else listeners?.onKeyDown?.(event);
        }}
        className="size-full cursor-grab overflow-hidden rounded-md border bg-muted focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none active:cursor-grabbing"
      >
        <img
          src={thumbnailUrl(root, photo)}
          alt={`${title}, foto ${index + 1}`}
          className="size-full object-cover"
          draggable={false}
        />
      </button>
      {index === 0 && (
        <Badge className="pointer-events-none absolute top-1.5 left-1.5 gap-1">
          <Star aria-hidden className="size-3" />
          Portada
        </Badge>
      )}
      <Button
        type="button"
        variant="secondary"
        size="icon-sm"
        aria-label={`Borrar foto ${index + 1}`}
        onClick={onDelete}
        className="absolute top-1.5 right-1.5 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
      >
        <Trash2 />
      </Button>
    </li>
  );
}

/** Photo grid with drag & drop (mouse or keyboard) reordering and a viewer (05-UI-UX §2.4). */
export function PhotoGallery({ photos, title, adding = false, onAdd, onReorder, onDelete }: PhotoGalleryProps) {
  const root = useDataRoot();
  const [viewer, setViewer] = useState<number | null>(null);
  const [toDelete, setToDelete] = useState<Photo | null>(null);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
      // Enter opens the viewer, so only Space picks up and drops a photo.
      keyboardCodes: { start: ["Space"], cancel: ["Escape"], end: ["Space"] },
    }),
  );

  useEffect(() => {
    if (viewer !== null && viewer >= photos.length) setViewer(photos.length ? photos.length - 1 : null);
  }, [photos.length, viewer]);

  const handleDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    const from = photos.findIndex((p) => p.id === active.id);
    const to = photos.findIndex((p) => p.id === over.id);
    onReorder(arrayMove(photos, from, to).map((p) => p.id));
  };

  const step = (delta: number) =>
    setViewer((current) =>
      current === null ? null : (current + delta + photos.length) % photos.length,
    );
  const shown = viewer === null ? undefined : photos[viewer];

  return (
    <section aria-label="Fotos" className="flex flex-col gap-3">
      <div className="flex items-center justify-between">
        <h2 className="font-medium">Fotos ({photos.length})</h2>
        <Button variant="outline" size="sm" onClick={onAdd} disabled={adding}>
          <ImagePlus aria-hidden />
          {adding ? "Añadiendo…" : "Añadir fotos"}
        </Button>
      </div>

      {photos.length === 0 ? (
        <EmptyState
          title="Sin fotos"
          description="Añade fotos de la pieza. La primera será la portada."
        />
      ) : root ? (
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
          <SortableContext items={photos.map((p) => p.id)} strategy={rectSortingStrategy}>
            <ul className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-3">
              {photos.map((photo, index) => (
                <SortablePhoto
                  key={photo.id}
                  photo={photo}
                  index={index}
                  root={root}
                  title={title}
                  onOpen={() => setViewer(index)}
                  onDelete={() => setToDelete(photo)}
                />
              ))}
            </ul>
          </SortableContext>
        </DndContext>
      ) : null}
      {photos.length > 1 && (
        <p className="text-xs text-muted-foreground">Arrastra las fotos para cambiar el orden; la primera es la portada.</p>
      )}

      <Dialog open={shown !== undefined} onOpenChange={(open) => !open && setViewer(null)}>
        <DialogContent
          className="max-w-[90vw] sm:max-w-4xl"
          onKeyDown={(event) => {
            if (event.key === "ArrowRight") step(1);
            if (event.key === "ArrowLeft") step(-1);
          }}
        >
          <DialogTitle>
            {title} — foto {(viewer ?? 0) + 1} de {photos.length}
          </DialogTitle>
          {shown && root && (
            <div className="flex items-center gap-2">
              <Button variant="ghost" size="icon" aria-label="Foto anterior" onClick={() => step(-1)} disabled={photos.length < 2}>
                <ChevronLeft />
              </Button>
              <img
                src={assetUrl(root, shown.relPath)}
                alt={`${title}, foto ${(viewer ?? 0) + 1}`}
                className="max-h-[75vh] min-w-0 flex-1 object-contain"
              />
              <Button variant="ghost" size="icon" aria-label="Foto siguiente" onClick={() => step(1)} disabled={photos.length < 2}>
                <ChevronRight />
              </Button>
            </div>
          )}
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={toDelete !== null}
        onOpenChange={(open) => !open && setToDelete(null)}
        title="¿Borrar esta foto?"
        description="La foto se quita de la pieza. El archivo se elimina del disco si ninguna otra pieza lo usa. No se puede deshacer."
        confirmLabel="Borrar foto"
        onConfirm={() => {
          if (toDelete) onDelete(toDelete);
          setToDelete(null);
        }}
      />
    </section>
  );
}
