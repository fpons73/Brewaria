import {
  keepPreviousData,
  useInfiniteQuery,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { useInvalidateCatalog } from "@/features/beers/queries";
import { api } from "@/lib/api";
import type { Photo } from "@/lib/photos";
import type { ItemDetail, ItemFilter, ItemInput } from "@/lib/types";

export const itemKeys = {
  list: (filter: ItemFilter) => ["items", "list", filter] as const,
  detail: (id: number) => ["items", "detail", id] as const,
};

export function useItemList(filter: ItemFilter) {
  return useInfiniteQuery({
    queryKey: itemKeys.list(filter),
    queryFn: ({ pageParam }) => api.listItems(filter, pageParam, 100),
    initialPageParam: 1,
    getNextPageParam: (last) =>
      last.page * last.pageSize < last.total ? last.page + 1 : undefined,
    placeholderData: keepPreviousData,
  });
}

export function useItem(id: number) {
  return useQuery({ queryKey: itemKeys.detail(id), queryFn: () => api.getItem(id) });
}

export function useCreateItem() {
  const invalidate = useInvalidateCatalog();
  return useMutation({
    mutationFn: ({ beerId, input, forceNew }: { beerId: number; input: ItemInput; forceNew?: boolean }) =>
      api.createItem(beerId, input, forceNew),
    onSuccess: () => invalidate(),
  });
}

export function useUpdateItem() {
  const invalidate = useInvalidateCatalog();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: ItemInput }) => api.updateItem(id, input),
    onSuccess: () => invalidate(),
  });
}

export function useDeleteItem() {
  const invalidate = useInvalidateCatalog();
  return useMutation({ mutationFn: api.deleteItem, onSuccess: () => invalidate() });
}

/** Photo mutations update the cached item detail and refresh lists (covers may change). */
export function usePhotoMutations(itemId: number) {
  const client = useQueryClient();
  const invalidate = useInvalidateCatalog();
  const setPhotos = (photos: Photo[]) =>
    client.setQueryData<ItemDetail>(itemKeys.detail(itemId), (old) =>
      old ? { ...old, photos } : old,
    );

  const add = useMutation({
    mutationFn: () => api.pickAndAddPhotos(itemId),
    onSuccess: () => invalidate(),
  });

  const reorder = useMutation({
    mutationFn: (orderedIds: number[]) => api.reorderPhotos(itemId, orderedIds),
    onMutate: (orderedIds) => {
      const previous = client.getQueryData<ItemDetail>(itemKeys.detail(itemId));
      if (previous) {
        const byId = new Map(previous.photos.map((p) => [p.id, p]));
        setPhotos(orderedIds.flatMap((id) => byId.get(id) ?? []));
      }
      return { previous };
    },
    onError: (_error, _ids, context) => {
      if (context?.previous) client.setQueryData(itemKeys.detail(itemId), context.previous);
    },
    onSuccess: (photos) => {
      setPhotos(photos);
      void invalidate();
    },
  });

  const remove = useMutation({
    mutationFn: api.deletePhoto,
    onSuccess: () => invalidate(),
  });

  return { add, reorder, remove };
}
