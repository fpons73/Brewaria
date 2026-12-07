/** Mirrors of the Rust DTOs (04-API-Y-FLUJOS §3). JSON is camelCase. */
import type { Photo } from "@/lib/photos";

export type ItemKind = "label" | "cap" | "coaster" | "glass" | "other";
export type Condition = "mint" | "excellent" | "good" | "fair" | "poor";
export type BeerFormat = "bottle" | "can" | "tap" | "other";

export type Paged<T> = { items: T[]; total: number; page: number; pageSize: number };

export type BeerInput = {
  name: string;
  breweryName?: string | null;
  countryName?: string | null;
  region?: string | null;
  city?: string | null;
  collaboration?: string | null;
  fermentation?: string | null;
  bjcpStyle?: string | null;
  family?: string | null;
  styleOrigin?: string | null;
  labelStyle?: string | null;
  abv?: number | null;
  ibu?: number | null;
  smr?: number | null;
  format?: BeerFormat | null;
  volumeMl?: number | null;
  glassware?: string | null;
  price?: number | null;
  bestBefore?: string | null;
  drankAt?: string | null;
  ratingRt?: number | null;
  ratingUt?: number | null;
  ratingBa?: number | null;
  ratingAvg?: number | null;
  ratingMine?: number | null;
  ratingStyle?: number | null;
  notes?: string | null;
};

export type Beer = {
  id: number;
  name: string;
  breweryId: number | null;
  brewery: string | null;
  countryId: number | null;
  country: string | null;
  countryIso2: string | null;
  region: string | null;
  city: string | null;
  collaboration: string | null;
  fermentation: string | null;
  bjcpStyle: string | null;
  family: string | null;
  styleOrigin: string | null;
  labelStyle: string | null;
  abv: number | null;
  ibu: number | null;
  smr: number | null;
  format: BeerFormat | null;
  volumeMl: number | null;
  glassware: string | null;
  price: number | null;
  bestBefore: string | null;
  drankAt: string | null;
  ratingRt: number | null;
  ratingUt: number | null;
  ratingBa: number | null;
  ratingAvg: number | null;
  ratingMine: number | null;
  ratingStyle: number | null;
  notes: string | null;
  itemCount: number;
  coverThumb: string | null;
  createdAt: string;
  updatedAt: string;
  deletedAt: string | null;
};

export type BeerDetail = Beer & { items: Item[] };

export type BeerFilter = {
  text?: string;
  countryId?: number;
  breweryId?: number;
  family?: string;
  format?: BeerFormat;
  kind?: ItemKind;
  hasItems?: boolean;
  hasPhotos?: boolean;
};

export type ItemInput = {
  kind: ItemKind;
  name?: string | null;
  colnectCode?: string | null;
  year?: number | null;
  quantity?: number | null;
  condition?: Condition | null;
  estimatedValue?: number | null;
  paidPrice?: number | null;
  acquiredOn?: string | null;
  rating?: number | null;
  sizeMm?: number | null;
  shape?: string | null;
  material?: string | null;
  notes?: string | null;
};

export type Item = {
  id: number;
  beerId: number;
  kind: ItemKind;
  name: string | null;
  colnectCode: string | null;
  year: number | null;
  quantity: number;
  condition: Condition | null;
  estimatedValue: number | null;
  paidPrice: number | null;
  acquiredOn: string | null;
  rating: number | null;
  sizeMm: number | null;
  shape: string | null;
  material: string | null;
  notes: string | null;
  beerName: string;
  country: string | null;
  countryIso2: string | null;
  photoCount: number;
  coverThumb: string | null;
  createdAt: string;
  updatedAt: string;
  deletedAt: string | null;
};

export type ItemDetail = Item & { photos: Photo[] };

export type ItemFilter = {
  text?: string;
  beerId?: number;
  kind?: ItemKind;
  countryId?: number;
  condition?: Condition;
  hasPhotos?: boolean;
};

export type Country = { id: number; name: string; iso2: string | null; beerCount: number };

export type Brewery = {
  id: number;
  name: string;
  countryId: number | null;
  country: string | null;
  region: string | null;
  city: string | null;
  beerCount: number;
};

export type TrashEntry = {
  kind: "beer" | "item";
  id: number;
  title: string;
  subtitle: string | null;
  itemKind: ItemKind | null;
  itemCount: number;
  deletedAt: string;
};

export type PurgeResult = { beers: number; items: number; photos: number; filesRemoved: number };

export type StatsTotals = {
  beers: number;
  items: number;
  units: number;
  photos: number;
  breweries: number;
  countries: number;
  beersWithoutItems: number;
};

export type RatingSource = "mine" | "rt" | "ut" | "ba" | "avg" | "style";

export type Stats = {
  totals: StatsTotals;
  byKind: { kind: ItemKind; count: number; units: number }[];
  byCountry: { countryId: number | null; country: string | null; iso2: string | null; beers: number; items: number }[];
  byStyleFamily: { family: string | null; count: number }[];
  ratings: { source: RatingSource; average: number | null; count: number; outOfRange: number }[];
  mineDistribution: { bucket: number; count: number }[];
  acquiredRange: { from: string; to: string; count: number } | null;
  drankRange: { from: string; to: string; count: number } | null;
};
