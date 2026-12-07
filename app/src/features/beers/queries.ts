import {
  keepPreviousData,
  useInfiniteQuery,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { api } from "@/lib/api";
import type { BeerFilter, BeerInput } from "@/lib/types";

const PAGE_SIZE = 100;

export const beerKeys = {
  all: ["beers"] as const,
  list: (filter: BeerFilter) => ["beers", "list", filter] as const,
  detail: (id: number) => ["beers", "detail", id] as const,
};

export function useBeerList(filter: BeerFilter) {
  return useInfiniteQuery({
    queryKey: beerKeys.list(filter),
    queryFn: ({ pageParam }) => api.listBeers(filter, pageParam, PAGE_SIZE),
    initialPageParam: 1,
    getNextPageParam: (last) =>
      last.page * last.pageSize < last.total ? last.page + 1 : undefined,
    placeholderData: keepPreviousData,
  });
}

export function useBeer(id: number) {
  return useQuery({ queryKey: beerKeys.detail(id), queryFn: () => api.getBeer(id) });
}

export function useCountries() {
  return useQuery({ queryKey: ["countries"], queryFn: api.listCountries });
}

export function useBreweries(countryId?: number) {
  return useQuery({
    queryKey: ["breweries", countryId ?? null],
    queryFn: () => api.listBreweries(countryId),
  });
}

export function useFamilies() {
  return useQuery({ queryKey: ["families"], queryFn: api.listFamilies });
}

/** Everything a beer change can affect: lists, lookups, items and trash. */
export function useInvalidateCatalog() {
  const client = useQueryClient();
  return () =>
    Promise.all(
      [["beers"], ["items"], ["countries"], ["breweries"], ["families"], ["trash"], ["stats"], ["gallery"]].map(
        (queryKey) => client.invalidateQueries({ queryKey }),
      ),
    );
}

export function useSaveBeer() {
  const invalidate = useInvalidateCatalog();
  return useMutation({
    mutationFn: ({ id, input }: { id?: number; input: BeerInput }) =>
      id === undefined ? api.createBeer(input) : api.updateBeer(id, input),
    onSuccess: () => invalidate(),
  });
}

export function useDeleteBeer() {
  const invalidate = useInvalidateCatalog();
  return useMutation({ mutationFn: api.deleteBeer, onSuccess: () => invalidate() });
}
