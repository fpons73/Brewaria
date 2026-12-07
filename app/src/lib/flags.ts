/** Flag images bundled from `src/assets/flags` (112×84), keyed by code (`es`, `gb-eng`…). */
const modules = import.meta.glob<string>("../assets/flags/*.{png,svg}", {
  eager: true,
  query: "?url",
  import: "default",
});

const FLAGS: Record<string, string> = Object.fromEntries(
  Object.entries(modules).map(([path, url]) => [
    path.slice(path.lastIndexOf("/") + 1).replace(/\.(png|svg)$/, "").toLowerCase(),
    url,
  ]),
);

/** URL of the flag for a country code, or `undefined` when there is no image for it. */
export function flagUrl(code: string | null | undefined): string | undefined {
  return code ? FLAGS[code.toLowerCase()] : undefined;
}

/** File name of the bundled flag, for tests and diagnostics. */
export function flagFileName(code: string): string | undefined {
  const url = flagUrl(code);
  return url?.slice(url.lastIndexOf("/") + 1);
}
