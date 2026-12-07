import type { ReactNode } from "react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

const nf = (value: number) => value.toLocaleString("es-ES");

/** Hero number with its label (05-UI-UX §2.1 KPI cards). */
export function StatCard({ label, value, hint }: { label: string; value: number; hint?: ReactNode }) {
  return (
    <div className="flex flex-col gap-1 rounded-lg border p-4">
      <span className="text-sm text-muted-foreground">{label}</span>
      <span className="text-3xl font-semibold tabular-nums tracking-tight">{nf(value)}</span>
      {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
    </div>
  );
}

export type Segment = { key: string; label: string; value: number; color: string; icon?: ReactNode };

/**
 * Tall segmented bar: one whole split into ≤ 6 parts, share printed on each block where it fits,
 * legend with names and figures (the light palette needs visible labels for contrast).
 */
export function SegmentedBar({ segments, unit }: { segments: Segment[]; unit: string }) {
  const total = segments.reduce((sum, s) => sum + s.value, 0);
  const visible = segments.filter((s) => s.value > 0);
  const share = (value: number) => (total ? Math.round((value / total) * 100) : 0);

  return (
    <div className="flex flex-col gap-3">
      {total === 0 ? (
        <div className="h-10 rounded-md bg-muted" aria-hidden />
      ) : (
        <div className="flex h-10 gap-0.5" role="img" aria-label={visible.map((s) => `${s.label}: ${nf(s.value)} ${unit}`).join(", ")}>
          {visible.map((s, index) => (
            <Tooltip key={s.key}>
              <TooltipTrigger asChild>
                <div
                  className={cn(
                    "flex min-w-1 items-center justify-center overflow-hidden text-xs font-medium text-neutral-950",
                    index === 0 && "rounded-l-[4px]",
                    index === visible.length - 1 && "rounded-r-[4px]",
                  )}
                  style={{ flexGrow: s.value, flexBasis: 0, backgroundColor: s.color }}
                >
                  {share(s.value) >= 8 && <span>{share(s.value)} %</span>}
                </div>
              </TooltipTrigger>
              <TooltipContent>
                {s.label}: {nf(s.value)} {unit} ({share(s.value)} %)
              </TooltipContent>
            </Tooltip>
          ))}
        </div>
      )}
      <ul className="flex flex-wrap gap-x-5 gap-y-1 text-sm">
        {segments.map((s) => (
          <li key={s.key} className="flex items-center gap-1.5">
            {s.icon ?? <span aria-hidden className="size-2.5 rounded-sm" style={{ backgroundColor: s.color }} />}
            <span>{s.label}</span>
            <span className="tabular-nums text-muted-foreground">{nf(s.value)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export type BarRow = { key: string; label: ReactNode; text: string; value: number; detail?: string };

/** Ranked horizontal bars, one hue, largest first; the figure sits beside each bar. */
export function BarList({ rows, unit }: { rows: BarRow[]; unit: string }) {
  const max = Math.max(1, ...rows.map((r) => r.value));
  return (
    <ul className="flex flex-col gap-2">
      {rows.map((row) => (
        <li key={row.key}>
          <Tooltip>
            <TooltipTrigger asChild>
              <div className="grid grid-cols-[minmax(0,10rem)_1fr_3.5rem] items-center gap-3 rounded-sm text-sm hover:bg-muted/50">
                <span className="truncate">{row.label}</span>
                <span className="h-3" aria-hidden>
                  <span
                    className="block h-full rounded-r-[4px]"
                    style={{ width: `${(row.value / max) * 100}%`, backgroundColor: "var(--series-1)" }}
                  />
                </span>
                <span className="text-right tabular-nums">{nf(row.value)}</span>
              </div>
            </TooltipTrigger>
            <TooltipContent>
              {row.text}: {nf(row.value)} {unit}
              {row.detail ? ` · ${row.detail}` : ""}
            </TooltipContent>
          </Tooltip>
        </li>
      ))}
    </ul>
  );
}

export type MeterRow = { key: string; label: string; value: number | null; max: number; detail: string };

/** Meter list: name, a bar against the scale maximum and the figure, one row per source. */
export function MeterList({ rows }: { rows: MeterRow[] }) {
  return (
    <ul className="flex flex-col gap-2.5">
      {rows.map((row) => (
        <li key={row.key} className="grid grid-cols-[7rem_1fr_3rem] items-center gap-3 text-sm">
          <span>{row.label}</span>
          <Tooltip>
            <TooltipTrigger asChild>
              <span className="h-2.5 rounded-full bg-muted" role="meter" aria-valuemin={0} aria-valuemax={row.max} aria-valuenow={row.value ?? undefined} aria-label={`${row.label}: ${row.detail}`}>
                {row.value !== null && (
                  <span
                    className="block h-full rounded-full"
                    style={{ width: `${(row.value / row.max) * 100}%`, backgroundColor: "var(--series-1)" }}
                  />
                )}
              </span>
            </TooltipTrigger>
            <TooltipContent>{row.detail}</TooltipContent>
          </Tooltip>
          <span className="text-right tabular-nums">
            {row.value === null ? "—" : row.value.toLocaleString("es-ES", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}
          </span>
        </li>
      ))}
    </ul>
  );
}

export type Column = { key: string; label: string; value: number };

/** Vertical bars in their natural order (rating buckets). The tallest bar carries its figure. */
export function ColumnChart({ columns, unit, label }: { columns: Column[]; unit: string; label: string }) {
  const max = Math.max(1, ...columns.map((c) => c.value));
  const peak = columns.reduce((best, c) => (c.value > best.value ? c : best), columns[0]);
  return (
    <figure className="flex flex-col gap-1" aria-label={label}>
      <div className="flex h-36 items-end gap-1.5 border-b">
        {columns.map((c) => (
          <Tooltip key={c.key}>
            <TooltipTrigger asChild>
              <div className="flex h-full flex-1 flex-col justify-end hover:bg-muted/50">
                {c === peak && c.value > 0 && (
                  <span className="mb-1 text-center text-xs tabular-nums text-muted-foreground">{nf(c.value)}</span>
                )}
                <div
                  className="rounded-t-[4px]"
                  style={{ height: `${(c.value / max) * 100}%`, backgroundColor: "var(--series-1)", minHeight: c.value > 0 ? 2 : 0 }}
                />
              </div>
            </TooltipTrigger>
            <TooltipContent>
              {c.label}: {nf(c.value)} {unit}
            </TooltipContent>
          </Tooltip>
        ))}
      </div>
      <div className="flex gap-1.5 text-xs text-muted-foreground" aria-hidden>
        {columns.map((c) => (
          <span key={c.key} className="flex-1 text-center tabular-nums">
            {c.key}
          </span>
        ))}
      </div>
      <table className="sr-only">
        <caption>{label}</caption>
        <tbody>
          {columns.map((c) => (
            <tr key={c.key}>
              <th scope="row">{c.label}</th>
              <td>{c.value}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </figure>
  );
}
