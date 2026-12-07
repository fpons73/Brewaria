import { convertFileSrc, invoke } from "@tauri-apps/api/core";

/** Mirror of the Rust `PhotoDto` (camelCase JSON). */
export type Photo = {
  id: number;
  itemId: number;
  sha256: string;
  relPath: string;
  thumbPath: string | null;
  mime: string | null;
  width: number | null;
  height: number | null;
  bytes: number | null;
  sortOrder: number;
  createdAt: string;
};

/** A photo of the catalog gallery (`list_gallery`). */
export type GalleryPhoto = {
  id: number;
  relPath: string;
  thumbPath: string | null;
  itemId: number;
  kind: import("@/lib/types").ItemKind;
  itemName: string | null;
  colnectCode: string | null;
  beerId: number;
  beerName: string;
  country: string | null;
  countryIso2: string | null;
};

export type GalleryFilter = { kind?: import("@/lib/types").ItemKind; countryId?: number };

/** Result of `pick_and_add_photos`: invalid files are reported, never block the rest. */
export type AddPhotosResult = {
  added: Photo[];
  rejected: { file: string; message: string }[];
};

let dataRoot: Promise<string> | undefined;

/** Absolute data folder (`%APPDATA%\com.fpons.brewaria`), fetched once per session. */
export function getDataRoot(): Promise<string> {
  dataRoot ??= invoke<string>("get_data_root");
  return dataRoot;
}

/** `asset:` URL for a path relative to the data folder, e.g. a photo's `relPath` or `thumbPath`. */
export function assetUrl(root: string, relPath: string): string {
  const separator = root.includes("\\") ? "\\" : "/";
  const trimmedRoot = root.replace(/[\\/]+$/, "");
  return convertFileSrc(`${trimmedRoot}${separator}${relPath.split("/").join(separator)}`);
}

/** URL of the thumbnail, falling back to the original when there is none. */
export function thumbnailUrl(root: string, photo: Photo): string {
  return assetUrl(root, photo.thumbPath ?? photo.relPath);
}
